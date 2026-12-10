// Bevy: data in components, logic in systems that query them.
use bevy::prelude::*;

#[derive(Component)]
struct Velocity(Vec2);

fn movement(time: Res<Time>, mut query: Query<(&mut Transform, &Velocity)>) {
    for (mut transform, velocity) in &mut query {
        transform.translation += velocity.0.extend(0.0) * time.delta_secs();
    }
}

fn main() {
    App::new().add_plugins(DefaultPlugins).add_systems(Update, movement).run();
}

// macroquad: an immediate-mode loop, closer to a classic game loop.
//
// #[macroquad::main("Bounce")]
// async fn main() {
//     let mut x = 0.0;
//     loop {
//         clear_background(BLACK);
//         x = (x + 200.0 * get_frame_time()) % screen_width();
//         draw_circle(x, 120.0, 15.0, YELLOW);
//         next_frame().await
//     }
// }