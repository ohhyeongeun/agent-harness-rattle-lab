//! Context token-budget invariants, compaction, and MCP savings estimator.

use crate::HarnessError;
use serde::{Deserialize, Serialize};

/// Clamp requested token count into `[0, max_budget]`. Mirrors `rattle/src/lib.rt`.
pub fn clamp_budget(requested: u64, max_budget: u64) -> u64 {
    requested.min(max_budget)
}

/// Checked variant rejecting negative signed inputs.
pub fn clamp_budget_checked(requested: i64, max_budget: i64) -> Result<u64, HarnessError> {
    if requested < 0 || max_budget < 0 {
        return Err(HarnessError::InvalidInput(
            "Budget values must be non-negative integers.".into(),
        ));
    }
    Ok(clamp_budget(requested as u64, max_budget as u64))
}

/// Compute compacted token total preserving `pinned_safety` within `max_budget`.
pub fn compact_tokens(
    total: u64,
    pinned_safety: u64,
    max_budget: u64,
) -> Result<u64, HarnessError> {
    if pinned_safety > max_budget {
        return Err(HarnessError::InvalidInput(
            "pinned_safety cannot exceed max_budget.".into(),
        ));
    }
    if total <= pinned_safety {
        Ok(pinned_safety)
    } else if total > max_budget {
        Ok(max_budget)
    } else {
        Ok(total)
    }
}

/// Split budget across parallel workers preserving `total_budget` exactly.
/// Returns `(per_worker, remainder)` where `per_worker * worker_count + remainder == total_budget`.
pub fn allocate_worker_budget(
    total_budget: u64,
    worker_count: usize,
) -> Result<(u64, u64), HarnessError> {
    if worker_count == 0 {
        return Err(HarnessError::InvalidInput(
            "worker_count must be greater than 0.".into(),
        ));
    }
    let w = worker_count as u64;
    Ok((total_budget / w, total_budget % w))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextItem {
    pub key: String,
    pub tokens: u64,
    pub priority: i64,
    #[serde(default)]
    pub pinned_safety: bool,
}

impl ContextItem {
    pub fn new(
        key: impl Into<String>,
        tokens: u64,
        priority: i64,
        pinned_safety: bool,
    ) -> Self {
        Self {
            key: key.into(),
            tokens,
            priority,
            pinned_safety,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompactionResult {
    pub kept: Vec<ContextItem>,
    pub dropped: Vec<ContextItem>,
    pub used_tokens: u64,
    pub pinned_tokens: u64,
    pub max_budget: u64,
}

/// Keep all pinned safety items, then highest-priority items within `max_budget`.
pub fn compact_context(
    items: &[ContextItem],
    max_budget: u64,
) -> Result<CompactionResult, HarnessError> {
    let mut pinned: Vec<ContextItem> = items
        .iter()
        .filter(|item| item.pinned_safety)
        .cloned()
        .collect();
    let pinned_tokens: u64 = pinned.iter().map(|i| i.tokens).sum();

    if pinned_tokens > max_budget {
        return Err(HarnessError::InvalidInput(format!(
            "Pinned safety tokens ({pinned_tokens}) exceed max_budget ({max_budget})."
        )));
    }

    let mut optional: Vec<ContextItem> = items
        .iter()
        .filter(|item| !item.pinned_safety)
        .cloned()
        .collect();
    // Sort by (-priority, tokens, key) matching Python implementation
    optional.sort_by(|a, b| {
        b.priority
            .cmp(&a.priority)
            .then_with(|| a.tokens.cmp(&b.tokens))
            .then_with(|| a.key.cmp(&b.key))
    });

    let mut kept = Vec::with_capacity(items.len());
    kept.append(&mut pinned);
    let mut dropped = Vec::new();
    let mut used = pinned_tokens;

    for item in optional {
        if used + item.tokens <= max_budget {
            used += item.tokens;
            kept.push(item);
        } else {
            dropped.push(item);
        }
    }

    Ok(CompactionResult {
        kept,
        dropped,
        used_tokens: used,
        pinned_tokens,
        max_budget,
    })
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct McpSavingsReport {
    pub raw_tool_schema_tokens: u64,
    pub raw_intermediate_tokens: u64,
    pub code_exec_tokens: u64,
    pub raw_total_tokens: u64,
    pub tokens_saved: u64,
    pub savings_ratio: f64,
}

/// Estimate token reduction of code-execution MCP vs. raw tool-schema loops.
pub fn estimate_mcp_savings(
    tool_schema_tokens: &[u64],
    intermediate_payload_tokens: &[u64],
    code_exec_stub_tokens: u64,
    final_summary_tokens: u64,
) -> McpSavingsReport {
    let raw_schema: u64 = tool_schema_tokens.iter().sum();
    let raw_intermediate: u64 = intermediate_payload_tokens.iter().sum();
    let raw_total = raw_schema + raw_intermediate;
    let code_exec_total = code_exec_stub_tokens + final_summary_tokens;
    let tokens_saved = raw_total.saturating_sub(code_exec_total);
    let savings_ratio = if raw_total > 0 {
        tokens_saved as f64 / raw_total as f64
    } else {
        0.0
    };

    McpSavingsReport {
        raw_tool_schema_tokens: raw_schema,
        raw_intermediate_tokens: raw_intermediate,
        code_exec_tokens: code_exec_total,
        raw_total_tokens: raw_total,
        tokens_saved,
        savings_ratio,
    }
}
