//! AC5: notable_dimension_values correctly identifies ≥35% threshold.
//! A column where one value appears in ≥35% of rows is included.
//! A column where no value exceeds 35% is not included.

use mcp_narrative_builder::composer;

/// Summary with 10 rows: "Region" col has "West" in 4/10 (40%) → included.
/// "State" col has all different values → not included.
fn summary_with_notable_dim() -> serde_json::Value {
    serde_json::json!({
        "row_count": 10,
        "columns": [
            {"name": "Region", "unique_name": "region", "dtype": "string"},
            {"name": "State", "unique_name": "state", "dtype": "string"},
            {"name": "Sales", "unique_name": "sales", "dtype": "float64"}
        ],
        "stats": {
            "Sales": {"mean": 1000.0, "min": 100.0, "max": 2000.0, "sum": 10000.0, "distinct": 10}
        },
        "sample": [
            {"Region": "West", "State": "CA", "Sales": 2000},
            {"Region": "West", "State": "OR", "Sales": 1800},
            {"Region": "West", "State": "WA", "Sales": 1700},
            {"Region": "West", "State": "NV", "Sales": 1600},
            {"Region": "East", "State": "NY", "Sales": 1200},
            {"Region": "East", "State": "NJ", "Sales": 1100},
            {"Region": "East", "State": "MA", "Sales": 1000},
            {"Region": "South", "State": "TX", "Sales": 900},
            {"Region": "South", "State": "FL", "Sales": 800},
            {"Region": "Midwest", "State": "IL", "Sales": 700}
        ]
    })
}

/// Summary where no categorical column has ≥35% in any value.
fn summary_no_notable_dim() -> serde_json::Value {
    serde_json::json!({
        "row_count": 10,
        "columns": [
            {"name": "Region", "unique_name": "region", "dtype": "string"},
            {"name": "Sales", "unique_name": "sales", "dtype": "float64"}
        ],
        "stats": {
            "Sales": {"mean": 1000.0, "min": 100.0, "max": 2000.0, "sum": 10000.0, "distinct": 10}
        },
        "sample": [
            {"Region": "A", "Sales": 1000},
            {"Region": "B", "Sales": 1000},
            {"Region": "C", "Sales": 1000},
            {"Region": "D", "Sales": 1000},
            {"Region": "E", "Sales": 1000},
            {"Region": "F", "Sales": 1000},
            {"Region": "G", "Sales": 1000},
            {"Region": "H", "Sales": 1000},
            {"Region": "I", "Sales": 1000},
            {"Region": "J", "Sales": 1000}
        ]
    })
}

/// Exactly at 35% boundary: 7/20 = 35%.
fn summary_at_35_percent_boundary() -> serde_json::Value {
    let mut sample = Vec::new();
    for _ in 0..7 {
        sample.push(serde_json::json!({"Cat": "A", "Val": 1.0}));
    }
    for i in 0..13 {
        sample.push(serde_json::json!({"Cat": format!("X{i}"), "Val": 1.0}));
    }
    serde_json::json!({
        "row_count": 20,
        "columns": [
            {"name": "Cat", "unique_name": "cat", "dtype": "string"},
            {"name": "Val", "unique_name": "val", "dtype": "float64"}
        ],
        "stats": {
            "Val": {"mean": 1.0, "min": 1.0, "max": 1.0, "sum": 20.0, "distinct": 1}
        },
        "sample": sample
    })
}

#[test]
fn ac5_includes_column_above_35_pct() {
    let s = summary_with_notable_dim();
    let n = composer::compose(&s, None, None, None, None);

    let dims = &n.what_happened.notable_dimension_values;
    let region_dim = dims.iter().find(|d| d.dimension == "Region");
    assert!(
        region_dim.is_some(),
        "Region should be in notable_dimension_values (40% West)"
    );
    let rd = region_dim.unwrap();
    assert_eq!(rd.top_value, "West");
    assert!(rd.top_share >= 0.35, "top_share {} should be >= 0.35", rd.top_share);
}

#[test]
fn ac5_excludes_column_below_35_pct() {
    let s = summary_with_notable_dim();
    let n = composer::compose(&s, None, None, None, None);

    let dims = &n.what_happened.notable_dimension_values;
    // State has 10 unique values out of 10 rows — no single value > 35%
    let state_dim = dims.iter().find(|d| d.dimension == "State");
    assert!(
        state_dim.is_none(),
        "State should NOT be in notable_dimension_values (all unique)"
    );
}

#[test]
fn ac5_no_notable_dims_when_all_uniform() {
    let s = summary_no_notable_dim();
    let n = composer::compose(&s, None, None, None, None);
    assert!(
        n.what_happened.notable_dimension_values.is_empty(),
        "No column should be notable when all values are unique"
    );
}

#[test]
fn ac5_exactly_at_35_pct_boundary_included() {
    let s = summary_at_35_percent_boundary();
    let n = composer::compose(&s, None, None, None, None);

    let dims = &n.what_happened.notable_dimension_values;
    let cat_dim = dims.iter().find(|d| d.dimension == "Cat");
    assert!(
        cat_dim.is_some(),
        "Cat should be notable at exactly 35% (7/20 = 0.35)"
    );
}

#[test]
fn ac5_numeric_columns_excluded_from_notable_dims() {
    let s = summary_with_notable_dim();
    let n = composer::compose(&s, None, None, None, None);

    // Sales is numeric — should never appear in notable_dimension_values
    let sales_dim = n
        .what_happened
        .notable_dimension_values
        .iter()
        .find(|d| d.dimension == "Sales");
    assert!(sales_dim.is_none(), "Numeric column Sales should not be in notable dims");
}
