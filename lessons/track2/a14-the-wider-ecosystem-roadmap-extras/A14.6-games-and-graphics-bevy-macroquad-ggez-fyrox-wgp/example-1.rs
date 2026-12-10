/// Physics with a fixed time step gives the same result on every machine.
#[derive(Debug, Clone, Copy)]
struct Ball {
    y: f32,
    vy: f32,
}

fn step(b: Ball, dt: f32) -> Ball {
    let mut b = Ball { y: b.y + b.vy * dt, vy: b.vy - 9.8 * dt };
    if b.y < 0.0 {
        b.y = -b.y;
        b.vy = -b.vy * 0.8; // lose 20% on each bounce
    }
    b
}

fn main() {
    let mut ball = Ball { y: 10.0, vy: 0.0 };
    let dt = 1.0 / 60.0;
    let mut bounces = 0;
    for _ in 0..(60 * 5) {
        let before = ball.vy;
        ball = step(ball, dt);
        if before < 0.0 && ball.vy > 0.0 {
            bounces += 1;
        }
    }
    println!("after 5 simulated seconds: {bounces} bounces, height {:.2} m", ball.y);
}