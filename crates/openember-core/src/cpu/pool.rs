//! A small persistent worker pool for the CPU solver.
//!
//! Passes split the grid into z slabs and hand one job per slab to this pool.
//! Workers stay alive for the life of the solver, so a sweep does not pay a
//! thread spawn on every call. Every job finishes before `run` returns.
//!
//! The pool only runs jobs and waits for them. It does no reduction, so the
//! float result of a pass is the same for any worker count.

use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;

type Job = Box<dyn FnOnce() + Send + 'static>;

struct State {
    queue: VecDeque<Job>,
    remaining: usize,
    shutdown: bool,
}

struct Inner {
    state: Mutex<State>,
    ready: Condvar,
    done: Condvar,
}

/// Persistent workers shared by all phases of one CPU solver.
pub(crate) struct Pool {
    inner: Arc<Inner>,
    workers: Vec<JoinHandle<()>>,
    dispatch: Mutex<()>,
    threads: usize,
}

impl Pool {
    /// Builds a pool with `threads` workers. One means the caller runs inline.
    pub(crate) fn new(threads: usize) -> Self {
        #[cfg(target_arch = "wasm32")]
        let threads = 1;
        let threads = threads.clamp(1, 64);
        let inner = Arc::new(Inner {
            state: Mutex::new(State {
                queue: VecDeque::new(),
                remaining: 0,
                shutdown: false,
            }),
            ready: Condvar::new(),
            done: Condvar::new(),
        });
        let mut workers = Vec::new();
        if threads > 1 {
            for index in 0..threads {
                let shared = Arc::clone(&inner);
                let handle = std::thread::Builder::new()
                    .name(format!("openember-solver-{index}"))
                    .spawn(move || worker(shared))
                    .expect("spawn solver worker");
                workers.push(handle);
            }
        }
        Self {
            inner,
            workers,
            dispatch: Mutex::new(()),
            threads,
        }
    }

    /// The worker count this pool runs jobs on.
    pub(crate) fn threads(&self) -> usize {
        self.threads
    }

    /// Runs all jobs and waits for every one to finish.
    ///
    /// Jobs borrow caller data through their closures. The lifetime is erased
    /// only while dispatching and the wait below guarantees that no worker can
    /// still hold a job when this function returns, so the borrows stay valid.
    #[allow(unsafe_code)]
    pub(crate) fn run<'a>(&self, jobs: Vec<Box<dyn FnOnce() + Send + 'a>>) {
        if jobs.is_empty() {
            return;
        }
        if self.threads <= 1 || jobs.len() == 1 {
            for job in jobs {
                job();
            }
            return;
        }
        let _guard = self.dispatch.lock().expect("solver pool dispatch lock");
        // SAFETY: `run` waits until every queued job has finished before it
        // returns, so a job cannot outlive the `'a` borrows it captured.
        let jobs: Vec<Job> = jobs
            .into_iter()
            .map(|job| {
                let job: Box<dyn FnOnce() + Send + 'a> = job;
                unsafe { std::mem::transmute::<Box<dyn FnOnce() + Send + 'a>, Job>(job) }
            })
            .collect();
        let mut state = self.inner.state.lock().expect("solver pool state lock");
        state.remaining = jobs.len();
        state.queue.extend(jobs);
        self.inner.ready.notify_all();
        while state.remaining > 0 {
            state = self.inner.done.wait(state).expect("solver pool wait");
        }
    }
}

impl Drop for Pool {
    fn drop(&mut self) {
        {
            let mut state = self.inner.state.lock().expect("solver pool state lock");
            state.shutdown = true;
        }
        self.inner.ready.notify_all();
        for worker in self.workers.drain(..) {
            let _ = worker.join();
        }
    }
}

fn worker(shared: Arc<Inner>) {
    loop {
        let job = {
            let mut state = shared.state.lock().expect("solver pool state lock");
            while state.queue.is_empty() && !state.shutdown {
                state = shared.ready.wait(state).expect("solver pool wait");
            }
            if let Some(job) = state.queue.pop_front() {
                job
            } else {
                return;
            }
        };
        job();
        let mut state = shared.state.lock().expect("solver pool state lock");
        state.remaining -= 1;
        if state.remaining == 0 {
            shared.done.notify_all();
        }
    }
}

/// The default worker count: `OPENEMBER_THREADS` when set, otherwise the
/// machine's available parallelism, capped at 64 and forced to one on wasm.
pub(crate) fn default_threads() -> usize {
    #[cfg(target_arch = "wasm32")]
    {
        return 1;
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Ok(value) = std::env::var("OPENEMBER_THREADS")
            && let Ok(parsed) = value.trim().parse::<usize>()
            && parsed >= 1
        {
            return parsed.min(64);
        }
        std::thread::available_parallelism()
            .map_or(1, |value| value.get())
            .clamp(1, 64)
    }
}
