#[derive(Default)]
pub struct World {
    pub positions: Vec<Option<(f32, f32)>>,
    pub velocities: Vec<Option<(f32, f32)>>,
    pub healths: Vec<Option<i32>>,
    pub next_id: usize,
}

impl World {
    pub fn spawn(&mut self) -> usize {
        todo!()
    }

    pub fn movement_system(&mut self, dt: f32) {
        todo!()
    }

    pub fn damage_system(&mut self, amount: i32) -> Vec<usize> {
        todo!()
    }
}
