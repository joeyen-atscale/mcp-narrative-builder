//! mcp-narrative-builder library
//!
//! Composes a `NarrativeObject` from up to four JSON inputs:
//! - handle summary (DatasetSummary) — required
//! - anomaly report — optional
//! - causal paths report — optional
//! - next-query proposals — optional

pub mod composer;
pub mod model;
