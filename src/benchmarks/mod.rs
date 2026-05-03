pub mod single_core;
pub mod multi_core;
pub mod memory;

#[derive(Clone)]
pub struct BenchResult {
    pub name: String,
    pub ops_per_sec: f64,
}
