use std::hint::black_box;
use std::time::Instant;

use gray_code_rust::generate_gray_code;

fn main() {
    let n: usize = 16;
    let repetitions = 100;

    println!("Gray Code Benchmark");
    println!("Number of bits: {n}");
    println!("Repetitions: {repetitions}");

    // Warm-up run.
    let result = generate_gray_code(n);
    assert_eq!(result.len(), 65_536);

    let start = Instant::now();

    for _ in 0..repetitions {
        let result = generate_gray_code(black_box(n));
        black_box(result);
    }

    let elapsed = start.elapsed();
    let average = elapsed / repetitions as u32;

    println!("\nBenchmark results:");
    println!("Total time: {elapsed:?}");
    println!("Average time: {average:?}");

    println!("\nPerformance interpretation:");
    println!("Algorithm: Binary-to-Gray Code conversion");
    println!("Time complexity: O(2^n * n)");
    println!("Space complexity: O(2^n * n)");
    println!("Each of the 2^n Gray codes contains n bits.");
}