//! AC3: given --causal-paths with one corroborated path, why_it_changed has one entry
//! with corroboration:"corroborated" and source:"causal_tracer".

use mcp_narrative_builder::composer;

fn summary() -> serde_json::Value {
    serde_json::from_str(include_str!("fixtures/summary.json")).unwrap()
}

fn causal() -> serde_json::Value {
    serde_json::from_str(include_str!("fixtures/causal.json")).unwrap()
}

#[test]
fn ac3_one_corroborated_path() {
    let s = summary();
    let c = causal();
    let n = composer::compose(&s, None, Some(&c), None, None);

    assert_eq!(n.why_it_changed.len(), 1);
    let entry = &n.why_it_changed[0];
    assert_eq!(entry.corroboration, "corroborated");
    assert_eq!(entry.source, "causal_tracer");
    assert_eq!(entry.evidence_type, "structural");
    assert_eq!(entry.path, vec!["Total Store Sales", "Store Sales Amount"]);
}

#[test]
fn ac3_completeness_reflects_causal_present() {
    let s = summary();
    let c = causal();
    let n = composer::compose(&s, None, Some(&c), None, None);

    assert!(n.completeness.has_causal_paths);
    assert!(!n.completeness.missing_inputs.contains(&"causal_paths".to_string()));
    assert!(n.completeness.missing_inputs.contains(&"anomalies".to_string()));
    assert!(n.completeness.missing_inputs.contains(&"next_queries".to_string()));
}
