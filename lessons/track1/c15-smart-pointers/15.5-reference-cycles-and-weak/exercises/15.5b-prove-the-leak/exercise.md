# Prove the leak

Two Pal values that hold Rc pointers to each other are never dropped. Write link, which joins two pals with one strong link and one Weak back link, so both are dropped.

Specification:
- struct Pal { name, strong: RefCell<Option<Rc<Pal>>>, weak: RefCell<Option<Weak<Pal>>> } with a Drop that prints, and pal(name), are written for you.
- fn link(a: &Rc<Pal>, b: &Rc<Pal>) makes a hold b through its strong field, and b point back to a through its weak field.
- main first makes a leaky pair (both links strong) in a block, which prints nothing; then a pair joined with link, which prints "dropping fine a" and "dropping fine b" at the end of its block.

Examples:
- After link(&a, &b), b's weak link upgrades to a, and once a and b go out of scope both are dropped.

Edge cases: with two strong links instead, neither pal is ever dropped: that's the leak.

## Hints

- *a.strong.borrow_mut() = Some(Rc::clone(b));
- *b.weak.borrow_mut() = Some(Rc::downgrade(a));
- Rc::downgrade makes a Weak that doesn't count as an owner, so a can still be dropped.

## Explanation

The leaky pair never prints because each keeps the other's count above zero forever. Leaks are memory-safe in Rust, which is exactly why the compiler cannot help here; design ownership so back links are Weak.
