# Examples for A14.6

## Worked example: A Bevy system and a macroquad loop

Bevy moves fast and renames things between releases (delta_seconds became delta_secs, for example), so check the version of any tutorial against the crate you use. macroquad and ggez suit small 2D games and game jams; Fyrox ships a scene editor; wgpu is the cross-platform GPU API (Vulkan, Metal, DirectX, WebGPU) that Bevy renders with.

## Example 1: A fixed-step simulation you can test

Because the step is a pure function with a fixed `dt`, the same input always gives the same output, so a test can assert the exact number of bounces. Using the real frame time instead would make results vary with machine speed: a classic source of flaky game tests.
