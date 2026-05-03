use std::time::{Duration, Instant};

pub fn run_for_duration<F>(duration: Duration, mut f: F) -> u64
where
    F: FnMut() -> u64,
{
    let start = Instant::now();
    let mut total_ops = 0;

    while start.elapsed() < duration {
        total_ops += f();
    }

    total_ops
}

pub fn benchmark<F>(name: &str, duration: Duration, runs: usize, mut f: F) -> super::benchmarks::BenchResult
where
    F: FnMut() -> u64,
{
    // Warm-up
    let _ = run_for_duration(Duration::from_millis(500), &mut f);

    let mut results = Vec::new();

    for _ in 0..runs {
        let ops = run_for_duration(duration, &mut f);
        let ops_per_sec = ops as f64 / duration.as_secs_f64();
        results.push(ops_per_sec);
    }

    // Average
    let avg = results.iter().sum::<f64>() / results.len() as f64;

    super::benchmarks::BenchResult {
        name: name.to_string(),
        ops_per_sec: avg,
    }
}
