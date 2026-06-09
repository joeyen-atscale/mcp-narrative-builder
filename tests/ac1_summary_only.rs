//! AC1: only --handle-summary provided → valid NarrativeObject with empty optional sections
//! and missing_inputs = ["anomalies", "causal_paths", "next_queries"].

use mcp_narrative_builder::composer;

fn summary() -> serde_json::Value {
    serde_json::from_str(include_str!("fixtures/summary.json")).unwrap()
}

#[test]
fn ac1_summary_only_has_valid_structure() {
    let s = summary();
    let n = composer::compose(&s, None, None, None, None);

    assert_eq!(n.narrative_version, "1.0");
    assert!(n.timestamp_ms > 0);

    // what_happened must be populated
    assert!(n.what_happened.row_count > 0, "row_count should be > 0");
    assert!(!n.what_happened.key_measures.is_empty(), "key_measures should be non-empty");

    // Optional sections must be empty
    assert!(n.what_is_surprising.is_empty(), "what_is_surprising should be empty");
    assert!(n.why_it_changed.is_empty(), "why_it_changed should be empty");
    assert!(n.what_to_look_at_next.is_empty(), "what_to_look_at_next should be empty");

    // Completeness
    assert!(!n.completeness.has_anomalies);
    assert!(!n.completeness.has_causal_paths);
    assert!(!n.completeness.has_next_queries);
    assert_eq!(
        n.completeness.missing_inputs,
        vec!["anomalies", "causal_paths", "next_queries"]
    );
}

#[test]
fn ac1_row_count_matches_fixture() {
    let s = summary();
    let n = composer::compose(&s, None, None, None, None);
    assert_eq!(n.what_happened.row_count, 5);
}
