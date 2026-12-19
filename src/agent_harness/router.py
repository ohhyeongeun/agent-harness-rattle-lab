"""Workflow vs. autonomous loop router and orchestrator/evaluator harness demo."""

from __future__ import annotations

from dataclasses import dataclass
from enum import Enum
from typing import Callable

from agent_harness.budget import allocate_worker_budget


class ExecutionMode(str, Enum):
    WORKFLOW = "workflow"
    AUTONOMOUS_LOOP = "autonomous_loop"


@dataclass(frozen=True)
class RouteDecision:
    mode: ExecutionMode
    rationale: str


def select_execution_mode(
    steps_known: bool,
    high_ambiguity: bool,
    needs_iterative_verification: bool,
) -> RouteDecision:
    """Route predictable tasks to deterministic workflows, open-ended ones to loops."""
    if steps_known and not high_ambiguity and not needs_iterative_verification:
        return RouteDecision(
            mode=ExecutionMode.WORKFLOW,
            rationale="Predictable step sequence; deterministic workflow avoids loop overhead.",
        )
    if high_ambiguity or needs_iterative_verification:
        return RouteDecision(
            mode=ExecutionMode.AUTONOMOUS_LOOP,
            rationale="Ambiguity or iterative verification justifies bounded loop control.",
        )
    return RouteDecision(
        mode=ExecutionMode.WORKFLOW,
        rationale="Defaulting to simpler workflow until ambiguity warrants a loop.",
    )


@dataclass(frozen=True)
class HarnessResult:
    iterations: int
    passed: bool
    final_output: str
    score: float
    worker_budgets: tuple[int, ...]
    remainder_budget: int


def run_orchestrator_evaluator(
    subtasks: list[str],
    total_budget: int,
    worker_fn: Callable[[str, int], str],
    evaluator_fn: Callable[[list[str], int], tuple[bool, float]],
    max_iterations: int = 3,
) -> HarnessResult:
    """Run a bounded orchestrator -> parallel workers -> evaluator loop."""
    if not subtasks:
        raise ValueError("subtasks must be non-empty.")
    if max_iterations <= 0:
        raise ValueError("max_iterations must be positive.")

    per_worker, remainder = allocate_worker_budget(total_budget, len(subtasks))
    worker_budgets = tuple(per_worker for _ in subtasks)

    best_output = ""
    best_score = -1.0
    passed = False
    iterations = 0

    for attempt in range(1, max_iterations + 1):
        iterations = attempt
        outputs = [worker_fn(task, budget) for task, budget in zip(subtasks, worker_budgets)]
        ok, score = evaluator_fn(outputs, attempt)
        if score >= best_score:
            best_score = score
            best_output = "\n".join(outputs)
        if ok:
            passed = True
            break

    return HarnessResult(
        iterations=iterations,
        passed=passed,
        final_output=best_output,
        score=best_score,
        worker_budgets=worker_budgets,
        remainder_budget=remainder,
    )
