use agent_harness_rattle_lab::budget::{
    allocate_worker_budget, clamp_budget, clamp_budget_checked, compact_context, compact_tokens,
    estimate_mcp_savings, ContextItem,
};
use agent_harness_rattle_lab::build_demo_report;
use agent_harness_rattle_lab::router::{
    run_orchestrator_evaluator, select_execution_mode, ExecutionMode,
};
use agent_harness_rattle_lab::safety::{classify_action, risk_gate, RiskDecision, RiskLevel, ToolAction};
use agent_harness_rattle_lab::skills::{SkillMetadata, SkillRecord, SkillRegistry};
use std::collections::BTreeSet;
use std::process::Command;

#[test]
fn test_clamp_budget_invariants() {
    assert_eq!(clamp_budget(50, 100), 50);
    assert_eq!(clamp_budget(100, 100), 100);
    assert_eq!(clamp_budget(250, 100), 100);
    assert_eq!(clamp_budget(0, 0), 0);
    assert!(clamp_budget_checked(-1, 100).is_err());
    assert!(clamp_budget_checked(10, -1).is_err());
}

#[test]
fn test_compact_tokens_preserves_safety_and_bound() {
    assert_eq!(compact_tokens(100, 300, 1000).unwrap(), 300);
    assert_eq!(compact_tokens(600, 300, 1000).unwrap(), 600);
    assert_eq!(compact_tokens(1500, 300, 1000).unwrap(), 1000);
    assert!(compact_tokens(500, 1200, 1000).is_err());
}

#[test]
fn test_allocate_worker_budget_conservation() {
    for total in [0_u64, 1, 7, 100, 1001] {
        for workers in [1_usize, 2, 3, 5] {
            let (per_worker, remainder) = allocate_worker_budget(total, workers).unwrap();
            assert_eq!(per_worker * workers as u64 + remainder, total);
            assert!(remainder < workers as u64);
        }
    }
    assert!(allocate_worker_budget(100, 0).is_err());
}

#[test]
fn test_compact_context_keeps_pinned_and_drops_lowest_priority() {
    let items = vec![
        ContextItem::new("safety", 400, 1, true),
        ContextItem::new("low", 500, 10, false),
        ContextItem::new("high", 450, 90, false),
    ];
    let result = compact_context(&items, 900).unwrap();
    assert_eq!(result.used_tokens, 850);
    assert_eq!(result.pinned_tokens, 400);
    let kept_keys: BTreeSet<&str> = result.kept.iter().map(|i| i.key.as_str()).collect();
    assert_eq!(kept_keys, BTreeSet::from(["safety", "high"]));
    let dropped_keys: Vec<&str> = result.dropped.iter().map(|i| i.key.as_str()).collect();
    assert_eq!(dropped_keys, vec!["low"]);
}

#[test]
fn test_compact_context_rejects_pinned_exceeding_budget() {
    let items = vec![ContextItem::new("safety", 1200, 1, true)];
    assert!(compact_context(&items, 1000).is_err());
}

#[test]
fn test_estimate_mcp_savings() {
    let report = estimate_mcp_savings(&[1000, 2000], &[3000], 400, 200);
    assert_eq!(report.raw_total_tokens, 6000);
    assert_eq!(report.code_exec_tokens, 600);
    assert_eq!(report.tokens_saved, 5400);
    assert!((report.savings_ratio - 0.9).abs() < 1e-9);
}

#[test]
fn test_select_execution_mode() {
    assert_eq!(select_execution_mode(true, false, false).mode, ExecutionMode::Workflow);
    assert_eq!(
        select_execution_mode(false, true, false).mode,
        ExecutionMode::AutonomousLoop
    );
    assert_eq!(
        select_execution_mode(true, false, true).mode,
        ExecutionMode::AutonomousLoop
    );
    assert_eq!(select_execution_mode(false, false, false).mode, ExecutionMode::Workflow);
}

