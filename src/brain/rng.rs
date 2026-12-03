
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self { Self(seed | 1) }
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13; x ^= x >> 7; x ^= x << 17;
        self.0 = x; x
    }

    pub fn f32(&mut self) -> f32 { (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32 }
    pub fn chance(&mut self, p: f32) -> bool { self.f32() < p }

    pub fn weighted(&mut self, weights: &[f32]) -> usize {
        let total: f32 = weights.iter().sum();
        if total <= 0.0 { return 0; }
        let mut r = self.f32() * total;
        for (i, w) in weights.iter().enumerate() {
            if r < *w { return i; }
            r -= w;
        }
        weights.len() - 1
    }
}
