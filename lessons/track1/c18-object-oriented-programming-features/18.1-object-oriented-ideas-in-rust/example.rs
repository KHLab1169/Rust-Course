pub struct AveragedCollection {
    list: Vec<i32>,     // private: callers cannot desync the average
    average: f64,
}

impl AveragedCollection {
    pub fn new() -> Self { AveragedCollection { list: vec![], average: 0.0 } }
    pub fn add(&mut self, value: i32) {
        self.list.push(value);
        self.update_average();
    }
    pub fn remove(&mut self) -> Option<i32> {
        let result = self.list.pop();
        if result.is_some() { self.update_average(); }
        result
    }
    pub fn average(&self) -> f64 { self.average }
    fn update_average(&mut self) {
        let total: i32 = self.list.iter().sum();
        self.average = if self.list.is_empty() { 0.0 } else { total as f64 / self.list.len() as f64 };
    }
}

fn main() {
    let mut c = AveragedCollection::new();
    for v in [3, 5, 10] { c.add(v); }
    c.remove();
    println!("average = {}", c.average());
}