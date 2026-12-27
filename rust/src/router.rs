//! Workflow vs. autonomous loop router and orchestrator/evaluator harness demo.

use crate::budget::allocate_worker_budget;
use crate::HarnessError;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionMode {
    Workflow,
    AutonomousLoop,
}

impl ExecutionMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Workflow => "workflow",
            Self::AutonomousLoop => "autonomous_loop",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RouteDecision {
    pub mode: ExecutionMode,
    pub rationale: String,
}

/// Route predictable tasks to deterministic workflows, open-ended ones to loops.
pub fn select_execution_mode(
    steps_known: bool,
    high_ambiguity: bool,
    needs_iterative_verification: bool,
) -> RouteDecision {
    if steps_known && !high_ambiguity && !needs_iterative_verification {
        return RouteDecision {
            mode: ExecutionMode::Workflow,
            rationale: "Predictable step sequence; deterministic workflow avoids loop overhead."
                .into(),
        };
    }
    if high_ambiguity || needs_iterative_verification {
        return RouteDecision {
            mode: ExecutionMode::AutonomousLoop,
            rationale: "Ambiguity or iterative verification justifies bounded loop control.".into(),
        };
    }
    RouteDecision {
        mode: ExecutionMode::Workflow,
        rationale: "Defaulting to simpler workflow until ambiguity warrants a loop.".into(),
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HarnessResult {
    pub iterations: usize,
    pub passed: bool,
    pub final_output: String,
    pub score: f64,
    pub worker_budgets: Vec<u64>,
    pub remainder_budget: u64,
}

/// Run a bounded orchestrator -> parallel workers -> evaluator loop.
pub fn run_orchestrator_evaluator<W, E>(
    subtasks: &[String],
    total_budget: u64,
    mut worker_fn: W,
    mut evaluator_fn: E,
    max_iterations: usize,
) -> Result<HarnessResult, HarnessError>
where
    W: FnMut(&str, u64) -> String,
    E: FnMut(&[String], usize) -> (bool, f64),
{
    if subtasks.is_empty() {
        return Err(HarnessError::InvalidInput(
            "subtasks must be non-empty.".into(),
        ));
    }
    if max_iterations == 0 {
        return Err(HarnessError::InvalidInput(
            "max_iterations must be positive.".into(),
        ));
    }

    let (per_worker, remainder) = allocate_worker_budget(total_budget, subtasks.len())?;
    let worker_budgets = vec![per_worker; subtasks.len()];

    let mut best_output = String::new();
    let mut best_score = -1.0_f64;
    let mut passed = false;
    let mut iterations = 0;

    for attempt in 1..=max_iterations {
        iterations = attempt;
        let outputs: Vec<String> = subtasks
            .iter()
            .zip(worker_budgets.iter())
            .map(|(task, &budget)| worker_fn(task, budget))
            .collect();
        let (ok, score) = evaluator_fn(&outputs, attempt);
        if score >= best_score {
            best_score = score;
            best_output = outputs.join("\n");
        }
        if ok {
            passed = true;
            break;
        }
    }

    Ok(HarnessResult {
        iterations,
        passed,
        final_output: best_output,
        score: best_score,
        worker_budgets,
        remainder_budget: remainder,
    })
}
