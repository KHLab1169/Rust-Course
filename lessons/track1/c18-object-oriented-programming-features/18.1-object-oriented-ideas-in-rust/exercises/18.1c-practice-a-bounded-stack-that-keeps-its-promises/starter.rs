pub struct BoundedStack {
    items: Vec<i32>,
    capacity: usize,
    total: i64,
}

impl BoundedStack {
    pub fn new(capacity: usize) -> Self {
        todo!()
    }

    pub fn push(&mut self, value: i32) -> Result<(), i32> {
        todo!()
    }

    pub fn pop(&mut self) -> Option<i32> {
        todo!()
    }

    pub fn peek(&self) -> Option<&i32> {
        todo!()
    }

    pub fn len(&self) -> usize {
        todo!()
    }

    pub fn is_empty(&self) -> bool {
        todo!()
    }

    pub fn average(&self) -> Option<f64> {
        todo!()
    }
}
