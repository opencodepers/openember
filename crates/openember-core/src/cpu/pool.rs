//! A small persistent worker pool for the CPU solver.
//!
//! Passes split the grid into z slabs and hand one slab index to this pool.
//! Workers stay alive for the life of the solver, so a sweep does not pay a
//! thread spawn on every call. The pool holds one borrowed task per dispatch;
//! it boxes no job and allocates nothing, so a steady-state solver frame makes
//! no heap transfers at all. Every slab finishes before a dispatch returns.
//!
//! The pool only runs slabs and waits for them. It does no reduction, so the
//! float result of a pass is the same for any worker count.

use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;

/// A borrowed task pointer and the instantiation that calls its concrete
/// closure type. The pointer's lifetime is erased only inside `run_slabs`,
/// which joins every worker before returning.
#[derive(Clone, Copy)]
struct TaskPtr {
    data: *const (),
    call: unsafe fn(*const (), usize),
}

// SAFETY: the pointer is only set while `run_slabs` holds the dispatch lock,
// and cleared only after every worker has finished the task, so the referent
// outlives every use and the shared state lock orders all access.
#[allow(unsafe_code)]
unsafe impl Send for TaskPtr {}

#[allow(unsafe_code)]
unsafe fn call_task<F: Fn(usize) + Sync>(data: *const (), index: usize) {
    // SAFETY: `data` points at the `F` borrowed by `run_slabs` for the whole
    // dispatch; the worker calls it before decrementing `remaining`.
    let task = unsafe { &*(data as *const F) };
    task(index);
}

