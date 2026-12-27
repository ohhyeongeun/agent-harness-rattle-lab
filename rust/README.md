# agent-harness (Rust CLI)

High-performance Rust port of [`agent-harness-rattle-lab`](../README.md) with full feature, invariant, and JSON output parity.

## Features

- **Context Budgeting & Compaction (`budget`)**: `clamp_budget`, `compact_tokens`, exact worker budget conservation (`allocate_worker_budget`), priority-based `compact_context` preserving pinned safety tokens, and `estimate_mcp_savings`.
- **Workflow / Loop Router & Harness (`router`)**: `select_execution_mode` and bounded `run_orchestrator_evaluator` loop.
- **Monotonic Risk Gate (`safety`)**: `risk_gate` and `classify_action` (`ALLOW` / `CONFIRM` / `DENY`) with blast-radius thresholds.
- **Progressive Skill Disclosure (`skills`)**: `SkillRegistry` loading lightweight metadata first and full instructions only on keyword match.

## Build & Test

```bash
cargo test
cargo build --release
```

## CLI Usage

```bash
# End-to-end showcase report (matches `python3 -m agent_harness.cli`)
./target/release/agent-harness
./target/release/agent-harness demo

# Individual invariant subcommands
./target/release/agent-harness mcp-savings --schema 1200,1500,1800,900 --payload 4000,3500 --stub 450 --summary 300
./target/release/agent-harness risk-gate --level low --blast-radius 50 --max-auto-radius 10
./target/release/agent-harness route --high-ambiguity --needs-iterative-verification
./target/release/agent-harness allocate --total-budget 1001 --workers 2
./target/release/agent-harness compact-tokens --total 1500 --pinned-safety 300 --max-budget 1000
```
