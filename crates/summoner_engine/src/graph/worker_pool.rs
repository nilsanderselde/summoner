// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

//! Lock-free, zero-allocation real-time worker pool and disjoint slice primitives
//! for parallel topological stage execution in [`super::GraphRunner`].

use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use summoner_core::allocator::AllocGuard;

/// Disjoint per-index mutable view over a backing slice for lock-free worker stages.
///
/// # Safety
/// Every index passed to [`Self::get_mut_disjoint`] during an active parallel stage
/// must be claimed exclusively by at most one thread (enforced via
/// [`super::WorkStealingGraphScheduler::claim_next`]).
pub(super) struct SyncSliceMut<T> {
    ptr: *mut T,
    len: usize,
}

unsafe impl<T: Send> Send for SyncSliceMut<T> {}
unsafe impl<T: Send> Sync for SyncSliceMut<T> {}

impl<T> SyncSliceMut<T> {
    #[inline]
    pub(super) fn new(slice: &mut [T]) -> Self {
        Self {
            ptr: slice.as_mut_ptr(),
            len: slice.len(),
        }
    }

    /// Obtain a mutable reference to `idx`.
    ///
    /// # Safety
    /// Callers must guarantee `idx` is not simultaneously accessed by any other thread.
    #[inline]
    #[allow(clippy::mut_from_ref)]
    pub(super) unsafe fn get_mut_disjoint(&self, idx: usize) -> &mut T {
        debug_assert!(idx < self.len);
        &mut *self.ptr.add(idx)
    }
}

struct WorkerPoolState {
    generation: AtomicUsize,
    completed_workers: AtomicUsize,
    shutdown: AtomicBool,
    task_fn: AtomicPtr<()>,
    task_ctx: AtomicPtr<()>,
    worker_batches_executed: AtomicU64,
    panicked_batches: AtomicU64,
}

struct StageJoinGuard<'a> {
    state: &'a WorkerPoolState,
    num_workers: usize,
}

impl Drop for StageJoinGuard<'_> {
    fn drop(&mut self) {
        while self.state.completed_workers.load(Ordering::Acquire) < self.num_workers {
            std::hint::spin_loop();
        }
        self.state
            .task_fn
            .store(std::ptr::null_mut(), Ordering::Release);
        self.state
            .task_ctx
            .store(std::ptr::null_mut(), Ordering::Release);
    }
}

fn trampoline<F: Fn() + Sync>(ctx: *const ()) {
    // Safety: `ctx` points to the caller's `&F` alive until `StageJoinGuard` finishes waiting.
    let work = unsafe { &*(ctx as *const F) };
    work();
}

/// Pre-spawned, lock-free OS worker thread pool for parallel audio stage execution.
///
/// Allocates worker threads once at construction (`GraphRunner::new`) and synchronizes
/// each graph stage using pure atomics and thread park/unpark with zero heap allocations
/// or mutex locks on real-time threads.
pub struct RtWorkerPool {
    state: Arc<WorkerPoolState>,
    handles: Vec<JoinHandle<()>>,
}

