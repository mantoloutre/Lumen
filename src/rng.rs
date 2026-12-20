//! I used the xorshift64 from George Marsaglia

pub(crate) struct Rng(u64);

impl Rng {
    /// create a new random number
    pub(crate) fn new(seed: u64) -> Self {
        Rng(seed.max(1)) // never 0 ( modulo 0 panics )
    }
    /// get the next number
    fn next_number(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    /// get number within range
    pub(crate) fn range(&mut self, n: usize) -> usize {
        (self.next_number() % n as u64) as usize
    }
}
