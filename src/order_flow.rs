// The benchmark sample pool is intended to cover each bucket uniformly so parser
// comparisons are not skewed by the input mix.
pub fn build_benchmark_samples(count: usize) -> Vec<String> {
    let mut rng = DemoRng::new(0x5EED_CAFE);
    let mut samples = Vec::with_capacity(count);

    for _ in 0..count {
        let symbol = SYMBOLS[rng.pick_index(SYMBOLS.len())];
        let side = SIDES[rng.pick_index(SIDES.len())];
        let qty = QTY_BUCKETS[rng.pick_index(QTY_BUCKETS.len())];
        let price = PRICE_BUCKETS[rng.pick_index(PRICE_BUCKETS.len())];

        samples.push(format!("{symbol}|{side}|{qty}|{price}"));
    }

    samples
}

const SYMBOLS: &[&str] = &["IBM", "NVDA", "MSFT", "AAPL", "AMD"];
const SIDES: &[&str] = &["BUY", "SELL"];
const QTY_BUCKETS: &[u32] = &[25, 50, 75, 100, 250, 500];
const PRICE_BUCKETS: &[u64] = &[145250, 188210, 412345, 998765, 1234500];

struct DemoRng {
    state: u32,
}

impl DemoRng {
    fn new(seed: u32) -> Self {
        Self { state: seed }
    }

    fn next_u32(&mut self) -> u32 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.state = x;
        x
    }

    // Benchmark inputs are expected to sample each bucket uniformly so parser
    // comparisons are not biased by the generated mix.
    fn pick_index(&mut self, upper_bound: usize) -> usize {
        self.next_u32() as usize % upper_bound
    }
}

#[cfg(test)]
mod tests {
    use super::build_benchmark_samples;

    #[test]
    fn builds_requested_number_of_samples() {
        let samples = build_benchmark_samples(32);
        assert_eq!(samples.len(), 32);
        assert!(samples.iter().all(|sample| sample.split('|').count() == 4));
    }
}
