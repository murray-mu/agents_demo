use std::hint::black_box;
use std::time::Instant;

use agents_demo::order_flow::build_benchmark_samples;
use agents_demo::parser::parse_message;

fn main() {
    let samples = build_benchmark_samples(1024);

    let iterations = 1_000_000usize;
    let started = Instant::now();
    let mut checksum = 0u64;

    for idx in 0..iterations {
        let sample = &samples[idx % samples.len()];
        let parsed = parse_message(black_box(sample)).expect("sample data must parse");
        checksum = checksum
            .wrapping_add(parsed.price)
            .wrapping_add(u64::from(parsed.qty));
    }

    let elapsed = started.elapsed();
    let nanos_per_op = elapsed.as_nanos() / iterations as u128;

    println!("iterations: {iterations}");
    println!("elapsed: {:?}", elapsed);
    println!("ns/op: {nanos_per_op}");
    println!("checksum: {checksum}");
}
