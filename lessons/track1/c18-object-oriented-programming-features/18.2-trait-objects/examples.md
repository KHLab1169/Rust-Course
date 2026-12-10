# Examples for 18.2

## Worked example: A GUI screen of mixed components

A generic Screen<T: Draw> could only hold one component type at a time; Box<dyn Draw> holds any mix. The cost is a pointer lookup per call and no inlining. A trait can be used with dyn only if its methods do not return Self or take generic type parameters.

## Example 1: A screen of mixed components

Three different types live in one vector because each is boxed as a `dyn Draw`, and `render` calls the right `draw` for each through its vtable. The size check shows the fat pointer: a reference to a trait object is twice the size of an ordinary reference.

## Example 2: Clone cannot be a trait object

`Clone::clone` returns `Self`, a concrete type the vtable cannot know about, so `dyn Clone` is not allowed and the compiler explains that the trait is not dyn compatible. Libraries that need cloneable trait objects add a method like `fn box_clone(&self) -> Box<dyn MyTrait>` instead.
