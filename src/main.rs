//! mcp-narrative-builder — compose a structured NarrativeObject from query-result JSON outputs.

use clap::Parser;
use mcp_narrative_builder::composer;
use std::path::PathBuf;
use std::process;

#[derive(Parser, Debug)]
#[command(
    name = "mcp-narrative-builder",
    about = "Compose a structured NarrativeObject from handle summary + optional tool outputs"
)]
struct Args {
    /// Path to handle summary JSON (DatasetSummary) — required
    #[arg(long = "handle-summary")]
    handle_summary: PathBuf,

    /// Path to anomaly report JSON (from mcp-result-anomaly-detector)
    #[arg(long)]
    anomalies: Option<PathBuf>,

    /// Path to causal paths report JSON (from mcp-causal-tracer)
    #[arg(long = "causal-paths")]
    causal_paths: Option<PathBuf>,

    /// Path to next-query proposals JSON (from mcp-next-query-proposer)
    #[arg(long = "next-queries")]
    next_queries: Option<PathBuf>,

    /// Path to context JSON (title, period, business_unit)
    #[arg(long)]
    context: Option<PathBuf>,

    /// Output format: json|human
    #[arg(long, default_value = "json")]
    format: String,
}

fn read_json(path: &PathBuf) -> serde_json::Value {
    let raw = std::fs::read_to_string(path).unwrap_or_else(|e| {
        eprintln!("error reading {}: {e}", path.display());
        process::exit(1);
    });
    serde_json::from_str(&raw).unwrap_or_else(|e| {
        eprintln!("error parsing JSON from {}: {e}", path.display());
        process::exit(1);
    })
}

fn format_human(n: &mcp_narrative_builder::model::NarrativeObject) -> String {
    let mut lines = Vec::new();
    lines.push(format!("=== {} ===", n.context.title));
    if let Some(p) = &n.context.period {
        lines.push(format!("Period: {p}"));
    }
    lines.push(format!("Rows: {}", n.what_happened.row_count));

    if !n.what_happened.key_measures.is_empty() {
        lines.push("Key measures:".to_string());
        for m in &n.what_happened.key_measures {
            lines.push(format!("  {} = {:.2} [{}]", m.name, m.value, m.format));
        }
    }
    if !n.what_happened.notable_dimension_values.is_empty() {
        lines.push("Notable dimensions:".to_string());
        for d in &n.what_happened.notable_dimension_values {
            lines.push(format!(
                "  {} → {} ({:.0}%)",
                d.dimension,
                d.top_value,
                d.top_share * 100.0
            ));
        }
    }
    if !n.what_is_surprising.is_empty() {
        lines.push("What's surprising:".to_string());
        for s in &n.what_is_surprising {
            lines.push(format!("  [{}] {} — {}", s.severity, s.measure, s.description));
        }
    }
    if !n.why_it_changed.is_empty() {
        lines.push("Why it changed:".to_string());
        for c in &n.why_it_changed {
            lines.push(format!(
                "  {} path={:?} corroboration={}",
                c.evidence_type, c.path, c.corroboration
            ));
        }
    }
    if !n.what_to_look_at_next.is_empty() {
        lines.push("What to look at next:".to_string());
        for q in &n.what_to_look_at_next {
            lines.push(format!("  [{}] {} — {}", q.rank, q.strategy, q.rationale));
        }
    }
    if !n.completeness.missing_inputs.is_empty() {
        lines.push(format!(
            "Missing inputs: {}",
            n.completeness.missing_inputs.join(", ")
        ));
    }
    lines.join("\n")
}

fn main() {
    let args = Args::parse();

    let summary = read_json(&args.handle_summary);
    let anomalies = args.anomalies.as_ref().map(read_json);
    let causal = args.causal_paths.as_ref().map(read_json);
    let proposals = args.next_queries.as_ref().map(read_json);
    let ctx = args.context.as_ref().map(read_json);

    let narrative = composer::compose(
        &summary,
        anomalies.as_ref(),
        causal.as_ref(),
        proposals.as_ref(),
        ctx.as_ref(),
    );

    let output = match args.format.as_str() {
        "human" => format_human(&narrative),
        _ => serde_json::to_string_pretty(&narrative).unwrap_or_else(|e| {
            eprintln!("error serializing output: {e}");
            process::exit(1);
        }),
    };

    println!("{output}");
}
