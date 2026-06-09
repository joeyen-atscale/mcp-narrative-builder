//! AC6: NarrativeObject is valid against documented schema — all required fields present,
//! source field on every entry in what_is_surprising, why_it_changed, what_to_look_at_next.

use mcp_narrative_builder::composer;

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
fn ac6_all_required_fields_present() {
    let s = summary();
    let a = anomalies();
    let c = causal();
    let p = proposals();
    let ctx = context();
    let n = composer::compose(&s, Some(&a), Some(&c), Some(&p), Some(&ctx));

    // Serialize and re-parse to verify the full schema round-trips
    let json_str = serde_json::to_string(&n).expect("should serialize");
    let parsed: serde_json::Value = serde_json::from_str(&json_str).expect("should parse back");

    assert!(parsed.get("narrative_version").is_some());
    assert!(parsed.get("timestamp_ms").is_some());
    assert!(parsed.get("context").is_some());
    assert!(parsed.get("what_happened").is_some());
    assert!(parsed.get("what_is_surprising").is_some());
    assert!(parsed.get("why_it_changed").is_some());
    assert!(parsed.get("what_to_look_at_next").is_some());
    assert!(parsed.get("completeness").is_some());

    // context sub-fields
    let ctx_obj = parsed["context"].as_object().unwrap();
    assert!(ctx_obj.contains_key("title"));
    assert!(ctx_obj.contains_key("period"));
    assert!(ctx_obj.contains_key("business_unit"));

    // what_happened sub-fields
    let wh = parsed["what_happened"].as_object().unwrap();
    assert!(wh.contains_key("row_count"));
    assert!(wh.contains_key("key_measures"));
    assert!(wh.contains_key("notable_dimension_values"));

    // completeness sub-fields
    let comp = parsed["completeness"].as_object().unwrap();
    assert!(comp.contains_key("has_anomalies"));
    assert!(comp.contains_key("has_causal_paths"));
    assert!(comp.contains_key("has_next_queries"));
    assert!(comp.contains_key("missing_inputs"));
}

#[test]
fn ac6_source_field_on_every_surprising_entry() {
    let s = summary();
    let a = anomalies();
    let n = composer::compose(&s, Some(&a), None, None, None);

    assert!(!n.what_is_surprising.is_empty());
    for entry in &n.what_is_surprising {
        assert!(
            !entry.source.is_empty(),
            "source field must be present and non-empty on every what_is_surprising entry"
        );
        assert_eq!(entry.source, "anomaly_detector");
    }
}

#[test]
fn ac6_source_field_on_every_causal_entry() {
    let s = summary();
    let c = causal();
    let n = composer::compose(&s, None, Some(&c), None, None);

    assert!(!n.why_it_changed.is_empty());
    for entry in &n.why_it_changed {
        assert!(
            !entry.source.is_empty(),
            "source field must be present and non-empty on every why_it_changed entry"
        );
        assert_eq!(entry.source, "causal_tracer");
    }
}

#[test]
fn ac6_source_field_on_every_next_query_entry() {
    let s = summary();
    let p = proposals();
    let n = composer::compose(&s, None, None, Some(&p), None);

    assert!(!n.what_to_look_at_next.is_empty());
    for entry in &n.what_to_look_at_next {
        assert!(
            !entry.source.is_empty(),
            "source field must be present and non-empty on every what_to_look_at_next entry"
        );
        assert_eq!(entry.source, "next_query_proposer");
    }
}

#[test]
fn ac6_key_measures_have_name_value_format() {
    let s = summary();
    let n = composer::compose(&s, None, None, None, None);

    for m in &n.what_happened.key_measures {
        assert!(!m.name.is_empty());
        assert!(!m.format.is_empty());
        assert!(matches!(m.format.as_str(), "currency" | "percent" | "number"));
    }
}

#[test]
fn ac6_narrative_version_is_1_0() {
    let s = summary();
    let n = composer::compose(&s, None, None, None, None);
    assert_eq!(n.narrative_version, "1.0");
}

#[test]
fn ac6_measure_format_currency_for_sales() {
    let s = summary();
    let n = composer::compose(&s, None, None, None, None);
    let sales = n
        .what_happened
        .key_measures
        .iter()
        .find(|m| m.name == "Total Store Sales");
    assert!(sales.is_some(), "Total Store Sales should be in key_measures");
    assert_eq!(sales.unwrap().format, "currency");
}

#[test]
fn ac6_measure_format_number_for_count() {
    let s = summary();
    let n = composer::compose(&s, None, None, None, None);
    let count = n
        .what_happened
        .key_measures
        .iter()
        .find(|m| m.name == "Unit Count");
    assert!(count.is_some(), "Unit Count should be in key_measures");
    assert_eq!(count.unwrap().format, "number");
}
