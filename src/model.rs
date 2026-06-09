//! Output model: NarrativeObject and its sub-types.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NarrativeObject {
    pub narrative_version: String,
    pub timestamp_ms: u64,
    pub context: NarrativeContext,
    pub what_happened: WhatHappened,
    pub what_is_surprising: Vec<SurprisingEntry>,
    pub why_it_changed: Vec<CausalEntry>,
    pub what_to_look_at_next: Vec<NextQueryEntry>,
    pub completeness: Completeness,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NarrativeContext {
    pub title: String,
    pub period: Option<String>,
    pub business_unit: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WhatHappened {
    pub row_count: u64,
    pub key_measures: Vec<KeyMeasure>,
    pub notable_dimension_values: Vec<NotableDimValue>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyMeasure {
    pub name: String,
    pub value: f64,
    pub format: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotableDimValue {
    pub dimension: String,
    pub top_value: String,
    pub top_share: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SurprisingEntry {
    pub measure: String,
    pub description: String,
    pub severity: String,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CausalEntry {
    pub path: Vec<String>,
    pub evidence_type: String,
    pub confidence: String,
    pub corroboration: String,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NextQueryEntry {
    pub rank: u64,
    pub strategy: String,
    pub rationale: String,
    pub mqo: serde_json::Value,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Completeness {
    pub has_anomalies: bool,
    pub has_causal_paths: bool,
    pub has_next_queries: bool,
    pub missing_inputs: Vec<String>,
}
