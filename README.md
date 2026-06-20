# mcp-narrative-builder

Turn the JSON that analysis tools emit into one structured narrative an LLM can read as prose or a template can render as a slide.

## Why it exists

A query result on its own is a table. The story a reader wants — what happened, what's surprising, why it changed, what to look at next — usually lives across several tools: a summarizer, an anomaly detector, a causal tracer, a next-query proposer. Each emits its own JSON. Stitching those into a coherent account is the kind of work that gets done ad hoc, differently every time, and is hard to reproduce.

This tool does the stitching as a deterministic function. Same inputs, same narrative — no model in the loop, no prose generated here. It assembles a single `NarrativeObject`: the facts arranged into the five sections of a story, each entry tagged with the tool it came from. What renders that into sentences (an LLM) or a deck (a template) is a separate, downstream step, working from a stable, machine-readable object.

## What it composes from

One required input, three optional, plus context:

| Input | Flag | Source tool | Required |
|-------|------|-------------|----------|
| Handle summary (`DatasetSummary`) | `--handle-summary` | `mcp-dh-summary` | yes |
| Anomaly report | `--anomalies` | `mcp-result-anomaly-detector` | no |
| Causal paths | `--causal-paths` | `mcp-causal-tracer` | no |
| Next-query proposals | `--next-queries` | `mcp-next-query-proposer` | no |
| Context (title, period, business unit) | `--context` | caller-supplied | no |

Only the summary is required. The output's `completeness` block records which optional inputs were present and lists the rest under `missing_inputs`, so a downstream renderer knows exactly what it has to work with.

## Install

```bash
cargo build --release
cp target/release/mcp-narrative-builder ~/.local/bin/
```

## Quickstart

With only a summary, you get the `what_happened` section and an honest accounting of what's missing:

```bash
mcp-narrative-builder --handle-summary summary.json --context context.json --format human
```

```
=== Q1 Revenue by Region ===
Period: Q1 2026
Rows: 5
Key measures:
  Total Store Sales = 2033971676.86 [currency]
  Unit Count = 42000.00 [number]
Notable dimensions:
  Store Region → West (40%)
Missing inputs: anomalies, causal_paths, next_queries
```

Add the optional reports and the other four sections fill in:

```bash
mcp-narrative-builder \
  --handle-summary summary.json \
  --anomalies      anomalies.json \
  --causal-paths   causal.json \
  --next-queries   proposals.json \
  --context        context.json \
  --format human
```

```
=== Q1 Revenue by Region ===
Period: Q1 2026
Rows: 5
Key measures:
  Total Store Sales = 2033971676.86 [currency]
  Unit Count = 42000.00 [number]
Notable dimensions:
  Store Region → West (40%)
What's surprising:
  [high] Total Store Sales — 5.0 standard deviations above prior average
Why it changed:
  structural path=["Total Store Sales", "Store Sales Amount"] corroboration=corroborated
What to look at next:
  [1] drill — High cardinality on Store Region; drill to Store State
  [2] compare — Compare West vs East to understand the delta
  [3] pivot — Pivot on product category to isolate the anomaly
```

Drop `--format human` (or pass `--format json`, the default) to get the full `NarrativeObject` as pretty-printed JSON — the form a downstream renderer consumes.

## The output object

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
    "has_anomalies": true, "has_causal_paths": false, "has_next_queries": true,
    "missing_inputs": ["causal_paths"]
  }
}
```

Every entry in the optional sections carries a `source` field, so a reader can always trace a claim back to the tool that produced it. The composition runs without a model and is deterministic; the only varying field is `timestamp_ms`.

### How `what_happened` is derived

The summary is the one input that's always present, so it does the most work. Three rules:

- **`key_measures`** — every entry in `stats` that has a `mean`. The mean is the reported value.
- **`notable_dimension_values`** — for each categorical column (a non-numeric `dtype`), the most common value in the sample, but only when it covers at least 35% of sampled rows. Below that threshold nothing is surprising enough to call out.
- **`format`** — inferred from the measure name: `currency` for sales/revenue/amount/cost/price, `percent` for rate/pct/percent, otherwise `number`. It tags the value for a renderer; it does not reformat it.

## Test

```bash
cargo test
```

24 tests across seven acceptance criteria: summary-only output and correct `missing_inputs`, the shape of each optional section, the source tag on every entry, the 35% dimension threshold, the full schema, and a performance gate (a full four-input composition completes in under 100ms; 100 of them in under a second).

## Where it fits

This is the assembly point for a family of analysis tools — `mcp-dh-summary`, `mcp-result-anomaly-detector`, `mcp-causal-tracer`, `mcp-next-query-proposer`. Each answers one question about a query result; this one arranges their answers into a story. Despite the name, it ships as a CLI and a Rust library (`mcp_narrative_builder`), not as a running MCP server.
