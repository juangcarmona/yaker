mod support;

use reqwest::StatusCode;
use serde_json::json;
use support::Harness;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn old_wire_contract_and_unrecognized_route() {
    let harness = Harness::new().await;
    let service = harness.start().await;
    service
        .publish_and_settle(
            "writer-a",
            "menu/enero",
            "r1",
            "Menú de enero. El martes hay lentejas.",
            None,
        )
        .await;
    let http = reqwest::Client::new();
    for mode in ["text", "semantic"] {
        let wire = json!({"query":"martes lentejas","mode":mode,"limit":1});
        let reply = service.search_body(Some("reader-a"), &wire).await;
        assert_eq!(reply.status, StatusCode::OK);
        assert_eq!(reply.body["results"][0]["sourceKey"], "menu/enero");
        let mut restricted = wire;
        restricted["sourceRevisions"] = json!([]);
        let legacy = service.search_body(Some("reader-a"), &restricted).await;
        assert_eq!(legacy.body, reply.body);
        let unknown = http
            .post(service.url("/v1/domains/docs/search/restricted"))
            .bearer_auth(harness.signer.token("reader-a"))
            .json(&restricted)
            .send()
            .await
            .unwrap();
        assert_eq!(unknown.status(), StatusCode::NOT_FOUND);
    }
    service.stop().await;
    harness.finish().await;
}
