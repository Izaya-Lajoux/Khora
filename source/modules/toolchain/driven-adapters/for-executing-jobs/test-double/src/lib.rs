//! Executes nothing: records each job, and fails those of the tasks that it is told to fail.

use std::cell::RefCell;
use toolchain_driven_port_for_executing_jobs::{ForExecutingJobs, Job, Outcome, Task};

#[derive(Debug, Default)]
pub struct RecordingExecutor {
    failing_tasks: Vec<Task>,
    executed: RefCell<Vec<Job>>,
}

impl RecordingExecutor {
    /// An executor whose jobs fail for these tasks, and succeed for the others.
    pub fn failing(tasks: &[Task]) -> Self {
        Self {
            failing_tasks: tasks.to_vec(),
            executed: RefCell::default(),
        }
    }

    /// The jobs executed so far, in order.
    pub fn executed(&self) -> Vec<Job> {
        self.executed.borrow().clone()
    }
}

impl ForExecutingJobs for &RecordingExecutor {
    fn execute(&self, job: &Job) -> Outcome {
        self.executed.borrow_mut().push(job.clone());
        let succeeded = !self.failing_tasks.contains(&job.task);
        Outcome {
            succeeded,
            artifacts: Vec::new(),
            log: if succeeded {
                String::new()
            } else {
                format!("{:?} failed", job.task)
            },
        }
    }
}