#[test]
fn test_orchestrator_evaluator_conserves_budget_and_stops_on_pass() {
    let subtasks = vec!["a".into(), "b".into(), "c".into()];
    let result = run_orchestrator_evaluator(
        &subtasks,
        100,
        |t, b| format!("{t}:{b}"),
        |_outs, attempt| (attempt == 2, 0.5 * attempt as f64),
        4,
    )
    .unwrap();
    assert!(result.passed);
    assert_eq!(result.iterations, 2);
    let total: u64 = result.worker_budgets.iter().sum::<u64>() + result.remainder_budget;
    assert_eq!(total, 100);
}

#[test]
fn test_risk_gate_monotonic_invariants() {
    assert_eq!(risk_gate(0, 0, 10).unwrap(), RiskDecision::Allow);
    assert_eq!(risk_gate(0, 10, 10).unwrap(), RiskDecision::Allow);
    assert_eq!(risk_gate(0, 11, 10).unwrap(), RiskDecision::Confirm);
    assert_eq!(risk_gate(1, 0, 10).unwrap(), RiskDecision::Confirm);
    assert_eq!(risk_gate(1, 50, 10).unwrap(), RiskDecision::Confirm);
    assert_eq!(risk_gate(2, 0, 10).unwrap(), RiskDecision::Deny);
    assert_eq!(risk_gate(2, 50, 10).unwrap(), RiskDecision::Deny);
}

#[test]
fn test_risk_gate_rejects_invalid_inputs() {
    assert!(risk_gate(3, 0, 10).is_err());
    assert!(risk_gate(0, -1, 10).is_err());
    assert!(risk_gate(0, 1, -1).is_err());
}

#[test]
fn test_classify_action() {
    assert_eq!(
        classify_action(&ToolAction::new("read", RiskLevel::Low, 2), 5).unwrap(),
        RiskDecision::Allow
    );
    assert_eq!(
        classify_action(&ToolAction::new("write_many", RiskLevel::Low, 20), 5).unwrap(),
        RiskDecision::Confirm
    );
    assert_eq!(
        classify_action(&ToolAction::new("wipe", RiskLevel::High, 1), 5).unwrap(),
        RiskDecision::Deny
    );
}

#[test]
fn test_progressive_skill_disclosure() {
    let mut reg = SkillRegistry::new([
        SkillRecord::new(
            SkillMetadata::new("alpha", "Alpha skill", ["alpha", "token"]),
            "Full alpha body",
        ),
        SkillRecord::new(
            SkillMetadata::new("beta", "Beta skill", ["beta", "sql"]),
            "Full beta body",
        ),
    ]);
    assert_eq!(reg.list_metadata().len(), 2);
    assert!(reg.loaded_names.is_empty());

    let matched = reg.match_and_load("need help with token budget");
    let matched_names: Vec<&str> = matched.iter().map(|m| m.metadata.name.as_str()).collect();
    assert_eq!(matched_names, vec!["alpha"]);
    assert_eq!(reg.loaded_names, BTreeSet::from(["alpha".to_string()]));
}

#[test]
fn test_demo_report_and_cli_binary() {
    let report = build_demo_report().unwrap();
    assert!(report.compaction.used_tokens <= 1000);
    assert!(report
        .compaction
        .kept
        .iter()
        .any(|k| k == "system-safety-policy"));
    assert!(report.mcp_savings.tokens_saved > 0);
    assert!(report.harness.passed);
    assert_eq!(
        report.safety_decisions.get("delete_prod").map(String::as_str),
        Some("DENY")
    );

    let bin = env!("CARGO_BIN_EXE_agent-harness");
    let out = Command::new(bin).output().expect("run agent-harness");
    assert!(out.status.success());
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.contains("mcp_savings"));
    let parsed: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    assert_eq!(parsed["safety_decisions"]["delete_prod"], "DENY");

    let out_gate = Command::new(bin)
        .args(["risk-gate", "--level", "high", "--blast-radius", "1"])
        .output()
        .expect("run risk-gate");
    assert!(out_gate.status.success());
    let gate_json: serde_json::Value =
        serde_json::from_str(&String::from_utf8(out_gate.stdout).unwrap()).unwrap();
    assert_eq!(gate_json["decision"], "DENY");
}
