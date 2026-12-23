//! Explicit operational telemetry. No request bodies, tokens, scope IDs or log text.

use std::{env, time::Instant};

use axum::{
    body::Body,
    extract::MatchedPath,
    http::{HeaderMap, HeaderValue, Request},
    middleware::Next,
    response::Response,
};
use opentelemetry::{
    Context, KeyValue, global,
    propagation::{Extractor, Injector},
    trace::{FutureExt, SpanKind, TraceContextExt, Tracer},
};
use opentelemetry_otlp::{Protocol, WithExportConfig};
use opentelemetry_sdk::{
    Resource, metrics::SdkMeterProvider, propagation::TraceContextPropagator,
    trace::SdkTracerProvider,
};

pub struct Telemetry {
    traces: SdkTracerProvider,
    metrics: SdkMeterProvider,
}

impl Telemetry {
    pub fn shutdown(self) {
        let _ = self.metrics.shutdown();
        let _ = self.traces.shutdown();
    }
}

/// Called on a blocking thread: the OTLP HTTP client owns its transport runtime.
pub fn initialize() -> anyhow::Result<Option<Telemetry>> {
    let Ok(endpoint) = env::var("OTEL_EXPORTER_OTLP_ENDPOINT") else {
        return Ok(None);
    };
    if endpoint.trim().is_empty() {
        return Ok(None);
    }
    let protocol = env::var("OTEL_EXPORTER_OTLP_PROTOCOL").unwrap_or("http/protobuf".into());
    anyhow::ensure!(
        protocol == "http/protobuf",
        "OTLP protocol must be http/protobuf"
    );
    let base = reqwest::Url::parse(&endpoint)?;
    anyhow::ensure!(
        matches!(base.scheme(), "http" | "https"),
        "OTLP requires HTTP"
    );
    let resource = telemetry_resource(
        env::var("OTEL_SERVICE_NAME").ok().as_deref(),
        env::var("HOMELAB_NODE").ok(),
    );
    let traces_endpoint = env::var("OTEL_EXPORTER_OTLP_TRACES_ENDPOINT")
        .unwrap_or_else(|_| format!("{}/v1/traces", endpoint.trim_end_matches('/')));
    let metrics_endpoint = env::var("OTEL_EXPORTER_OTLP_METRICS_ENDPOINT")
        .unwrap_or_else(|_| format!("{}/v1/metrics", endpoint.trim_end_matches('/')));
    let traces = SdkTracerProvider::builder()
        .with_resource(resource.clone())
        .with_batch_exporter(
            opentelemetry_otlp::SpanExporter::builder()
                .with_http()
                .with_protocol(Protocol::HttpBinary)
                .with_endpoint(traces_endpoint)
                .build()?,
        )
        .build();
    let metrics = SdkMeterProvider::builder()
        .with_resource(resource)
        .with_periodic_exporter(
            opentelemetry_otlp::MetricExporter::builder()
                .with_http()
                .with_protocol(Protocol::HttpBinary)
                .with_endpoint(metrics_endpoint)
                .build()?,
        )
        .build();
    global::set_text_map_propagator(TraceContextPropagator::new());
    global::set_tracer_provider(traces.clone());
    global::set_meter_provider(metrics.clone());
    Ok(Some(Telemetry { traces, metrics }))
}

fn telemetry_resource(service_name: Option<&str>, node: Option<String>) -> Resource {
    let service_name = service_name
        .filter(|name| !name.trim().is_empty())
        .unwrap_or("yaker")
        .to_owned();
    let mut resource = Resource::builder().with_attributes([
        KeyValue::new("service.name", service_name),
        KeyValue::new("service.namespace", "homelab"),
        KeyValue::new("service.version", env!("CARGO_PKG_VERSION")),
    ]);
    if let Some(node) = node {
        resource = resource.with_attributes([
            KeyValue::new("host.name", node.clone()),
            KeyValue::new("node", node),
        ]);
    }
    resource.build()
}

fn method_name(method: &str) -> &'static str {
    match method {
        "GET" => "GET",
        "POST" => "POST",
        "PUT" => "PUT",
        "DELETE" => "DELETE",
        "PATCH" => "PATCH",
        "HEAD" => "HEAD",
        "OPTIONS" => "OPTIONS",
        _ => "_OTHER",
    }
}

