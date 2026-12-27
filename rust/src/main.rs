use agent_harness_rattle_lab::budget::{
    allocate_worker_budget, compact_tokens, estimate_mcp_savings,
};
use agent_harness_rattle_lab::build_demo_report;
use agent_harness_rattle_lab::router::select_execution_mode;
use agent_harness_rattle_lab::safety::{risk_gate, RiskLevel};
use clap::{Parser, Subcommand};
use serde_json::json;
use std::process::ExitCode;
use std::str::FromStr;

#[derive(Parser)]
#[command(
    name = "agent-harness",
    version,
    about = "AI Agent Harness Invariants CLI (Rust port of agent-harness-rattle-lab)"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Run the end-to-end harness invariant showcase report (default)
    Demo,
    /// Estimate token savings of code-execution MCP vs raw tool-schema loops
    McpSavings {
        /// Comma-separated tool schema token counts (e.g. 1200,1500,1800,900)
        #[arg(long, value_delimiter = ',')]
        schema: Vec<u64>,
        /// Comma-separated intermediate payload token counts (e.g. 4000,3500)
        #[arg(long, value_delimiter = ',')]
        payload: Vec<u64>,
        /// Code-execution stub token count
        #[arg(long, default_value_t = 450)]
        stub: u64,
        /// Final summary token count
        #[arg(long, default_value_t = 300)]
        summary: u64,
    },
    /// Evaluate monotonic risk gate (ALLOW / CONFIRM / DENY)
    RiskGate {
        /// Risk level: low/0, medium/1, high/2
        #[arg(long)]
        level: String,
        /// Blast radius (non-negative integer)
        #[arg(long)]
        blast_radius: i64,
        /// Max auto-approved blast radius
        #[arg(long, default_value_t = 10)]
        max_auto_radius: i64,
    },
    /// Route task to deterministic workflow or autonomous loop
    Route {
        #[arg(long, default_value_t = false)]
        steps_known: bool,
        #[arg(long, default_value_t = false)]
        high_ambiguity: bool,
        #[arg(long, default_value_t = false)]
        needs_iterative_verification: bool,
    },
    /// Split token budget across parallel workers with exact conservation
    Allocate {
        #[arg(long)]
        total_budget: u64,
        #[arg(long)]
        workers: usize,
    },
    /// Compute compacted token total preserving pinned safety tokens
    CompactTokens {
        #[arg(long)]
        total: u64,
        #[arg(long)]
        pinned_safety: u64,
        #[arg(long)]
        max_budget: u64,
    },
}

fn run() -> Result<(), String> {
    let cli = Cli::parse();
    let output = match cli.command.unwrap_or(Commands::Demo) {
        Commands::Demo => {
            let report = build_demo_report().map_err(|e| e.to_string())?;
            serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
        }
        Commands::McpSavings {
            schema,
            payload,
            stub,
            summary,
        } => {
            let report = estimate_mcp_savings(&schema, &payload, stub, summary);
            serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
        }
        Commands::RiskGate {
            level,
            blast_radius,
            max_auto_radius,
        } => {
            let parsed = RiskLevel::from_str(&level).map_err(|e| e.to_string())?;
            let decision =
                risk_gate(parsed as i32, blast_radius, max_auto_radius).map_err(|e| e.to_string())?;
            serde_json::to_string_pretty(&json!({
                "risk_level": level,
                "blast_radius": blast_radius,
                "max_auto_radius": max_auto_radius,
                "decision": decision.as_str(),
            }))
            .map_err(|e| e.to_string())?
        }
        Commands::Route {
            steps_known,
            high_ambiguity,
            needs_iterative_verification,
        } => {
            let decision =
                select_execution_mode(steps_known, high_ambiguity, needs_iterative_verification);
            serde_json::to_string_pretty(&decision).map_err(|e| e.to_string())?
        }
        Commands::Allocate {
            total_budget,
            workers,
        } => {
            let (per_worker, remainder) =
                allocate_worker_budget(total_budget, workers).map_err(|e| e.to_string())?;
            serde_json::to_string_pretty(&json!({
                "total_budget": total_budget,
                "workers": workers,
                "per_worker": per_worker,
                "remainder": remainder,
            }))
            .map_err(|e| e.to_string())?
        }
        Commands::CompactTokens {
            total,
            pinned_safety,
            max_budget,
        } => {
            let compacted =
                compact_tokens(total, pinned_safety, max_budget).map_err(|e| e.to_string())?;
            serde_json::to_string_pretty(&json!({
                "total": total,
                "pinned_safety": pinned_safety,
                "max_budget": max_budget,
                "compacted": compacted,
            }))
            .map_err(|e| e.to_string())?
        }
    };

    println!("{output}");
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}
