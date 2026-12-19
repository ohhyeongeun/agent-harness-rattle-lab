"""Context token-budget invariants, compaction, and MCP savings estimator."""

from __future__ import annotations

from dataclasses import dataclass
from typing import Iterable, Sequence


def clamp_budget(requested: int, max_budget: int) -> int:
    """Clamp requested token count into [0, max_budget]. Mirrors rattle/src/lib.rt."""
    if requested < 0 or max_budget < 0:
        raise ValueError("Budget values must be non-negative integers.")
    return max_budget if requested > max_budget else requested


def compact_tokens(total: int, pinned_safety: int, max_budget: int) -> int:
    """Compute compacted token total preserving pinned_safety within max_budget."""
    if total < 0 or pinned_safety < 0 or max_budget < 0:
        raise ValueError("Token counts must be non-negative integers.")
    if pinned_safety > max_budget:
        raise ValueError("pinned_safety cannot exceed max_budget.")
    if total <= pinned_safety:
        return pinned_safety
    if total > max_budget:
        return max_budget
    return total


def allocate_worker_budget(total_budget: int, worker_count: int) -> tuple[int, int]:
    """Split budget across parallel workers preserving total_budget exactly."""
    if total_budget < 0:
        raise ValueError("total_budget must be non-negative.")
    if worker_count <= 0:
        raise ValueError("worker_count must be greater than 0.")
    per_worker, remainder = divmod(total_budget, worker_count)
    return per_worker, remainder


@dataclass(frozen=True)
class ContextItem:
    key: str
    tokens: int
    priority: int  # higher is kept longer
    pinned_safety: bool = False

    def __post_init__(self) -> None:
        if self.tokens < 0:
            raise ValueError(f"ContextItem '{self.key}' tokens must be non-negative.")


@dataclass(frozen=True)
class CompactionResult:
    kept: tuple[ContextItem, ...]
    dropped: tuple[ContextItem, ...]
    used_tokens: int
    pinned_tokens: int
    max_budget: int


def compact_context(items: Sequence[ContextItem], max_budget: int) -> CompactionResult:
    """Keep all pinned safety items, then highest-priority items within max_budget."""
    if max_budget < 0:
        raise ValueError("max_budget must be non-negative.")

    pinned = [item for item in items if item.pinned_safety]
    pinned_tokens = sum(item.tokens for item in pinned)
    if pinned_tokens > max_budget:
        raise ValueError(
            f"Pinned safety tokens ({pinned_tokens}) exceed max_budget ({max_budget})."
        )

    optional = sorted(
        (item for item in items if not item.pinned_safety),
        key=lambda item: (-item.priority, item.tokens, item.key),
    )

    kept: list[ContextItem] = list(pinned)
    dropped: list[ContextItem] = []
    used = pinned_tokens

    for item in optional:
        if used + item.tokens <= max_budget:
            kept.append(item)
            used += item.tokens
        else:
            dropped.append(item)

    return CompactionResult(
        kept=tuple(kept),
        dropped=tuple(dropped),
        used_tokens=used,
        pinned_tokens=pinned_tokens,
        max_budget=max_budget,
    )


@dataclass(frozen=True)
class McpSavingsReport:
    raw_tool_schema_tokens: int
    raw_intermediate_tokens: int
    code_exec_tokens: int
    raw_total_tokens: int
    tokens_saved: int
    savings_ratio: float


def estimate_mcp_savings(
    tool_schema_tokens: Iterable[int],
    intermediate_payload_tokens: Iterable[int],
    code_exec_stub_tokens: int,
    final_summary_tokens: int,
) -> McpSavingsReport:
    """Estimate token reduction of code-execution MCP vs. raw tool-schema loops."""
    schema_list = list(tool_schema_tokens)
    payload_list = list(intermediate_payload_tokens)
    if any(v < 0 for v in schema_list) or any(v < 0 for v in payload_list):
        raise ValueError("Token counts must be non-negative.")
    if code_exec_stub_tokens < 0 or final_summary_tokens < 0:
        raise ValueError("Token counts must be non-negative.")

    raw_schema = sum(schema_list)
    raw_intermediate = sum(payload_list)
    raw_total = raw_schema + raw_intermediate
    code_exec_total = code_exec_stub_tokens + final_summary_tokens
    tokens_saved = max(0, raw_total - code_exec_total)
    ratio = (tokens_saved / raw_total) if raw_total > 0 else 0.0

    return McpSavingsReport(
        raw_tool_schema_tokens=raw_schema,
        raw_intermediate_tokens=raw_intermediate,
        code_exec_tokens=code_exec_total,
        raw_total_tokens=raw_total,
        tokens_saved=tokens_saved,
        savings_ratio=ratio,
    )