impl RtWorkerPool {
    /// Pre-spawn `background_workers` OS worker threads ready for zero-alloc work stealing.
    pub fn new(background_workers: usize) -> Self {
        let state = Arc::new(WorkerPoolState {
            generation: AtomicUsize::new(0),
            completed_workers: AtomicUsize::new(0),
            shutdown: AtomicBool::new(false),
            task_fn: AtomicPtr::new(std::ptr::null_mut()),
            task_ctx: AtomicPtr::new(std::ptr::null_mut()),
            worker_batches_executed: AtomicU64::new(0),
            panicked_batches: AtomicU64::new(0),
        });

        let mut handles = Vec::with_capacity(background_workers);
        for worker_idx in 0..background_workers {
            let st = Arc::clone(&state);
            let builder = thread::Builder::new().name(format!("summoner-rt-worker-{}", worker_idx));
            if let Ok(handle) = builder.spawn(move || {
                // Pre-warm per-thread ArcSwap TLS before entering AllocGuard blocks.
                summoner_core::graph::warmup_thread_local();
                struct WorkerDoneGuard<'a>(&'a AtomicUsize);
                impl Drop for WorkerDoneGuard<'_> {
                    fn drop(&mut self) {
                        self.0.fetch_add(1, Ordering::Release);
                    }
                }
                let mut seen_gen = 0usize;
                loop {
                    let mut gen = st.generation.load(Ordering::Acquire);
                    if gen == seen_gen {
                        for _ in 0..64 {
                            std::hint::spin_loop();
                            gen = st.generation.load(Ordering::Acquire);
                            if gen != seen_gen {
                                break;
                            }
                        }
                        while gen == seen_gen {
                            thread::park();
                            gen = st.generation.load(Ordering::Acquire);
                        }
                    }
                    seen_gen = gen;
                    if st.shutdown.load(Ordering::Acquire) {
                        break;
                    }

                    let _done_guard = WorkerDoneGuard(&st.completed_workers);
                    let fn_ptr = st.task_fn.load(Ordering::Acquire);
                    let ctx_ptr = st.task_ctx.load(Ordering::Acquire);
                    if !fn_ptr.is_null() && !ctx_ptr.is_null() {
                        // Safety: `fn_ptr` was stored from `trampoline::<F> as *mut ()` and
                        // `ctx_ptr` remains valid until `completed_workers` reaches `num_workers`.
                        let func: fn(*const ()) = unsafe { std::mem::transmute(fn_ptr) };
                        // Catch worker panics so the thread stays alive rather than leaving
                        // `StageJoinGuard` spinning forever on future stages.
                        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            let _guard = AllocGuard::new();
                            func(ctx_ptr);
                        }));
                        if res.is_err() {
                            st.panicked_batches.fetch_add(1, Ordering::Relaxed);
                        } else {
                            st.worker_batches_executed.fetch_add(1, Ordering::Relaxed);
                        }
                    }
                }
            }) {
                handles.push(handle);
            }
        }

        Self { state, handles }
    }

    /// Number of background OS worker threads (excluding the caller RT thread).
    #[inline]
    pub fn worker_count(&self) -> usize {
        self.handles.len()
    }

    /// Total number of stage batches executed by background worker threads.
    #[inline]
    pub fn worker_batches_executed(&self) -> u64 {
        self.state.worker_batches_executed.load(Ordering::Relaxed)
    }

    /// Total number of stage batches where a background worker panicked and was recovered.
    #[inline]
    pub fn panicked_batches(&self) -> u64 {
        self.state.panicked_batches.load(Ordering::Relaxed)
    }

    /// Dispatch a topological stage synchronously across caller + pre-spawned RT workers.
    ///
    /// Performs zero heap allocations and takes zero locks.
    pub fn execute_stage<F>(&self, work: &F)
    where
        F: Fn() + Sync,
    {
        let num_workers = self.handles.len();
        if num_workers == 0 {
            work();
            return;
        }

        self.state.completed_workers.store(0, Ordering::Release);
        self.state
            .task_fn
            .store(trampoline::<F> as *mut (), Ordering::Release);
        self.state
            .task_ctx
            .store((work as *const F).cast_mut().cast(), Ordering::Release);

        let _join_guard = StageJoinGuard {
            state: &self.state,
            num_workers,
        };

        self.state.generation.fetch_add(1, Ordering::AcqRel);
        for h in &self.handles {
            h.thread().unpark();
        }

        work();
    }
}

impl Drop for RtWorkerPool {
    fn drop(&mut self) {
        self.state.shutdown.store(true, Ordering::Release);
        self.state.generation.fetch_add(1, Ordering::AcqRel);
        for h in &self.handles {
            h.thread().unpark();
        }
        for handle in self.handles.drain(..) {
            let _ = handle.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    #[test]
    fn test_rt_worker_pool_zero_alloc_and_atomic_work_stealing() {
        let pool = RtWorkerPool::new(3);
        assert_eq!(pool.worker_count(), 3);

        const NUM_ITEMS: usize = 128;
        let mut results = [0usize; NUM_ITEMS];
        let results_view = SyncSliceMut::new(&mut results);
        let cursor = AtomicUsize::new(0);

        {
            let _guard = AllocGuard::new();
            for round in 0..8 {
                cursor.store(0, Ordering::Release);
                let work = || {
                    while let Some(idx) = {
                        let i = cursor.fetch_add(1, Ordering::AcqRel);
                        if i < NUM_ITEMS {
                            Some(i)
                        } else {
                            None
                        }
                    } {
                        // Safety: atomic cursor guarantees each `idx` is claimed once per round.
                        unsafe {
                            *results_view.get_mut_disjoint(idx) = idx * 3 + round + 1;
                        }
                    }
                };
                pool.execute_stage(&work);
            }
        }

        for (idx, val) in results.iter().enumerate() {
            assert_eq!(*val, idx * 3 + 7 + 1);
        }
        assert!(pool.worker_batches_executed() > 0);
    }

    #[test]
    fn test_rt_worker_pool_survives_worker_panic_without_deadlock() {
        let pool = RtWorkerPool::new(2);
        let hit = AtomicUsize::new(0);
        let panic_work = || {
            let n = hit.fetch_add(1, Ordering::AcqRel);
            if n == 1 {
                panic!("simulated worker panic");
            }
        };
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            pool.execute_stage(&panic_work);
        }));
        assert_eq!(pool.worker_count(), 2);

        // Subsequent normal stage must complete without deadlocking on a lost worker.
        let ok_hits = AtomicUsize::new(0);
        let ok_work = || {
            ok_hits.fetch_add(1, Ordering::AcqRel);
        };
        pool.execute_stage(&ok_work);
        assert_eq!(ok_hits.load(Ordering::Acquire), 3);
    }
}
