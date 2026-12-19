# Rattle Pilot (`rattle/`) — Uncompiled Experimental Stub

> **Status: Uncompiled Experimental Stub**  
> The `anthropics/rattle` toolchain requires bootstrapping from source (~32 GiB RAM, ~4–6 hr build; no prebuilt compiler binary). That toolchain is **not installed** in this environment, so the `.rt` and `.antt` files here have **not** been type-checked, compiled, or machine-verified.

This directory mirrors the discrete integer invariants implemented and tested in [`src/agent_harness/`](../src/agent_harness/):

| File | Purpose |
| --- | --- |
| `src/lib.rt` | Pure integer kernels annotated with `#[total]`, `#[never_panics]`, `requires`, and `ensures` |
| `specs/Lib.antt` | Specification contracts matching `clamp_budget`, `compact_tokens`, `allocate_worker_budget`, and `risk_gate` |
| `proofs/Lib.antt` | Proof skeletons (`grind_qf` / `?` placeholder obligations) for checking once a Rattle compiler is available |

## Invariants Specified

1. **`clamp_budget(requested, max_budget)`**: Result is always within `[0, max_budget]`.
2. **`compact_tokens(total, pinned_safety, max_budget)`**: Compaction never exceeds `max_budget` and never drops pinned safety tokens (given `pinned_safety <= max_budget`).
3. **`allocate_worker_budget(total_budget, worker_count)`**: Returns `(per_worker, remainder)` conserving `per_worker * worker_count + remainder == total_budget` for `worker_count > 0`.
4. **`risk_gate(risk_level, blast_radius, max_auto_radius)`**: Monotonic decision rule (`0 = allow`, `1 = confirm`, `2 = deny`) ensuring high-risk or large blast-radius actions never auto-execute.

## Planned Verification (When Toolchain Is Available)

```bash
# Not run in this environment (Rattle compiler not installed)
rattle build --unproved
rattle check
```
