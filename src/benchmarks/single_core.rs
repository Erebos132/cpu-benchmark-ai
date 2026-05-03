use std::time::Duration;
use std::hint::black_box;

use crate::utils::benchmark;
use super::BenchResult;

pub fn run() -> BenchResult {
    benchmark("Single Core", Duration::from_secs(2), 5, || {
        let mut x = 0u64;

        for i in 0..10_000 {
            x = black_box(x.wrapping_add(i));
        }

        10_000
    })
}
