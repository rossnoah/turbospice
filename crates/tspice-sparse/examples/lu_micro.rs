//! Micro-benchmark of the numeric refactorization and solve, the inner loop
//! of every Newton iteration: `cargo run --release -p tspice-sparse --example
//! lu_micro`. Prints the best of 7 rounds, ns per refactor+solve for a small converter-sized
//! system, a MOS ring-sized one and a 2-D RC mesh, and a checksum (which
//! must not change when the kernels are optimized: same arithmetic).

use std::sync::Arc;
use std::time::Instant;

use tspice_sparse::{LuSolver, PatternBuilder};

/// Deterministic pseudo-random numbers (xorshift).
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// A circuit-like matrix: random conductances between node pairs (stamped
/// as 2x2 blocks), a few voltage-source branch rows, every node to ground.
fn circuit(
    n_nodes: usize,
    n_elems: usize,
    n_vsrc: usize,
    seed: u64,
) -> (PatternBuilder, Vec<(usize, f64)>) {
    let n = n_nodes + n_vsrc;
    let mut pb = PatternBuilder::new(n);
    let mut rng = Rng(seed);
    let mut stamps = Vec::new();
    for i in 0..n_nodes {
        stamps.push((pb.entry(i, i), 1e-3));
    }
    for _ in 0..n_elems {
        let a = (rng.next() * n_nodes as f64) as usize;
        let mut b = (rng.next() * n_nodes as f64) as usize;
        if a == b {
            b = (a + 1) % n_nodes;
        }
        let g = 10f64.powf(rng.next() * 6.0 - 3.0);
        stamps.push((pb.entry(a, a), g));
        stamps.push((pb.entry(b, b), g));
        stamps.push((pb.entry(a, b), -g));
        stamps.push((pb.entry(b, a), -g));
    }
    for k in 0..n_vsrc {
        let br = n_nodes + k;
        let a = (rng.next() * n_nodes as f64) as usize;
        stamps.push((pb.entry(a, br), 1.0));
        stamps.push((pb.entry(br, a), 1.0));
    }
    (pb, stamps)
}

fn mesh(side: usize) -> (PatternBuilder, Vec<(usize, f64)>) {
    let n = side * side;
    let mut pb = PatternBuilder::new(n);
    let mut stamps = Vec::new();
    let id = |r: usize, c: usize| r * side + c;
    for r in 0..side {
        for c in 0..side {
            let a = id(r, c);
            stamps.push((pb.entry(a, a), 1e-3));
            for (rr, cc) in [(r + 1, c), (r, c + 1)] {
                if rr < side && cc < side {
                    let b = id(rr, cc);
                    stamps.push((pb.entry(a, a), 1.0));
                    stamps.push((pb.entry(b, b), 1.0));
                    stamps.push((pb.entry(a, b), -1.0));
                    stamps.push((pb.entry(b, a), -1.0));
                }
            }
        }
    }
    (pb, stamps)
}

fn run(name: &str, pb: PatternBuilder, stamps: &[(usize, f64)], reps: usize) {
    let n = pb.dim();
    let pat = Arc::new(pb.build());
    let mut lu = LuSolver::<f64>::new(pat.clone());
    let mut vals = vec![0.0; pat.nnz()];
    for &(h, g) in stamps {
        vals[h] += g;
    }
    lu.factor(&vals).expect("factor");
    let mut b = vec![0.0; n];
    let mut sum = 0.0;
    let mut best = f64::INFINITY;
    for _round in 0..7 {
        sum = 0.0;
        let t = Instant::now();
        for i in 0..reps {
            // perturb the first diagonal entry so every refactorization does work
            let s = 1.0 + 1e-9 * (i % 7) as f64;
            vals[stamps[0].0] = 1e-3 * s;
            lu.refactor(&vals).expect("refactor");
            for (k, x) in b.iter_mut().enumerate() {
                *x = ((k + i) % 5) as f64 - 2.0;
            }
            lu.solve(&mut b);
            sum += b[i % n];
        }
        best = best.min(t.elapsed().as_nanos() as f64 / reps as f64);
    }
    let ns = best;
    println!(
        "{name:<12} n={n:<6} lu_nnz={:<8} {ns:>10.1} ns/iter  checksum {sum:.17e}",
        lu.lu_nnz()
    );
}

fn main() {
    let (pb, st) = circuit(10, 14, 2, 1);
    run("converter", pb, &st, 1_000_000);
    let (pb, st) = circuit(50, 110, 3, 2);
    run("ring", pb, &st, 100_000);
    let (pb, st) = mesh(70);
    run("mesh70", pb, &st, 100);
}