pub async fn http_request(request: Request<Body>, next: Next) -> Response {
    let method = method_name(request.method().as_str());
    let route = request
        .extensions()
        .get::<MatchedPath>()
        .map_or("unmatched", |path| path.as_str())
        .to_owned();
    let parent = global::get_text_map_propagator(|propagator| {
        propagator.extract(&RequestHeaders(request.headers()))
    });
    let attributes = vec![
        KeyValue::new("http.request.method", method),
        KeyValue::new("http.route", route.clone()),
    ];
    let tracer = global::tracer("yaker.http");
    let span = tracer
        .span_builder(format!("HTTP {method} {route}"))
        .with_kind(SpanKind::Server)
        .with_attributes(attributes.clone())
        .start_with_context(&tracer, &parent);
    let context = parent.with_span(span);
    let started = Instant::now();
    let response = next.run(request).with_context(context.clone()).await;
    let status = i64::from(response.status().as_u16());
    context
        .span()
        .set_attribute(KeyValue::new("http.response.status_code", status));
    if response.status().is_server_error() {
        context
            .span()
            .set_status(opentelemetry::trace::Status::error(""));
    }
    context.span().end();
    let mut dimensions = attributes;
    dimensions.push(KeyValue::new("http.response.status_code", status));
    global::meter("yaker.http")
        .f64_histogram("http.server.request.duration")
        .with_unit("s")
        .build()
        .record(started.elapsed().as_secs_f64(), &dimensions);
    response
}

pub fn embeddings_context() -> Context {
    let parent = Context::current();
    let tracer = global::tracer("yaker.embeddings");
    let span = tracer
        .span_builder("embeddings.request")
        .with_kind(SpanKind::Client)
        .with_attributes([KeyValue::new("gen_ai.operation.name", "embeddings")])
        .start_with_context(&tracer, &parent);
    parent.with_span(span)
}

pub fn inject_context(context: &Context, headers: &mut HeaderMap) {
    global::get_text_map_propagator(|propagator| {
        propagator.inject_context(context, &mut OutgoingHeaders(headers));
    });
}

struct RequestHeaders<'a>(&'a HeaderMap);
impl Extractor for RequestHeaders<'_> {
    fn get(&self, key: &str) -> Option<&str> {
        self.0.get(key)?.to_str().ok()
    }
    fn keys(&self) -> Vec<&str> {
        self.0.keys().map(|name| name.as_str()).collect()
    }
}

struct OutgoingHeaders<'a>(&'a mut HeaderMap);
impl Injector for OutgoingHeaders<'_> {
    fn set(&mut self, key: &str, value: String) {
        if let (Ok(name), Ok(value)) = (
            key.parse::<axum::http::HeaderName>(),
            HeaderValue::from_str(&value),
        ) {
            self.0.insert(name, value);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resource_uses_configured_service_name_or_yaker_for_missing_and_blank_values() {
        use opentelemetry::{Key, Value};

        for (configured, expected) in [
            (None, "yaker"),
            (Some(""), "yaker"),
            (Some(" \t"), "yaker"),
            (Some("yaker-family"), "yaker-family"),
        ] {
            let resource = telemetry_resource(configured, Some("bastion".into()));
            assert_eq!(
                resource.get(&Key::new("service.name")),
                Some(Value::from(expected))
            );
            assert_eq!(
                resource.get(&Key::new("service.namespace")),
                Some(Value::from("homelab"))
            );
            for key in ["host.name", "node"] {
                assert_eq!(resource.get(&Key::new(key)), Some(Value::from("bastion")));
            }
        }
    }

    #[test]
    fn arbitrary_http_methods_never_become_dimensions() {
        assert_eq!(method_name("GET"), "GET");
        assert_eq!(method_name("private-user-text"), "_OTHER");
    }

    #[tokio::test]
    async fn matched_route_is_technical_and_w3c_context_is_preserved() {
        use axum::{Router, middleware, routing::get};
        use http_body_util::BodyExt;
        use tower::ServiceExt;
        let exporter = opentelemetry_sdk::trace::InMemorySpanExporter::default();
        let provider = SdkTracerProvider::builder()
            .with_simple_exporter(exporter.clone())
            .build();
        global::set_tracer_provider(provider.clone());
        global::set_text_map_propagator(TraceContextPropagator::new());
        let app = Router::new()
            .route("/items/{id}", get(|| async { "ok" }))
            .layer(middleware::from_fn(http_request));
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/items/private-content?token=private")
                    .header(
                        "traceparent",
                        "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01",
                    )
                    .header("authorization", "Bearer private-credential")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert!(response.status().is_success());
        assert_eq!(
            response.into_body().collect().await.unwrap().to_bytes(),
            "ok"
        );
        let spans = exporter.get_finished_spans().unwrap();
        let request_span = spans
            .iter()
            .find(|span| span.name == "HTTP GET /items/{id}")
            .unwrap();
        assert_eq!(
            request_span.span_context.trace_id().to_string(),
            "4bf92f3577b34da6a3ce929d0e0e4736"
        );
        assert_eq!(request_span.parent_span_id.to_string(), "00f067aa0ba902b7");
        assert_eq!(request_span.attributes.len(), 3);
        assert!(!format!("{request_span:?}").contains("private"));
        provider.shutdown().unwrap();
    }
}
