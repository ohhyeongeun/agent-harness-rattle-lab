"""End-to-end showcase CLI: python3 -m agent_harness.cli"""

from __future__ import annotations

import json

from agent_harness.budget import (
    ContextItem,
    compact_context,
    estimate_mcp_savings,
)
from agent_harness.router import run_orchestrator_evaluator, select_execution_mode
from agent_harness.safety import RiskLevel, ToolAction, classify_action
from agent_harness.skills import SkillMetadata, SkillRecord, SkillRegistry


def build_demo_report() -> dict[str, object]:
    items = [
        ContextItem("system-safety-policy", tokens=400, priority=100, pinned_safety=True),
        ContextItem("current-task", tokens=300, priority=90),
        ContextItem("old-tool-dump", tokens=900, priority=10),
        ContextItem("structured-notes", tokens=250, priority=70),
    ]
    compacted = compact_context(items, max_budget=1000)

    mcp = estimate_mcp_savings(
        tool_schema_tokens=[1200, 1500, 1800, 900],
        intermediate_payload_tokens=[4000, 3500],
        code_exec_stub_tokens=450,
        final_summary_tokens=300,
    )

    route = select_execution_mode(
        steps_known=False,
        high_ambiguity=True,
        needs_iterative_verification=True,
    )

    harness = run_orchestrator_evaluator(
        subtasks=["draft-spec", "check-invariants"],
        total_budget=1001,
        worker_fn=lambda task, budget: f"{task}(budget={budget})",
        evaluator_fn=lambda outputs, attempt: (attempt >= 2, 0.5 * attempt),
        max_iterations=3,
    )

    registry = SkillRegistry(
        [
            SkillRecord(
                metadata=SkillMetadata("budget-audit", "Audit token budget", ("budget", "tokens")),
                instructions="Keep pinned safety items and compact low-priority dumps.",
            ),
            SkillRecord(
                metadata=SkillMetadata("sql-helper", "Query SQL tables", ("sql", "database")),
                instructions="Always use parameterized queries.",
            ),
        ]
    )
    loaded = [s.metadata.name for s in registry.match_and_load("compact my token budget")]

    decisions = {
        "read_file": classify_action(ToolAction("read_file", RiskLevel.LOW, blast_radius=1)).name,
        "bulk_edit": classify_action(ToolAction("bulk_edit", RiskLevel.LOW, blast_radius=50)).name,
        "delete_prod": classify_action(ToolAction("delete_prod", RiskLevel.HIGH, blast_radius=1)).name,
    }

    return {
        "compaction": {
            "used_tokens": compacted.used_tokens,
            "pinned_tokens": compacted.pinned_tokens,
            "kept": [i.key for i in compacted.kept],
            "dropped": [i.key for i in compacted.dropped],
        },
        "mcp_savings": {
            "raw_total_tokens": mcp.raw_total_tokens,
            "code_exec_tokens": mcp.code_exec_tokens,
            "tokens_saved": mcp.tokens_saved,
            "savings_ratio": round(mcp.savings_ratio, 4),
        },
        "router": {"mode": route.mode.value, "rationale": route.rationale},
        "harness": {
            "iterations": harness.iterations,
            "passed": harness.passed,
            "worker_budgets": list(harness.worker_budgets),
            "remainder_budget": harness.remainder_budget,
        },
        "skills": {
            "all_metadata": [m.name for m in registry.list_metadata()],
            "loaded_on_demand": loaded,
        },
        "safety_decisions": decisions,
    }


def main() -> int:
    print(json.dumps(build_demo_report(), indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
