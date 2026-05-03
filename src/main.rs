mod benchmarks;
mod utils;

use benchmarks::{single_core, multi_core, memory, BenchResult};

fn print_results(results: &[BenchResult]) {
    println!("{:<30} | {:>15} | {:>10}", "Benchmark", "Ops/sec", "Rel");
    println!("{}", "-".repeat(65));

    let baseline = results[0].ops_per_sec;

    for r in results {
        let rel = r.ops_per_sec / baseline;
        println!(
            "{:<30} | {:>15.2} | {:>10.2}x",
            r.name, r.ops_per_sec, rel
        );
    }
}

fn main() {
    println!("Running CPU Benchmarks...\n");

    let mut results = Vec::new();

    // Single core FIRST (baseline)
    let single = single_core::run();
    results.push(single);

    // Multi-core scaling
    results.extend(multi_core::run_all());

    // Memory
    results.push(memory::run());

    print_results(&results);
}
