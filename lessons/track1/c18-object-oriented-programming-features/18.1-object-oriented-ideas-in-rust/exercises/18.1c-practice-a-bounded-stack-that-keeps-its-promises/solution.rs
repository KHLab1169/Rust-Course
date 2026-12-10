pub struct BoundedStack {
    items: Vec<i32>,
    capacity: usize,
    total: i64,
}

impl BoundedStack {
    pub fn new(capacity: usize) -> Self {
        BoundedStack { items: Vec::with_capacity(capacity), capacity, total: 0 }
    }

    pub fn push(&mut self, value: i32) -> Result<(), i32> {
        if self.items.len() == self.capacity {
            return Err(value);
        }
        self.items.push(value);
        self.total += i64::from(value);
        Ok(())
    }

    pub fn pop(&mut self) -> Option<i32> {
        let v = self.items.pop()?;
        self.total -= i64::from(v);
        Some(v)
    }

    pub fn peek(&self) -> Option<&i32> {
        self.items.last()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn average(&self) -> Option<f64> {
        if self.items.is_empty() {
            return None;
        }
        Some(self.total as f64 / self.items.len() as f64)
    }
}