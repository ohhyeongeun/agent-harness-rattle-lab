from agent_harness.router import ExecutionMode, run_orchestrator_evaluator, select_execution_mode


def test_select_execution_mode():
    assert select_execution_mode(True, False, False).mode == ExecutionMode.WORKFLOW
    assert select_execution_mode(False, True, False).mode == ExecutionMode.AUTONOMOUS_LOOP
    assert select_execution_mode(True, False, True).mode == ExecutionMode.AUTONOMOUS_LOOP


def test_orchestrator_evaluator_conserves_budget_and_stops_on_pass():
    result = run_orchestrator_evaluator(
        subtasks=["a", "b", "c"],
        total_budget=100,
        worker_fn=lambda t, b: f"{t}:{b}",
        evaluator_fn=lambda outs, attempt: (attempt == 2, 0.5 * attempt),
        max_iterations=4,
    )
    assert result.passed is True
    assert result.iterations == 2
    assert sum(result.worker_budgets) + result.remainder_budget == 100
