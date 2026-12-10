struct Stopwatch {
    laps: Vec<u32>,
}

impl Stopwatch {
    fn new() -> Self {
        Stopwatch { laps: Vec::new() }
    }

    fn lap(&mut self, ms: u32) {
        self.laps = vec![ms];
    }

    fn total(&self) -> u32 {
        let mut sum = 0;
        for ms in &self.laps {
            sum += ms;
        }
        sum
    }

    fn fastest(&self) -> u32 {
        if self.laps.is_empty() {
            return 0;
        }
        let mut best = self.laps[0];
        for &ms in &self.laps {
            if ms < best {
                best = ms;
            }
        }
        best
    }

    fn laps(&self) -> usize {
        self.laps.len()
    }
}
