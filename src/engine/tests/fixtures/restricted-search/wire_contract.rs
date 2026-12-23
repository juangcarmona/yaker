use std::{
    io::Write,
    process::{Command, Stdio},
};

use reqwest::{Client, Method};
use serde::Deserialize;
use serde_json::Value;

use crate::support::{Harness, Service};

const FIXTURE: &str = include_str!("http-contract.v1.json");

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Contract {
    fixture_version: u32,
    request_id: String,
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    id: String,
    server: String,
    request: Request,
    expected: Response,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Request {
    method: String,
    path: String,
    body: Value,
    repeat_source_revision: Option<usize>,
    pad_body_to_bytes: Option<usize>,
}

#[derive(Deserialize)]
struct Response {
    status: u16,
    body: Value,
}

impl Request {
    fn bytes(mut self) -> Vec<u8> {
        if let Some(count) = self.repeat_source_revision {
            let entries = self.body["sourceRevisions"].as_array_mut().unwrap();
            assert_eq!(entries.len(), 1);
            entries.resize(count, entries[0].clone());
        }
        let mut bytes = serde_json::to_vec(&self.body).unwrap();
        if let Some(size) = self.pad_body_to_bytes {
            assert!(size >= bytes.len());
            bytes.resize(size, b' ');
        }
        bytes
    }
}

pub async fn verify(harness: &Harness, service: &Service, server: &str, selected: &[&str]) {
    let contract: Contract = serde_json::from_str(FIXTURE).unwrap();
    assert_eq!(contract.fixture_version, 1);
    let cases: Vec<_> = contract
        .cases
        .into_iter()
        .filter(|case| {
            case.server == server && (selected.is_empty() || selected.contains(&case.id.as_str()))
        })
        .collect();
    assert!(!cases.is_empty());
    if !selected.is_empty() {
        assert_eq!(cases.len(), selected.len());
    }

    let http = Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .unwrap();
    let token = harness.signer.token("reader-a");
    for case in cases {
        let no_embeddings = case.expected.status >= 400
            || case.request.body["sourceRevisions"]
                .as_array()
                .is_some_and(Vec::is_empty);
        let before = harness.fake.calls();
        let reply = http
            .request(
                Method::try_from(case.request.method.as_str()).unwrap(),
                service.url(&case.request.path),
            )
            .bearer_auth(&token)
            .header("content-type", "application/json")
            .header("x-request-id", &contract.request_id)
            .body(case.request.bytes())
            .send()
            .await
            .unwrap();
        assert_eq!(reply.status().as_u16(), case.expected.status, "{}", case.id);
        assert_eq!(
            reply.headers()["x-request-id"],
            contract.request_id,
            "{}",
            case.id
        );
        assert_eq!(
            reply.json::<Value>().await.unwrap(),
            case.expected.body,
            "{}",
            case.id
        );
        if no_embeddings {
            assert_eq!(harness.fake.calls(), before, "{}", case.id);
        }
    }

    if selected.is_empty()
        && let Some(probe) = std::env::var_os("YAKER_CONTRACT_DOTNET")
    {
        let mut child = Command::new("dotnet")
            .arg(probe)
            .args([server, service.base.as_str()])
            .env("YAKER_FIXTURE_TOKEN", token)
            .stdin(Stdio::piped())
            .spawn()
            .expect("start the .NET contract probe");
        child
            .stdin
            .take()
            .unwrap()
            .write_all(FIXTURE.as_bytes())
            .unwrap();
        assert!(child.wait().unwrap().success(), ".NET contract probe");
    }
}
