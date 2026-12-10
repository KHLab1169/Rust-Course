# A small game with tested logic

Make a one-screen game with macroquad (or Bevy): a player moving with the arrow keys and items to collect. Keep the rules (movement, collisions, score) in plain functions or systems that don't touch the window, and unit-test them, including an item exactly at the collision distance.

## Hints

- Separate update(state, input, dt) from draw(state): only draw calls macroquad.
- A collision test is a distance check: (dx * dx + dy * dy) <= r * r.
- Run cargo test without opening a window; the game itself runs with cargo run.

## Explanation

Games are hard to test through the screen, so the professional habit is to keep rules pure and test them like any other code. The boundary test (an item exactly at the radius) is where off-by-one bugs live, in games as everywhere else.

## Checklist

- The game runs and the score increases
- Movement and collisions live in functions that don't draw
- Unit tests cover collecting, missing, and the exact-radius case
