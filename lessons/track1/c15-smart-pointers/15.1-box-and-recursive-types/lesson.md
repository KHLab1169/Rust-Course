# Box and recursive types

Put data on the heap with Box, why recursive types such as a cons list need indirection, and when Box is the right choice.

## Idea

A **smart pointer** is a struct that acts like a pointer but carries extra capabilities and ownership rules. `String` and `Vec` are smart pointers; the chapter adds the general-purpose ones. The simplest is **`Box<T>`**: it stores a value on the **heap** and keeps only a pointer on the stack. `let b = Box::new(5);` works like any value: it is dropped (stack pointer and heap data) when it goes out of scope, and you use it like the value inside thanks to dereferencing.

Box has three main uses. First, **recursive types**: a type that contains itself, like a cons list (`List::Cons(1, rest)`) or a tree node with children. Rust must know every type's size at compile time, and a type that contains itself directly would be infinitely large; a `Box<List>` field is just a pointer of known size, which breaks the recursion. Second, **large values** you want to move without copying many bytes: moving a Box moves only the pointer. Third, **trait objects**, `Box<dyn Trait>`, holding values of different types behind one interface (chapter 18).

Box has no run-time overhead beyond the heap allocation itself, and none of the extra features of `Rc` or `RefCell`. Reach for it when you need indirection or heap allocation with a single owner.

## How

- `Box::new(value)` puts the value on the heap; `*b` dereferences.
- Recursive types: `enum List { Cons(i32, Box<List>), Nil }`.
- Trees: `Option<Box<Node>>` for optional children.
- Moving a Box moves only the pointer.
- Dropped automatically, heap data included, when it goes out of scope.

## Common mistakes

**Boxing everything.** Box adds a heap allocation; use it for recursion, large values or trait objects.

**Recursive types without indirection.** Infinite size; use Box (or Vec, Rc).

**Thinking Box is like a garbage-collected reference.** It has exactly one owner and is freed when that owner goes away.

## Key points

- `Box<T>` stores a value on the heap with a single owner.
- Recursive types need a Box to have a known size.
- Moving a Box moves only the pointer.
- Use it for recursion, large values and trait objects.
