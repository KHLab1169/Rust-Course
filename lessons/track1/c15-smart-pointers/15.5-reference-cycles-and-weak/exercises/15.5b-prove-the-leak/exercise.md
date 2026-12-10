# Prove the leak

Make two nodes that hold Rc pointers to each other through RefCell, give the node type a Drop that prints, and show that nothing is printed when main ends. Then change one link to Weak and show both drops happen.

## Hints

- struct Pal { name: &'static str, other: RefCell<Option<Rc<Pal>>> } with a printing Drop.
- Set a.other to b and b.other to a, then let main end.
- The fixed version uses RefCell<Option<Weak<Pal>>> for one of the links.

## Explanation

The leaky pair never prints because each keeps the other's count above zero forever. Leaks are memory-safe in Rust, which is exactly why the compiler cannot help here; design ownership so back links are Weak.

## Checklist

- Make two nodes that hold Rc pointers to each other through RefCell, give the node type a Drop that prints, and show that nothing is printed when main ends
- Then change one link to Weak and show both drops happen
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
