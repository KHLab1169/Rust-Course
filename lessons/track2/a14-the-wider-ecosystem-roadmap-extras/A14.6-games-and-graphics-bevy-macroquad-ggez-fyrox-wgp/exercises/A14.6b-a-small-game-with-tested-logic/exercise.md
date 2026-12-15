# A small game with tested logic

Make a one-screen game with macroquad (or Bevy): a player moving with the arrow keys and items to collect. Keep the rules in a plain update function that doesn't touch the window, and unit-test it, including an item exactly at the collision distance.

Specification:
- pub struct State { pub player: (f32, f32), pub items: Vec<(f32, f32)>, pub score: u32 } is written for you.
- pub fn update(state: &mut State, dir: (f32, f32), dt: f32) moves the player by dir * 150 * dt on each axis (150 units a second), then collects every item within 20 units of the new position.
- An item exactly 20 units away is collected. Collected items are removed from items, in place, and each adds 1 to score.
- Only update is graded; the drawing code and the game loop are yours to write with macroquad or Bevy, and so are your own tests.

Examples:
- With the player at (0, 0) and items at (20, 0) and (50, 0), update(&mut s, (0.0, 0.0), 0.016) collects the first item: score becomes 1 and items is [(50.0, 0.0)].

Edge cases: moving right for half a second, update(&mut s, (1.0, 0.0), 0.5), moves the player from (0, 0) to (75, 0). Items keep their order.

## Hints

- Separate update(state, input, dt) from draw(state): only draw calls macroquad.
- A collision test is a distance check: (dx * dx + dy * dy) <= r * r.
- items.retain keeps the items that are still out of reach, and the change in length is the number collected.

## Explanation

Games are hard to test through the screen, so the professional habit is to keep rules pure and test them like any other code. The boundary test (an item exactly at the radius) is where off-by-one bugs live, in games as everywhere else.
