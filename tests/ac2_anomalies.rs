//! AC2: given --anomalies with one high-severity anomaly, what_is_surprising has one
//! entry with severity:"high" and source:"anomaly_detector".

use mcp_narrative_builder::composer;

fn summary() -> serde_json::Value {
    serde_json::from_str(include_str!("fixtures/summary.json")).unwrap()
}

fn anomalies() -> serde_json::Value {
    serde_json::from_str(include_str!("fixtures/anomalies.json")).unwrap()
}

#[test]
fn ac2_one_high_severity_anomaly() {
    let s = summary();
    let a = anomalies();
    let n = composer::compose(&s, Some(&a), None, None, None);

    assert_eq!(n.what_is_surprising.len(), 1);
    let entry = &n.what_is_surprising[0];
    assert_eq!(entry.severity, "high");
    assert_eq!(entry.source, "anomaly_detector");
    assert_eq!(entry.measure, "Total Store Sales");
    assert!(!entry.description.is_empty());
}

#[test]
fn ac2_completeness_reflects_anomalies_present() {
    let s = summary();
    let a = anomalies();
    let n = composer::compose(&s, Some(&a), None, None, None);

    assert!(n.completeness.has_anomalies);
    assert!(!n.completeness.missing_inputs.contains(&"anomalies".to_string()));
    assert!(n.completeness.missing_inputs.contains(&"causal_paths".to_string()));
    assert!(n.completeness.missing_inputs.contains(&"next_queries".to_string()));
}