struct State {
    task: Option<TaskPtr>,
    next: usize,
    total: usize,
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

#[allow(unsafe_code)]
impl Pool {
    /// Builds a pool with `threads` workers. One means the caller runs inline.
    pub(crate) fn new(threads: usize) -> Self {
        #[cfg(target_arch = "wasm32")]
        let threads = {
            let _ = threads;
            1
        };
        let threads = threads.clamp(1, 64);
        let inner = Arc::new(Inner {
            state: Mutex::new(State {
                task: None,
                next: 0,
                total: 0,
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

    /// Runs `task(0..count)` and waits for every slab to finish.
    ///
    /// The task reference is erased to a raw pointer only while dispatching.
    /// All workers are joined by the wait loop before this function returns,
    /// so no worker can still hold the borrow when the caller drops `task`.
    fn run_slabs<F: Fn(usize) + Sync>(&self, count: usize, task: &F) {
        if count == 0 {
            return;
        }
        if self.threads <= 1 || count == 1 {
            for index in 0..count {
                task(index);
            }
            return;
        }
        let _dispatch = self.dispatch.lock().expect("solver pool dispatch lock");
        let task = TaskPtr {
            data: task as *const F as *const (),
            call: call_task::<F>,
        };
        {
            let mut state = self.inner.state.lock().expect("solver pool state lock");
            state.task = Some(task);
            state.next = 0;
            state.total = count;
            state.remaining = count;
            self.inner.ready.notify_all();
        }
        let mut state = self.inner.state.lock().expect("solver pool state lock");
        while state.remaining > 0 {
            state = self.inner.done.wait(state).expect("solver pool wait");
        }
        state.task = None;
    }

    /// Runs `body` over disjoint chunks of `out`, one chunk per z slab.
    ///
    /// `stride` is the number of elements in one full slab. The last slab may
    /// be shorter when `out.len()` is not a multiple of `stride`.
    pub(crate) fn for_each_chunk<T: Send>(
        &self,
        out: &mut [T],
        stride: usize,
        body: impl Fn(usize, &mut [T]) + Sync,
    ) {
        if out.is_empty() || stride == 0 {
            return;
        }
        let total = out.len();
        let slabs = total.div_ceil(stride);
        let ptr = out.as_mut_ptr() as usize;
        self.run_slabs(slabs, &|index| {
            let start = index * stride;
            let end = (start + stride).min(total);
            // SAFETY: every index owns a disjoint range of `out`, `T: Send`,
            // and run_slabs joins every slab before this borrow ends.
            let chunk =
                unsafe { std::slice::from_raw_parts_mut((ptr as *mut T).add(start), end - start) };
            body(index, chunk);
        });
    }

    /// The same split for two outputs that share one z-slab range.
    pub(crate) fn for_each_chunk2<A: Send, B: Send>(
        &self,
        first: &mut [A],
        second: &mut [B],
        stride: usize,
        body: impl Fn(usize, &mut [A], &mut [B]) + Sync,
    ) {
        if first.is_empty() || second.is_empty() || stride == 0 {
            return;
        }
        let first_len = first.len();
        let second_len = second.len();
        let slabs = first_len.div_ceil(stride).min(second_len.div_ceil(stride));
        let first_ptr = first.as_mut_ptr() as usize;
        let second_ptr = second.as_mut_ptr() as usize;
        self.run_slabs(slabs, &|index| {
            let start = index * stride;
            let first_end = (start + stride).min(first_len);
            let second_end = (start + stride).min(second_len);
            // SAFETY: each slab owns disjoint ranges of both outputs.
            let a = unsafe {
                std::slice::from_raw_parts_mut((first_ptr as *mut A).add(start), first_end - start)
            };
            let b = unsafe {
                std::slice::from_raw_parts_mut(
                    (second_ptr as *mut B).add(start),
                    second_end - start,
                )
            };
            body(index, a, b);
        });
    }

    /// The same split for four outputs that share one z-slab range.
    pub(crate) fn for_each_chunk4<A: Send, B: Send, C: Send, D: Send>(
        &self,
        first: &mut [A],
        second: &mut [B],
        third: &mut [C],
        fourth: &mut [D],
        stride: usize,
        body: impl Fn(usize, &mut [A], &mut [B], &mut [C], &mut [D]) + Sync,
    ) {
        if first.is_empty()
            || second.is_empty()
            || third.is_empty()
            || fourth.is_empty()
            || stride == 0
        {
            return;
        }
        let lengths = [first.len(), second.len(), third.len(), fourth.len()];
        let slabs = lengths
            .iter()
            .map(|len| len.div_ceil(stride))
            .min()
            .unwrap_or(0);
        let ptrs = [
            first.as_mut_ptr() as usize,
            second.as_mut_ptr() as usize,
            third.as_mut_ptr() as usize,
            fourth.as_mut_ptr() as usize,
        ];
        self.run_slabs(slabs, &|index| {
            let start = index * stride;
            // SAFETY: each slab owns disjoint ranges of all four outputs.
            let a = unsafe {
                std::slice::from_raw_parts_mut(
                    (ptrs[0] as *mut A).add(start),
                    (start + stride).min(lengths[0]) - start,
                )
            };
            let b = unsafe {
                std::slice::from_raw_parts_mut(
                    (ptrs[1] as *mut B).add(start),
                    (start + stride).min(lengths[1]) - start,
                )
            };
            let c = unsafe {
                std::slice::from_raw_parts_mut(
                    (ptrs[2] as *mut C).add(start),
                    (start + stride).min(lengths[2]) - start,
                )
            };
            let d = unsafe {
                std::slice::from_raw_parts_mut(
                    (ptrs[3] as *mut D).add(start),
                    (start + stride).min(lengths[3]) - start,
                )
            };
            body(index, a, b, c, d);
        });
    }
}

impl Drop for Pool {
    fn drop(&mut self) {
        {
            let mut state = self.inner.state.lock().expect("solver pool state lock");
            state.shutdown = true;
            state.task = None;
        }
        self.inner.ready.notify_all();
        for worker in self.workers.drain(..) {
            let _ = worker.join();
        }
    }
}

fn worker(shared: Arc<Inner>) {
    loop {
        let (task, index) = {
            let mut state = shared.state.lock().expect("solver pool state lock");
            loop {
                if state.shutdown {
                    return;
                }
                if let Some(task) = state.task
                    && state.next < state.total
                {
                    let index = state.next;
                    state.next += 1;
                    break (task, index);
                }
                state = shared.ready.wait(state).expect("solver pool wait");
            }
        };
        // SAFETY: run_slabs keeps the task alive and keeps the dispatch lock
        // until the remaining counter reaches zero.
        #[allow(unsafe_code)]
        unsafe {
            (task.call)(task.data, index);
        }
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
