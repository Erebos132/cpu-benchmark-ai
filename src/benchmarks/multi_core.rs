use std::time::Duration;
use std::hint::black_box;

use rayon::prelude::*;
use rayon::ThreadPoolBuilder;
use num_cpus;

use crate::utils::benchmark;
use super::BenchResult;

fn run_with_threads(threads: usize) -> BenchResult {
    let pool = ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()
        .unwrap();

    benchmark(
        &format!("Multi Core ({} threads)", threads),
        Duration::from_secs(2),
        5,
        || {
            pool.install(|| {
                (0..threads)
                    .into_par_iter()
                    .map(|_| {
                        let mut x = 0u64;

                        for i in 0..10_000 {
                            x = black_box(x.wrapping_add(i));
                        }

                        10_000
                    })
                    .sum()
            })
        },
    )
}

pub fn run_all() -> Vec<BenchResult> {
    let total = num_cpus::get();

    let mut results = Vec::new();

    results.push(run_with_threads(1));

    if total > 2 {
        results.push(run_with_threads(total / 2));
    }

    results.push(run_with_threads(total));

    results
}
