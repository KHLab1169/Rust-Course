# Examples for W3.3

## Worked example: Deploying to GitHub Pages

Every push to main runs the native tests, builds the WebAssembly package and publishes the www folder, so the live demo always matches the code. A clickable demo link at the top of the README is the single most effective thing for a portfolio project.

## Example 1: Deploying the demo to GitHub Pages on every push

The workflow runs the native pattern tests before building, so a broken simulation never gets deployed. It then copies only the page and the generated package into a `site` folder and publishes it; removing `pkg/.gitignore` (which wasm-pack creates) avoids confusion if the folder is ever committed. The Pages source must be set to "GitHub Actions" once in the repository settings.

## Example 2: Release settings for a small .wasm file

The debug build is over a megabyte, mostly debug information and unoptimised code; the release build with size settings and wasm-opt shrinks to about 16 KB, small enough to load instantly on a phone. `twiggy` confirms that the simulation itself dominates what remains. (Sizes are typical; yours will vary slightly with versions.)
