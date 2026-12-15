pub struct State {
    pub player: (f32, f32),
    pub items: Vec<(f32, f32)>,
    pub score: u32,
}

pub fn update(state: &mut State, dir: (f32, f32), dt: f32) {
    state.player.0 += dir.0 * 150.0 * dt;
    state.player.1 += dir.1 * 150.0 * dt;
    let (px, py) = state.player;
    let before = state.items.len();
    state.items.retain(|&(x, y)| (x - px).powi(2) + (y - py).powi(2) >= 20.0 * 20.0);
    state.score += (before - state.items.len()) as u32;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collecting_at_exactly_the_radius_counts() {
        let mut s = State { player: (0.0, 0.0), items: vec![(20.0, 0.0), (50.0, 0.0)], score: 0 };
        update(&mut s, (0.0, 0.0), 0.016);
        assert_eq!(s.score, 1);
        assert_eq!(s.items, vec![(50.0, 0.0)]);
    }
}
