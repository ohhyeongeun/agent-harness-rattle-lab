import pytest

from agent_harness.safety import RiskDecision, RiskLevel, ToolAction, classify_action, risk_gate


def test_risk_gate_monotonic_invariants():
    assert risk_gate(0, 0, 10) == RiskDecision.ALLOW
    assert risk_gate(0, 10, 10) == RiskDecision.ALLOW
    assert risk_gate(0, 11, 10) == RiskDecision.CONFIRM
    assert risk_gate(1, 0, 10) == RiskDecision.CONFIRM
    assert risk_gate(1, 50, 10) == RiskDecision.CONFIRM
    assert risk_gate(2, 0, 10) == RiskDecision.DENY
    assert risk_gate(2, 50, 10) == RiskDecision.DENY


def test_risk_gate_rejects_invalid_inputs():
    with pytest.raises(ValueError):
        risk_gate(3, 0, 10)
    with pytest.raises(ValueError):
        risk_gate(0, -1, 10)


def test_classify_action():
    assert classify_action(ToolAction("read", RiskLevel.LOW, 2), max_auto_radius=5) == RiskDecision.ALLOW
    assert classify_action(ToolAction("write_many", RiskLevel.LOW, 20), max_auto_radius=5) == RiskDecision.CONFIRM
    assert classify_action(ToolAction("wipe", RiskLevel.HIGH, 1), max_auto_radius=5) == RiskDecision.DENY
