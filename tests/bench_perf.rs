//! AC7: composition with all four inputs provided completes in under 100ms.

use mcp_narrative_builder::composer;
use std::time::Instant;

fn summary() -> serde_json::Value {
    serde_json::from_str(include_str!("fixtures/summary.json")).unwrap()
}
fn anomalies() -> serde_json::Value {
    serde_json::from_str(include_str!("fixtures/anomalies.json")).unwrap()
}
fn causal() -> serde_json::Value {
    serde_json::from_str(include_str!("fixtures/causal.json")).unwrap()
}
fn proposals() -> serde_json::Value {
    serde_json::from_str(include_str!("fixtures/proposals.json")).unwrap()
}
fn context() -> serde_json::Value {
    serde_json::from_str(include_str!("fixtures/context.json")).unwrap()
}

#[test]
fn ac7_composition_under_100ms() {
    let s = summary();
    let a = anomalies();
    let c = causal();
    let p = proposals();
    let ctx = context();

    let start = Instant::now();
    let _n = composer::compose(&s, Some(&a), Some(&c), Some(&p), Some(&ctx));
    let elapsed = start.elapsed();

    assert!(
        elapsed.as_millis() < 100,
        "composition took {}ms, expected < 100ms",
        elapsed.as_millis()
    );
}

#[test]
fn ac7_repeated_compositions_stay_fast() {
    let s = summary();
    let a = anomalies();
    let c = causal();
    let p = proposals();
    let ctx = context();

    // Run 100 compositions; all should complete well under 1s total
    let start = Instant::now();
    for _ in 0..100 {
        let _ = composer::compose(&s, Some(&a), Some(&c), Some(&p), Some(&ctx));
    }
    let total = start.elapsed();

    assert!(
        total.as_millis() < 1000,
        "100 compositions took {}ms, expected < 1000ms total",
        total.as_millis()
    );
}
