# Examples for W3.1

## Worked example: The rules in one function

Four rules, one match. Keeping the rules in a pure function makes them trivial to test before any WebAssembly is involved. #[repr(u8)]-style values (0 and 1) let JavaScript read cells directly from WASM memory later.

## Example 1: Wrap-around neighbour counting on a flat grid

On a torus the four corners are mutual neighbours, so each corner cell sees three live neighbours and the cells beside the corners see one or two, even though they look far apart on the flat printout. Adding `height - 1` instead of subtracting 1 keeps the arithmetic in unsigned integers, so there's no underflow and no special case for edges.

## Example 2: What JavaScript sees: a pointer and a length

JavaScript builds a `Uint8Array` over WebAssembly memory at the address the pointer gives, so drawing reads Rust's buffer directly; the Rust `from_raw_parts` view here does the same thing to show it. One byte per cell keeps this simple; packing eight cells per byte would use less memory but make the drawing code more complex.
