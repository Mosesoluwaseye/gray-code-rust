# Gray Code – Rust

## Problem Overview

**CSES Problem:** Gray Code (2205)

The task is to generate all possible binary strings of length `n` in Gray Code order.

The Gray Code sequence has two important properties:
- Every binary string appears exactly once.
- Consecutive strings differ in exactly one bit.

## Algorithm

This solution uses Binary-to-Gray Code conversion.

For each integer `i` from `0` to `2^n - 1`, the Gray Code value is calculated using:

`gray = i ^ (i >> 1)`

Each result is formatted as a binary string of length `n`.

## Complexity Analysis

- **Time Complexity:** O(2^n × n), because all `2^n` values are generated and formatted as strings of length `n`.
- **Space Complexity:** O(2^n × n), because all generated strings are stored in memory.

## Project Structure

```text
gray-code-rust/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── .gitignore
├── src/
│   ├── lib.rs
│   └── main.rs
├── tests/
│   └── gray_code_tests.rs
└── examples/
    └── benchmark.rs
```

## Testing

The project includes 7 automated tests covering:
- Official sample
- One-bit Gray Code
- Three-bit sequence length
- Correct binary string length
- Uniqueness of generated codes
- One-bit difference between consecutive codes
- Maximum constraint of 16 bits

## Benchmark Results

**Benchmark configuration:**
- Number of bits: 16
- Generated codes: 65,536
- Repetitions: 100
- Build mode: Release

| Measurement | Result |
|---|---:|
| Total execution time | 1.88904437 seconds |
| Average execution time | 18.890443 ms |

## How to Run

Run the solution:

```bash
cargo run --release
```

Run automated tests:

```bash
cargo test
```

Run the benchmark:

```bash
cargo run --release --example benchmark
```

## Language

Rust (Edition 2024)
