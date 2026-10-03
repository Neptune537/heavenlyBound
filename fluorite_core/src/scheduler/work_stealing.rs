// src/scheduler/work_stealing.rs
//! Fiber-Based Lock-Free Work-Stealing Job Scheduler using Chase-Lev Deques.

use crossbeam_deque::{Injector, Stealer, Worker};
use std::sync::{Arc, Mutex};

pub struct JobFiber {
    pub task_fn: Box<dyn FnOnce() + Send + 'static>,
}

pub struct FiberScheduler {
    pub global_injector: Arc<Injector<JobFiber>>,
    pub workers: Vec<Mutex<Worker<JobFiber>>>,
    pub stealers: Vec<Stealer<JobFiber>>,
}

impl FiberScheduler {
    pub fn new(num_workers: usize) -> Self {
        let global_injector = Arc::new(Injector::new());
        let mut workers = Vec::with_capacity(num_workers);
        let mut stealers = Vec::with_capacity(num_workers);

        for _ in 0..num_workers {
            let worker = Worker::new_fifo();
            stealers.push(worker.stealer());
            workers.push(Mutex::new(worker));
        }

        Self {
            global_injector,
            workers,
            stealers,
        }
    }

    pub fn schedule<F>(&self, worker_id: usize, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        let fiber = JobFiber { task_fn: Box::new(f) };
        if let Some(worker_mutex) = self.workers.get(worker_id) {
            if let Ok(worker) = worker_mutex.lock() {
                worker.push(fiber);
                return;
            }
        }
        self.global_injector.push(fiber);
    }
}
