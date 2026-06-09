//! AC4: given --next-queries with 3 proposals, what_to_look_at_next has exactly 3
//! entries in rank order.

use mcp_narrative_builder::composer;

fn summary() -> serde_json::Value {
    serde_json::from_str(include_str!("fixtures/summary.json")).unwrap()
}

fn proposals() -> serde_json::Value {
    serde_json::from_str(include_str!("fixtures/proposals.json")).unwrap()
}

#[test]
fn ac4_three_proposals_in_rank_order() {
    let s = summary();
    let p = proposals();
    let n = composer::compose(&s, None, None, Some(&p), None);

    assert_eq!(n.what_to_look_at_next.len(), 3);

    // Check rank order
    assert_eq!(n.what_to_look_at_next[0].rank, 1);
    assert_eq!(n.what_to_look_at_next[1].rank, 2);
    assert_eq!(n.what_to_look_at_next[2].rank, 3);

    // All have correct source
    for entry in &n.what_to_look_at_next {
        assert_eq!(entry.source, "next_query_proposer");
    }
}

#[test]
fn ac4_proposals_have_strategy_and_rationale() {
    let s = summary();
    let p = proposals();
    let n = composer::compose(&s, None, None, Some(&p), None);

    assert_eq!(n.what_to_look_at_next[0].strategy, "drill");
    assert_eq!(n.what_to_look_at_next[1].strategy, "compare");
    assert_eq!(n.what_to_look_at_next[2].strategy, "pivot");

    for entry in &n.what_to_look_at_next {
        assert!(!entry.rationale.is_empty());
        // mqo should be present (not null would also be fine if set)
    }
}

#[test]
fn ac4_rank_order_stable_when_unsorted_input() {
    // Provide proposals in reverse rank order to confirm sorting works
    let s = summary();
    let p: serde_json::Value = serde_json::json!({
        "proposals": [
            {"rank": 3, "strategy": "pivot", "rationale": "pivot on category", "mqo": {}},
            {"rank": 1, "strategy": "drill", "rationale": "drill down", "mqo": {}},
            {"rank": 2, "strategy": "compare", "rationale": "compare regions", "mqo": {}}
        ]
    });
    let n = composer::compose(&s, None, None, Some(&p), None);
    assert_eq!(n.what_to_look_at_next[0].rank, 1);
    assert_eq!(n.what_to_look_at_next[1].rank, 2);
    assert_eq!(n.what_to_look_at_next[2].rank, 3);
}
