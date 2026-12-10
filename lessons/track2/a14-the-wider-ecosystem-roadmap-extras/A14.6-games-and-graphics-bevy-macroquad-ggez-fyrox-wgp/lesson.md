# Games and graphics: Bevy, macroquad, ggez, Fyrox, wgpu

Survey Rust game development: Bevy's entity-component-system engine, the simpler macroquad and ggez for 2D games, Fyrox as a full engine with an editor, and wgpu as the portable graphics layer beneath many of them; and keep game logic testable without a window.

## Idea

Rust's game ecosystem has options at every level. **Bevy** is a data-driven engine built on an **entity-component-system** (ECS): entities are IDs, components are plain data structs, and systems are functions that query for components and run every frame, often in parallel. **macroquad** and **ggez** are simpler 2D frameworks with a classic game loop, great for small games and jams. **Fyrox** is a full engine with a scene editor. Underneath many of them, **wgpu** provides one GPU API over Vulkan, Metal, DirectX 12 and WebGPU.

From a testing point of view, the key design choice is the same as everywhere: keep **rules** (movement, collisions, scoring) in plain functions or systems that don't need a window or a GPU, so they can be unit-tested, and keep rendering thin.

Bevy evolves quickly and renames APIs between releases, so tutorials and examples must match the version you depend on.

## How

- Bevy: `#[derive(Component)]`, systems take `Query<...>` and `Res<...>`, register with `add_systems(Update, ...)`.
- macroquad: `#[macroquad::main("Title")] async fn main()` with a `loop { ...; next_frame().await }`.
- Separate `update(state, input, dt)` from drawing; test update.
- Use fixed time steps for deterministic simulation tests.

## Common mistakes

**Logic tangled with rendering**, so nothing can be tested without a window.

**Variable time steps in physics**, giving different results on fast and slow machines.

**Copying Bevy examples from another version** without checking renamed APIs.

## Key points

- Bevy: ECS with components as data and systems as logic; wgpu underneath.
- macroquad and ggez for simple 2D games; Fyrox for an editor-based engine.
- Keep rules pure and use fixed time steps so they're testable.
