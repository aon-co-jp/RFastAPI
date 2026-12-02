//! Per-call memory accounting for the RMojo bridge (`limits.mem_mb`).
//! RMojo has no memory cap of its own, so the server counts the bytes allocated by the worker thread
//! (a counting global allocator with thread-local counters) and compares the call's peak with the cap
//! AFTER the call returns. The check is therefore not pre-emptive: a call that allocates a lot very
//! quickly is still bounded only by `limits.steps` / `limits.ms` and RMojo's own `MemoryError` guards.
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

thread_local! {
    static LIVE: Cell<i64> = const { Cell::new(0) };
    static PEAK: Cell<i64> = const { Cell::new(0) };
}

pub struct CountingAlloc;

#[inline]
fn add(n: i64) {
    let _ = LIVE.try_with(|l| {
        let v = l.get() + n;
        l.set(v);
        let _ = PEAK.try_with(|p| if v > p.get() { p.set(v) });
    });
}

unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let p = System.alloc(l);
        if !p.is_null() { add(l.size() as i64) }
        p
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        let p = System.alloc_zeroed(l);
        if !p.is_null() { add(l.size() as i64) }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        System.dealloc(p, l);
        add(-(l.size() as i64));
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, new: usize) -> *mut u8 {
        let q = System.realloc(p, l, new);
        if !q.is_null() { add(new as i64 - l.size() as i64) }
        q
    }
}

/// Start measuring on this thread: returns a baseline token.
pub fn begin() -> i64 {
    let live = LIVE.with(|l| l.get());
    PEAK.with(|p| p.set(live));
    live
}

/// Peak bytes allocated above the baseline since `begin`.
pub fn peak_since(base: i64) -> u64 {
    (PEAK.with(|p| p.get()) - base).max(0) as u64
}
