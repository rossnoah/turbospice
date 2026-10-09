//! Process-wide solver counters, for performance tracking (`bench/perf`).
//!
//! Every analysis adds its engine's totals once, when it finishes (also
//! when it fails), so the counters cost nothing in the solver loops. They
//! are deterministic for a given circuit and build, unlike wall time, which
//! makes them the stable part of a performance regression check. `.step`
//! runs on the rayon pool add into the same counters.

use std::sync::atomic::{AtomicU64, Ordering};

use crate::engine::Engine;

/// Solver work done by the analyses run so far (see [`snapshot`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SolverStats {
    /// Analyses (engines) that finished, including the `.op.raw` OP.
    pub analyses: u64,
    /// Newton iterations (one device load and one linear solve each).
    pub iterations: u64,
    /// Full LU factorizations (with pivot search).
    pub factorizations: u64,
    /// Numeric refactorizations reusing the pivot order.
    pub refactorizations: u64,
    /// Refactorizations that found the matrix unchanged.
    pub refactor_skipped: u64,
    /// Accepted transient time points.
    pub steps_accepted: u64,
    /// Rejected transient steps.
    pub steps_rejected: u64,
}

impl SolverStats {
    /// Counters accumulated between `earlier` and `self`.
    pub fn since(&self, earlier: &SolverStats) -> SolverStats {
        SolverStats {
            analyses: self.analyses - earlier.analyses,
            iterations: self.iterations - earlier.iterations,
            factorizations: self.factorizations - earlier.factorizations,
            refactorizations: self.refactorizations - earlier.refactorizations,
            refactor_skipped: self.refactor_skipped - earlier.refactor_skipped,
            steps_accepted: self.steps_accepted - earlier.steps_accepted,
            steps_rejected: self.steps_rejected - earlier.steps_rejected,
        }
    }
}

static ANALYSES: AtomicU64 = AtomicU64::new(0);
static ITERATIONS: AtomicU64 = AtomicU64::new(0);
static FACTORIZATIONS: AtomicU64 = AtomicU64::new(0);
static REFACTORIZATIONS: AtomicU64 = AtomicU64::new(0);
static REFACTOR_SKIPPED: AtomicU64 = AtomicU64::new(0);
static STEPS_ACCEPTED: AtomicU64 = AtomicU64::new(0);
static STEPS_REJECTED: AtomicU64 = AtomicU64::new(0);

/// The counters now. Take one before and one after a run and use
/// [`SolverStats::since`].
pub fn snapshot() -> SolverStats {
    SolverStats {
        analyses: ANALYSES.load(Ordering::Relaxed),
        iterations: ITERATIONS.load(Ordering::Relaxed),
        factorizations: FACTORIZATIONS.load(Ordering::Relaxed),
        refactorizations: REFACTORIZATIONS.load(Ordering::Relaxed),
        refactor_skipped: REFACTOR_SKIPPED.load(Ordering::Relaxed),
        steps_accepted: STEPS_ACCEPTED.load(Ordering::Relaxed),
        steps_rejected: STEPS_REJECTED.load(Ordering::Relaxed),
    }
}

/// Add a finished engine's totals.
pub(crate) fn record(eng: &Engine) {
    ANALYSES.fetch_add(1, Ordering::Relaxed);
    ITERATIONS.fetch_add(eng.total_iters, Ordering::Relaxed);
    FACTORIZATIONS.fetch_add(eng.lu.n_factor, Ordering::Relaxed);
    REFACTORIZATIONS.fetch_add(eng.lu.n_refactor, Ordering::Relaxed);
    REFACTOR_SKIPPED.fetch_add(eng.lu.n_skipped, Ordering::Relaxed);
    STEPS_ACCEPTED.fetch_add(eng.steps_accepted, Ordering::Relaxed);
    STEPS_REJECTED.fetch_add(eng.steps_rejected, Ordering::Relaxed);
}
