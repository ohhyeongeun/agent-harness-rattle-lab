//! High-performance Rust reference implementation mirroring `rattle/src/lib.rt` invariants.

pub mod budget;
pub mod router;
pub mod safety;
pub mod skills;

use budget::{compact_context, estimate_mcp_savings, ContextItem};
use router::{run_orchestrator_evaluator, select_execution_mode};
use safety::{classify_action, RiskLevel, ToolAction};
use serde::{Deserialize, Serialize};
use skills::{SkillMetadata, SkillRecord, SkillRegistry};
use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HarnessError {
    InvalidInput(String),
}

impl fmt::Display for HarnessError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput(msg) => write!(f, "{msg}"),
        }
    }
}

impl std::error::Error for HarnessError {}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DemoCompactionSummary {
    pub used_tokens: u64,
    pub pinned_tokens: u64,
    pub kept: Vec<String>,
    pub dropped: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DemoMcpSavingsSummary {
    pub raw_total_tokens: u64,
    pub code_exec_tokens: u64,
    pub tokens_saved: u64,
    pub savings_ratio: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DemoRouterSummary {
    pub mode: String,
    pub rationale: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DemoHarnessSummary {
    pub iterations: usize,
    pub passed: bool,
    pub worker_budgets: Vec<u64>,
    pub remainder_budget: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DemoSkillsSummary {
    pub all_metadata: Vec<String>,
    pub loaded_on_demand: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DemoReport {
    pub compaction: DemoCompactionSummary,
    pub mcp_savings: DemoMcpSavingsSummary,
    pub router: DemoRouterSummary,
    pub harness: DemoHarnessSummary,
    pub skills: DemoSkillsSummary,
    pub safety_decisions: BTreeMap<String, String>,
}

/// Build the end-to-end showcase report matching `agent_harness.cli.build_demo_report()`.
pub fn build_demo_report() -> Result<DemoReport, HarnessError> {
    let items = vec![
        ContextItem::new("system-safety-policy", 400, 100, true),
        ContextItem::new("current-task", 300, 90, false),
        ContextItem::new("old-tool-dump", 900, 10, false),
        ContextItem::new("structured-notes", 250, 70, false),
    ];
    let compacted = compact_context(&items, 1000)?;

    let mcp = estimate_mcp_savings(&[1200, 1500, 1800, 900], &[4000, 3500], 450, 300);

    let route = select_execution_mode(false, true, true);

    let subtasks = vec!["draft-spec".to_string(), "check-invariants".to_string()];
    let harness = run_orchestrator_evaluator(
        &subtasks,
        1001,
        |task, budget| format!("{task}(budget={budget})"),
        |_outputs, attempt| (attempt >= 2, 0.5 * attempt as f64),
        3,
    )?;

    let mut registry = SkillRegistry::new([
        SkillRecord::new(
            SkillMetadata::new("budget-audit", "Audit token budget", ["budget", "tokens"]),
            "Keep pinned safety items and compact low-priority dumps.",
        ),
        SkillRecord::new(
            SkillMetadata::new("sql-helper", "Query SQL tables", ["sql", "database"]),
            "Always use parameterized queries.",
        ),
    ]);
    let all_metadata: Vec<String> = registry
        .list_metadata()
        .into_iter()
        .map(|m| m.name.clone())
        .collect();
    let loaded_on_demand: Vec<String> = registry
        .match_and_load("compact my token budget")
        .into_iter()
        .map(|s| s.metadata.name.clone())
        .collect();

    let mut safety_decisions = BTreeMap::new();
    safety_decisions.insert(
        "read_file".into(),
        classify_action(&ToolAction::new("read_file", RiskLevel::Low, 1), 10)?
            .as_str()
            .to_string(),
    );
    safety_decisions.insert(
        "bulk_edit".into(),
        classify_action(&ToolAction::new("bulk_edit", RiskLevel::Low, 50), 10)?
            .as_str()
            .to_string(),
    );
    safety_decisions.insert(
        "delete_prod".into(),
        classify_action(&ToolAction::new("delete_prod", RiskLevel::High, 1), 10)?
            .as_str()
            .to_string(),
    );

    Ok(DemoReport {
        compaction: DemoCompactionSummary {
            used_tokens: compacted.used_tokens,
            pinned_tokens: compacted.pinned_tokens,
            kept: compacted.kept.into_iter().map(|i| i.key).collect(),
            dropped: compacted.dropped.into_iter().map(|i| i.key).collect(),
        },
        mcp_savings: DemoMcpSavingsSummary {
            raw_total_tokens: mcp.raw_total_tokens,
            code_exec_tokens: mcp.code_exec_tokens,
            tokens_saved: mcp.tokens_saved,
            savings_ratio: (mcp.savings_ratio * 10_000.0).round() / 10_000.0,
        },
        router: DemoRouterSummary {
            mode: route.mode.as_str().to_string(),
            rationale: route.rationale,
        },
        harness: DemoHarnessSummary {
            iterations: harness.iterations,
            passed: harness.passed,
            worker_budgets: harness.worker_budgets,
            remainder_budget: harness.remainder_budget,
        },
        skills: DemoSkillsSummary {
            all_metadata,
            loaded_on_demand,
        },
        safety_decisions,
    })
}
