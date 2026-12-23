mod support;

use reqwest::StatusCode;
use serde_json::json;
use support::Harness;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn previous_restricted_server_has_no_retirement_confirmation() {
    let harness = Harness::new().await;
    let grants = include_str!("fixtures/restricted-search/grants.toml");
    std::fs::write(harness.dir.join("grants.toml"), grants).unwrap();
    let service = harness.start().await;
    let search = service
        .request(
            Some("reader-a"),
            reqwest::Method::POST,
            "/v1/domains/docs/search/restricted",
            Some(&json!({"query":"menú","mode":"text","sourceRevisions":[]})),
        )
        .await;
    assert_eq!(search.status, StatusCode::OK, "{}", search.body);
    let withdrawal = service.withdraw("writer-a", "menu-sin-recibo", "r1").await;
    assert_eq!(withdrawal.status, StatusCode::NO_CONTENT);
    assert!(
        !withdrawal
            .headers
            .contains_key("yaker-withdrawal-semantics")
    );
    service.stop().await;
    harness.finish().await;
}
