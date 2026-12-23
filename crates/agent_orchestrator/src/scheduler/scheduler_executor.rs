//! Bounded parallel `tokio` scheduler driving a [`TaskDag`] to completion.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tokio::sync::Semaphore;
use tokio::task::JoinSet;
use tracing::{info, warn};

use crate::dag::dag_engine::{DagNodeSnapshot, TaskDag, TaskId, TaskNode, TaskStatus};
use crate::error::{AgentOrchestratorError, Result};

/// Result produced by a specialist sub-agent executing one [`TaskNode`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskOutcome {
    pub task_id: TaskId,
    pub summary: String,
    pub modified_files: Vec<String>,
    pub elapsed_ms: u64,
}

/// Async handler interface invoked by [`SchedulerExecutor`] for each ready DAG task.
pub trait TaskExecutor: Send + Sync + 'static {
    fn execute<'a>(
        &'a self,
        task: TaskNode,
    ) -> Pin<Box<dyn Future<Output = Result<TaskOutcome>> + Send + 'a>>;
}

/// Concurrency and retry configuration for [`SchedulerExecutor`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchedulerConfig {
    pub max_parallel_tasks: usize,
    pub max_retries: usize,
    pub task_timeout_secs: u64,
    pub fail_fast: bool,
}

impl Default for SchedulerConfig {
    fn default() -> Self {
        Self {
            max_parallel_tasks: 4,
            max_retries: 1,
            task_timeout_secs: 180,
            fail_fast: false,
        }
    }
}

/// Aggregated report returned after scheduling all reachable DAG tasks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduleReport {
    pub succeeded: Vec<TaskOutcome>,
    pub failed: Vec<TaskId>,
    pub skipped: Vec<TaskId>,
    pub snapshots: Vec<DagNodeSnapshot>,
    pub total_elapsed_ms: u64,
}

/// Runs ready tasks from a [`TaskDag`] concurrently up to `max_parallel_tasks`.
#[derive(Debug, Clone)]
pub struct SchedulerExecutor {
    config: SchedulerConfig,
}

impl SchedulerExecutor {
    /// Creates a new bounded scheduler after validating concurrency settings.
    pub fn new(config: SchedulerConfig) -> Result<Self> {
        if config.max_parallel_tasks == 0 {
            return Err(AgentOrchestratorError::InvalidState(
                "max_parallel_tasks must be greater than zero".to_owned(),
            ));
        }
        Ok(Self { config })
    }

