import pytest

from agent_harness.budget import (
    ContextItem,
    allocate_worker_budget,
    clamp_budget,
    compact_context,
    compact_tokens,
    estimate_mcp_savings,
)


def test_clamp_budget_invariants():
    assert clamp_budget(50, 100) == 50
    assert clamp_budget(100, 100) == 100
    assert clamp_budget(250, 100) == 100
    assert clamp_budget(0, 0) == 0


def test_compact_tokens_preserves_safety_and_bound():
    assert compact_tokens(100, 300, 1000) == 300
    assert compact_tokens(600, 300, 1000) == 600
    assert compact_tokens(1500, 300, 1000) == 1000
    with pytest.raises(ValueError):
        compact_tokens(500, 1200, 1000)


def test_allocate_worker_budget_conservation():
    for total in (0, 1, 7, 100, 1001):
        for workers in (1, 2, 3, 5):
            per_worker, remainder = allocate_worker_budget(total, workers)
            assert per_worker * workers + remainder == total
            assert 0 <= remainder < workers


def test_compact_context_keeps_pinned_and_drops_lowest_priority():
    items = [
        ContextItem("safety", tokens=400, priority=1, pinned_safety=True),
        ContextItem("low", tokens=500, priority=10),
        ContextItem("high", tokens=450, priority=90),
    ]
    result = compact_context(items, max_budget=900)
    assert result.used_tokens == 850
    assert result.pinned_tokens == 400
    assert {i.key for i in result.kept} == {"safety", "high"}
    assert [i.key for i in result.dropped] == ["low"]


def test_estimate_mcp_savings():
    report = estimate_mcp_savings([1000, 2000], [3000], code_exec_stub_tokens=400, final_summary_tokens=200)
    assert report.raw_total_tokens == 6000
    assert report.code_exec_tokens == 600
    assert report.tokens_saved == 5400
    assert report.savings_ratio == pytest.approx(0.9)
