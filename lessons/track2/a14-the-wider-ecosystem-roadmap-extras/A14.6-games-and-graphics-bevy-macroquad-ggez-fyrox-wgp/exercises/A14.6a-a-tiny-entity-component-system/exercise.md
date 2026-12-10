# A tiny entity-component system

Bevy organises a game as entities (IDs), components (plain data) and systems (functions over components). Write the core of one with no engine at all.

Specification:
- World has public Vecs positions: Vec<Option<(f32, f32)>>, velocities: Vec<Option<(f32, f32)>> and healths: Vec<Option<i32>>, one slot per entity, and next_id.
- spawn(&mut self) returns a new entity id (usize) and pushes None into every component Vec.
- movement_system(&mut self, dt: f32) adds velocity * dt to the position of every entity that has both.
- damage_system(&mut self, amount: i32) -> Vec<usize> subtracts amount from every entity with health and returns the ids whose health dropped to 0 or below, in id order; those entities lose all their components.

Examples:
- an entity at (0, 0) with velocity (2, 1), after movement_system(0.5), is at (1, 0.5)

Edge cases: an entity with a position but no velocity doesn't move.

## Hints

- Every component Vec has one slot per entity, so the id is just an index.
- zip positions with velocities and update only where both are Some.
- Collect the dead ids first, then clear their slots in a second loop.

## Explanation

Keeping data in plain arrays and logic in systems is what makes ECS engines like Bevy fast and easy to parallelise: a system touches only the components it needs. It also makes game logic testable without a window or a GPU, as these tests show.
