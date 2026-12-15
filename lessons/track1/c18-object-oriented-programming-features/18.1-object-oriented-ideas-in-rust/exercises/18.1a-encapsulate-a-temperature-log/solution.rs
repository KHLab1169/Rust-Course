#[derive(Default)]
pub struct TempLog {
    readings: Vec<f64>,
    min: Option<f64>,
    max: Option<f64>,
}

impl TempLog {
    pub fn new() -> Self {
        TempLog { readings: Vec::new(), min: None, max: None }
    }
    pub fn add(&mut self, t: f64) {
        self.readings.push(t);
        self.min = Some(self.min.map_or(t, |m| m.min(t)));
        self.max = Some(self.max.map_or(t, |m| m.max(t)));
    }
    pub fn min(&self) -> Option<f64> { self.min }
    pub fn max(&self) -> Option<f64> { self.max }
    pub fn len(&self) -> usize { self.readings.len() }
    pub fn is_empty(&self) -> bool { self.readings.is_empty() }
}

fn main() {
    let mut log = TempLog::new();
    for t in [21.0, -4.5, 30.2] { log.add(t); }
    println!("{} readings, min {:?}, max {:?}", log.len(), log.min(), log.max());
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tracks_extremes() {
        let mut l = TempLog::new();
        assert_eq!(l.min(), None);
        l.add(5.0);
        l.add(-1.0);
        assert_eq!((l.min(), l.max()), (Some(-1.0), Some(5.0)));
    }
}
