mod support;
#[path = "fixtures/restricted-search/wire_contract.rs"]
mod wire_contract;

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
    for mode in ["text", "semantic"] {
        let wire = json!({"query":"martes lentejas","mode":mode,"limit":1});
        let reply = service.search_body(Some("reader-a"), &wire).await;
        assert_eq!(reply.status, StatusCode::OK);
        assert_eq!(reply.body["results"][0]["sourceKey"], "menu/enero");
        let mut restricted = wire;
        restricted["sourceRevisions"] = json!([]);
        let legacy = service.search_body(Some("reader-a"), &restricted).await;
        assert_eq!(legacy.body, reply.body);
    }
    wire_contract::verify(&harness, &service, "baseline", &[]).await;
    service.stop().await;
    harness.finish().await;
}
