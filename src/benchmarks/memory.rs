use std::time::Duration;
use std::hint::black_box;

use crate::utils::benchmark;
use super::BenchResult;

pub fn run() -> BenchResult {
    let size = 100 * 1024 * 1024;
    let mut data = vec![1u8; size];

    benchmark("Memory", Duration::from_secs(2), 5, || {
        let mut ops = 0;

        for i in (0..data.len()).step_by(64) {
            data[i] = black_box(data[i].wrapping_add(1));
            ops += 1;
        }

        ops
    })
}
