// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

struct TrackingAllocator;

thread_local! {
    static ALLOC_DEPTH: Cell<usize> = const { Cell::new(0) };
    static ALLOC_VIOLATIONS: Cell<usize> = const { Cell::new(0) };
    static DEALLOC_VIOLATIONS: Cell<usize> = const { Cell::new(0) };
}

pub struct AllocGuard;

impl AllocGuard {
    pub fn new() -> Self {
        // Warm up thread-local storage access to avoid potential allocation during first lazy init.
        let _ = ALLOC_DEPTH.with(|d| d.get());
        let _ = ALLOC_VIOLATIONS.with(|v| v.get());
        let _ = DEALLOC_VIOLATIONS.with(|v| v.get());
        ALLOC_DEPTH.with(|d| {
            let prev = d.get();
            if prev == 0 {
                ALLOC_VIOLATIONS.with(|v| v.set(0));
                DEALLOC_VIOLATIONS.with(|v| v.set(0));
            }
            d.set(prev + 1);
        });
        Self
    }
}

impl Default for AllocGuard {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for AllocGuard {
    fn drop(&mut self) {
        let remaining = ALLOC_DEPTH.with(|d| {
            let next = d.get().saturating_sub(1);
            d.set(next);
            next
        });
        if remaining == 0 {
            let allocs = ALLOC_VIOLATIONS.with(|v| v.replace(0));
            let deallocs = DEALLOC_VIOLATIONS.with(|v| v.replace(0));
            if (allocs > 0 || deallocs > 0) && !std::thread::panicking() {
                panic!(
                    "Real-time safety violation inside zero-allocation block: {} allocation(s), {} deallocation(s)!",
                    allocs, deallocs
                );
            }
        }
    }
}

unsafe impl GlobalAlloc for TrackingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if ALLOC_DEPTH.with(|d| d.get() > 0) {
            ALLOC_VIOLATIONS.with(|v| v.set(v.get().saturating_add(1)));
        }
        System.alloc(layout)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        if ALLOC_DEPTH.with(|d| d.get() > 0) {
            DEALLOC_VIOLATIONS.with(|v| v.set(v.get().saturating_add(1)));
        }
        System.dealloc(ptr, layout)
    }
}

#[global_allocator]
static ALLOCATOR: TrackingAllocator = TrackingAllocator;
