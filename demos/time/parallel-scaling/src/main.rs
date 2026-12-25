//! Measures the same two jobs with 1, 2, 4 and 8 threads.

use rayon::prelude::*;
use std::hint::black_box;
use std::time::Instant;

const RUNS: usize = 15;

/// How long a number takes to reach 1, in the Collatz game. Pure arithmetic.
fn steps(mut n: u64) -> u64 {
    let mut count = 0;
    while n != 1 {
        n = if n.is_multiple_of(2) {
            n / 2
        } else {
            3 * n + 1
        };
        count += 1;
    }
    count
}

fn arithmetic() -> u64 {
    (1..1_500_000u64).into_par_iter().map(steps).max().unwrap()
}

/// Adds a list that does not fit in the processor: here memory is the limit.
fn memory(list: &[u64]) -> u64 {
    list.par_iter()
        .fold(|| 0, |a, b| a ^ b)
        .reduce(|| 0, |a, b| a ^ b)
}

fn measure(name: &str, threads: usize, job: impl Fn() -> u64 + Sync) {
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()
        .unwrap();
    let mut times: Vec<f64> = (0..RUNS)
        .map(|_| {
            let start = Instant::now();
            pool.install(|| black_box(job()));
            start.elapsed().as_secs_f64() * 1000.0
        })
        .collect();
    times.sort_by(f64::total_cmp);
    println!(
        "{name} {threads} {:.2} {:.2} {:.2}",
        times[RUNS / 2],
        times[0],
        times[RUNS - 1]
    );
}

fn main() {
    let list: Vec<u64> = (0..64_000_000).collect();
    for threads in [1, 2, 4, 8] {
        measure("arithmetic", threads, arithmetic);
        measure("memory", threads, || memory(&list));
    }
}
