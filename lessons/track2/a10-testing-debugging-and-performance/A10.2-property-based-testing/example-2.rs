use proptest::prelude::*;
use proptest::test_runner::{Config, RngAlgorithm, TestError, TestRng, TestRunner};

fn buggy_average(xs: &[u32]) -> u32 {
    if xs.is_empty() { return 0; }
    let sum = xs.iter().fold(0u32, |a, &x| a.wrapping_add(x));   // overflow wraps, as in release builds
    sum / xs.len() as u32
}

fn main() {
    let config = Config { failure_persistence: None, ..Config::default() };
    let mut runner = TestRunner::new_with_rng(config, TestRng::deterministic_rng(RngAlgorithm::ChaCha));
    let strategy = prop::collection::vec(any::<u32>(), 0..10);
    let result = runner.run(&strategy, |xs| {
        let avg = buggy_average(&xs);
        if let (Some(lo), Some(hi)) = (xs.iter().min(), xs.iter().max()) {
            prop_assert!(*lo <= avg && avg <= *hi, "average {} outside [{}, {}]", avg, lo, hi);
        }
        Ok(())
    });
    match result {
        Err(TestError::Fail(reason, minimal)) => {
            println!("property failed: {}", reason.message().split(" at ").next().unwrap());
            println!("minimal input after shrinking: {} values, sum overflows u32: {}", minimal.len(), minimal.iter().map(|&x| x as u64).sum::<u64>() > u32::MAX as u64);
        }
        other => println!("{other:?}"),
    }
}