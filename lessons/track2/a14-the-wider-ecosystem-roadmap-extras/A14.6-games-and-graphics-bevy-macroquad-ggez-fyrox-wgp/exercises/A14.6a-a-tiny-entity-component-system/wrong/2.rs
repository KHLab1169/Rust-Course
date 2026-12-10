#[derive(Default)]
pub struct World {
    pub positions: Vec<Option<(f32, f32)>>,
    pub velocities: Vec<Option<(f32, f32)>>,
    pub healths: Vec<Option<i32>>,
    pub next_id: usize,
}

impl World {
    pub fn spawn(&mut self) -> usize {
        let id = self.next_id;
        self.next_id += 1;
        self.positions.push(None);
        self.velocities.push(None);
        self.healths.push(None);
        id
    }

    pub fn movement_system(&mut self, dt: f32) {
        for (pos, vel) in self.positions.iter_mut().zip(&self.velocities) {
            if let (Some((x, y)), Some((vx, vy))) = (pos.as_mut(), vel) {
                *x += vx * dt;
                *y += vy * dt;
            }
        }
    }

    pub fn damage_system(&mut self, amount: i32) -> Vec<usize> {
        let mut dead = Vec::new();
        for (id, health) in self.healths.iter_mut().enumerate() {
            if let Some(h) = health {
                *h -= amount;
                if *h < 0 {
                    dead.push(id);
                }
            }
        }
        for &id in &dead {
            self.positions[id] = None;
            self.velocities[id] = None;
            self.healths[id] = None;
        }
        dead
    }
}
