pub const INFINITY: f64 = f64::INFINITY;
pub const PI: f64 = std::f64::consts::PI;

pub fn degrees_to_radians(degrees: f64) -> f64 {
    degrees * PI / 180.0
}

#[derive(Clone, Copy, Debug)]
pub struct Random {
    state: u64,
}

impl Random {
    pub const fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    pub fn double(&mut self) -> f64 {
        const SCALE: f64 = 1.0 / ((1u64 << 53) as f64);

        (self.next_u64() >> 11) as f64 * SCALE
    }

    pub fn range_double(&mut self, min: f64, max: f64) -> f64 {
        min + (max - min) * self.double()
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
}

impl Default for Random {
    fn default() -> Self {
        Self::new(0x9E37_79B9_7F4A_7C15)
    }
}
