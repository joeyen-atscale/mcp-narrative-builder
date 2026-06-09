# mcp-narrative-builder

Compose a structured `NarrativeObject` from the JSON outputs of four Gen-5/Gen-8 AtScale MCP tools:

- `mcp-dh-summary` (handle summary — required)
- `mcp-result-anomaly-detector` (optional)
- `mcp-causal-tracer` (optional)
- `mcp-next-query-proposer` (optional)

The composition is deterministic, sub-millisecond, and produces a single machine-readable JSON story that an LLM can render as prose or a reporting template can render as a slide.

## Usage

```bash
mcp-narrative-builder \
  --handle-summary   current.json          \
  [--anomalies       anomaly-report.json]  \
  [--causal-paths    causal-report.json]   \
  [--next-queries    proposals.json]       \
  [--context         context.json]         \
  [--format          json|human]
```

Only `--handle-summary` is required. All other inputs are optional; the `completeness` field in the output records which inputs were provided and which are missing.

## Output schema

```json
{
  "narrative_version": "1.0",
  "timestamp_ms": 1749432000000,
  "context": { "title": "...", "period": null, "business_unit": null },
  "what_happened": {
    "row_count": 5,
    "key_measures": [{ "name": "...", "value": 0.0, "format": "currency|percent|number" }],
    "notable_dimension_values": [{ "dimension": "...", "top_value": "...", "top_share": 0.41 }]
  },
  "what_is_surprising": [{ "measure": "...", "description": "...", "severity": "high", "source": "anomaly_detector" }],
  "why_it_changed": [{ "path": ["..."], "evidence_type": "structural", "confidence": "medium", "corroboration": "corroborated", "source": "causal_tracer" }],
  "what_to_look_at_next": [{ "rank": 1, "strategy": "drill", "rationale": "...", "mqo": {}, "source": "next_query_proposer" }],
  "completeness": {
    "has_anomalies": true,
    "has_causal_paths": false,
    "has_next_queries": true,
    "missing_inputs": ["causal_paths"]
  }
}
```

### `what_happened` derivation

- `key_measures`: all measures in `DatasetSummary.stats` that have a `mean` field.
- `notable_dimension_values`: categorical columns (non-numeric `dtype`) where any single value appears in ≥ 35% of sample rows.
- `format`: `"currency"` if name contains sales/revenue/amount/cost/price; `"percent"` if contains rate/pct/percent; otherwise `"number"`.

## Build

```bash
cargo build --release
# or via cloudbuild:
bash ~/.claude/skills/cloudbuild/cloudbuild.sh release mcp-narrative-builder
```

## Test

```bash
cargo test
# 24 tests covering all 7 acceptance criteria
```

## Install

```bash
cp target/release/mcp-narrative-builder ~/.local/bin/
```

## Acceptance criteria

| AC | Status |
|----|--------|
| AC1: summary-only produces empty optional sections + correct missing_inputs | green |
| AC2: anomaly entry has severity + source=anomaly_detector | green |
| AC3: causal entry has corroboration + source=causal_tracer | green |
| AC4: 3 proposals in rank order, source=next_query_proposer | green |
| AC5: ≥35% threshold for notable_dimension_values | green |
| AC6: all required schema fields; source on every entry | green |
| AC7: composition with all 4 inputs < 100ms | green |
