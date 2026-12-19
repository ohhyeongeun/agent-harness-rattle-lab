"""Permission gating and blast-radius classifier mirroring rattle/src/lib.rt."""

from __future__ import annotations

from dataclasses import dataclass
from enum import IntEnum


class RiskLevel(IntEnum):
    LOW = 0
    MEDIUM = 1
    HIGH = 2


class RiskDecision(IntEnum):
    ALLOW = 0
    CONFIRM = 1
    DENY = 2


def risk_gate(risk_level: int, blast_radius: int, max_auto_radius: int) -> RiskDecision:
    """Monotonic decision rule: 0 = ALLOW, 1 = CONFIRM, 2 = DENY."""
    if risk_level not in (0, 1, 2):
        raise ValueError("risk_level must be 0 (LOW), 1 (MEDIUM), or 2 (HIGH).")
    if blast_radius < 0 or max_auto_radius < 0:
        raise ValueError("blast_radius and max_auto_radius must be non-negative.")
    if risk_level == RiskLevel.HIGH:
        return RiskDecision.DENY
    if risk_level == RiskLevel.MEDIUM or blast_radius > max_auto_radius:
        return RiskDecision.CONFIRM
    return RiskDecision.ALLOW


@dataclass(frozen=True)
class ToolAction:
    name: str
    risk_level: RiskLevel
    blast_radius: int
    reason: str = ""


def classify_action(action: ToolAction, max_auto_radius: int = 10) -> RiskDecision:
    """Classify a sandboxed tool action against max_auto_radius."""
    return risk_gate(int(action.risk_level), action.blast_radius, max_auto_radius)
