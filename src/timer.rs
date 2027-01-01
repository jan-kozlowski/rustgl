use std::time::Instant;

pub struct Timer {
    last: Instant,
}

impl Default for Timer {
    fn default() -> Self {
        Self {
            last: Instant::now(),
        }
    }
}

impl Timer {
    pub fn init() -> Self {
        Self::default()
    }

    pub fn tic(&mut self) {
        self.last = Instant::now();
    }

    pub fn toc(&self) -> f64 {
        self.last.elapsed().as_secs_f64()
    }

    pub fn toc_tic(&mut self) -> f64 {
        let now = Instant::now();
        let elapsed = now.duration_since(self.last).as_secs_f64();
        self.last = now;
        elapsed
    }
}
