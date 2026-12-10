# A nested module in a folder

Add a nested module geometry::solids with pub fn sphere_volume(r: f64) -> f64 in its own file, and call it from main.

## Hints

- In geometry.rs add pub mod solids;
- Create the folder src/geometry and the file solids.rs inside it.
- The volume is 4/3 * PI * r cubed.

## Explanation

A module named solids declared in geometry.rs lives at geometry/solids.rs. Keeping this rule in mind makes any Rust project easy to navigate. powi(3) raises a float to an integer power.

## Checklist

- Add a nested module geometry::solids with pub fn sphere_volume(r: f64) -> f64 in its own file, and call it from main
- You could explain each point out loud to someone else
