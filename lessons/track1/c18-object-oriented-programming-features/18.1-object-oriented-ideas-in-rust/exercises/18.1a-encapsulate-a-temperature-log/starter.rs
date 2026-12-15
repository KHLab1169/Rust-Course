#[derive(Default)]
pub struct TempLog {
    readings: Vec<f64>,
    min: Option<f64>,
    max: Option<f64>,
}

impl TempLog {
    pub fn new() -> Self {
        todo!()
    }
    pub fn add(&mut self, t: f64) {
        todo!()
    }
    pub fn min(&self) -> Option<f64> {
        todo!()
    }
    pub fn max(&self) -> Option<f64> {
        todo!()
    }
    pub fn len(&self) -> usize {
        todo!()
    }
    pub fn is_empty(&self) -> bool {
        todo!()
    }
}

fn main() {
    let mut log = TempLog::new();
    for t in [21.0, -4.5, 30.2] { log.add(t); }
    println!("{} readings, min {:?}, max {:?}", log.len(), log.min(), log.max());
}
