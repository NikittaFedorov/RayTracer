pub const INFINITY: f64 = f64::INFINITY;
pub const PI: f64 = std::f64::consts::PI;

pub const IMAGE_ASPECT_RATIO: f64 = 16.0 / 9.0;
pub const IMAGE_WIDTH: usize = 1080;
pub const SAMPLES_PER_PIXEL: usize = 500;
pub const MAX_RAY_DEPTH: usize = 50;
pub const MAX_COLOR_VALUE: u16 = 255;

pub const ENABLE_PARALLEL_RENDER: bool = true;

// Set to 0 to use all available hardware threads.
pub const RENDER_THREADS: usize = 0;
pub const RANDOM_SEED: u64 = 0x9E37_79B9_7F4A_7C15;

pub fn degrees_to_radians(degrees: f64) -> f64 {
    degrees * PI / 180.0
}

pub fn render_thread_count() -> usize {
    if RENDER_THREADS != 0 {
        return RENDER_THREADS;
    }

    std::thread::available_parallelism()
        .map(usize::from)
        .unwrap_or(1)
}

#[derive(Clone, Copy, Debug)]
pub struct Random {
    state: u64,
}

impl Random {
    pub const fn new(seed: u64) -> Self {
        let state = if seed == 0 {
            0xA076_1D64_78BD_642F
        } else {
            seed
        };

        Self { state }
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
        Self::new(RANDOM_SEED)
    }
}