    /// Executes the entire DAG until every node reaches a terminal state.
    pub async fn run<E>(&self, dag: &mut TaskDag, executor: Arc<E>) -> Result<ScheduleReport>
    where
        E: TaskExecutor,
    {
        dag.validate_acyclic()?;
        let started_all = Instant::now();
        let semaphore = Arc::new(Semaphore::new(self.config.max_parallel_tasks));
        let mut join_set: JoinSet<(TaskId, usize, Result<TaskOutcome>)> = JoinSet::new();
        let mut succeeded = Vec::new();
        let mut failed = Vec::new();
        let mut skipped = Vec::new();
        let mut abort_remaining = false;

        loop {
            if !abort_remaining {
                for task in dag.ready_tasks() {
                    if join_set.len() >= self.config.max_parallel_tasks {
                        break;
                    }
                    let task_id = task.id.clone();
                    dag.mark_running(&task_id)?;
                    let attempt_cap = self.config.max_retries.saturating_add(1);
                    let timeout_dur = Duration::from_secs(self.config.task_timeout_secs.max(1));
                    let permit_pool = Arc::clone(&semaphore);
                    let worker = Arc::clone(&executor);

                    join_set.spawn(async move {
                        let _permit = match permit_pool.acquire_owned().await {
                            Ok(permit) => permit,
                            Err(_) => {
                                return (
                                    task_id,
                                    0,
                                    Err(AgentOrchestratorError::InvalidState(
                                        "scheduler semaphore closed".to_owned(),
                                    )),
                                );
                            }
                        };

                        let mut last_err = None;
                        for attempt in 1..=attempt_cap {
                            let res = tokio::time::timeout(timeout_dur, worker.execute(task.clone())).await;
                            match res {
                                Ok(Ok(outcome)) => return (task_id, attempt, Ok(outcome)),
                                Ok(Err(err)) => {
                                    last_err = Some(err);
                                }
                                Err(_) => {
                                    last_err = Some(AgentOrchestratorError::Timeout(format!(
                                        "task '{task_id}' exceeded {}s timeout",
                                        timeout_dur.as_secs()
                                    )));
                                }
                            }
                        }

                        let reason = last_err
                            .map_or_else(|| "unknown error".to_owned(), |e| e.to_string());
                        (
                            task_id.clone(),
                            attempt_cap,
                            Err(AgentOrchestratorError::TaskFailed {
                                task_id: task_id.to_string(),
                                attempts: attempt_cap,
                                reason,
                            }),
                        )
                    });
                }
            }

            if join_set.is_empty() {
                break;
            }

            let Some(joined) = join_set.join_next().await else {
                break;
            };
            let (task_id, attempts, outcome_res) = joined.map_err(|err| {
                AgentOrchestratorError::InvalidState(format!("scheduler task panicked: {err}"))
            })?;

            match outcome_res {
                Ok(outcome) => {
                    info!(
                        target: "agent_orchestrator",
                        task_id = %task_id,
                        attempts,
                        elapsed_ms = outcome.elapsed_ms,
                        "DAG task succeeded"
                    );
                    dag.mark_succeeded(&task_id)?;
                    succeeded.push(outcome);
                }
                Err(err) => {
                    warn!(
                        target: "agent_orchestrator",
                        task_id = %task_id,
                        attempts,
                        error = %err,
                        "DAG task failed"
                    );
                    let newly_skipped =
                        dag.mark_failed_and_skip_dependents(&task_id, err.to_string())?;
                    failed.push(task_id);
                    skipped.extend(newly_skipped);
                    if self.config.fail_fast {
                        abort_remaining = true;
                        join_set.abort_all();
                    }
                }
            }
        }

        let snapshots = dag.snapshots();
        let residual_skipped: Vec<TaskId> = snapshots
            .iter()
            .filter(|s| s.status == TaskStatus::Skipped && !skipped.contains(&s.id))
            .map(|s| s.id.clone())
            .collect();
        skipped.extend(residual_skipped);

        Ok(ScheduleReport {
            succeeded,
            failed,
            skipped,
            snapshots,
            total_elapsed_ms: started_all.elapsed().as_millis() as u64,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::planner::planner_engine::{PlannerConfig, PlannerEngine};

    struct StubExecutor;

    impl TaskExecutor for StubExecutor {
        fn execute<'a>(
            &'a self,
            task: TaskNode,
        ) -> Pin<Box<dyn Future<Output = Result<TaskOutcome>> + Send + 'a>> {
            Box::pin(async move {
                Ok(TaskOutcome {
                    task_id: task.id,
                    summary: format!("completed {}", task.title),
                    modified_files: task.target_paths,
                    elapsed_ms: 1,
                })
            })
        }
    }

    #[tokio::test]
    async fn executes_all_dag_steps_in_dependency_order() -> Result<()> {
        let planner = PlannerEngine::new(PlannerConfig::default())?;
        let plan = planner.build_plan("Implement MCP host", &["a.rs".to_owned(), "b.rs".to_owned()])?;
        let mut dag = plan.into_dag()?;
        let scheduler = SchedulerExecutor::new(SchedulerConfig::default())?;
        let report = scheduler.run(&mut dag, Arc::new(StubExecutor)).await?;
        assert_eq!(report.succeeded.len(), 5);
        assert!(report.failed.is_empty());
        assert!(report.skipped.is_empty());
        Ok(())
    }
}
