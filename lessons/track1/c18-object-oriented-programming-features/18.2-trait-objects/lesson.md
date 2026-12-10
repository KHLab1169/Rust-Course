# Trait objects

Store values of different types behind dyn Trait in a Box, dynamic dispatch through a vtable, the difference from generics, and which traits can be made into trait objects (dyn compatibility).

## Idea

A `Vec<T>` holds one type. What about a GUI screen holding buttons, text boxes and images, all of which can be drawn? **Trait objects** solve this: `Box<dyn Draw>` is a pointer to *some* value implementing `Draw`, with its concrete type erased. A `Vec<Box<dyn Draw>>` can hold a Button and a TextField side by side, and calling `component.draw()` runs the right implementation for each.

That call uses **dynamic dispatch**: a trait object is a "fat pointer" made of a pointer to the data and a pointer to a **vtable**, a table of function pointers for that type's implementation of the trait. At run time, the call looks up the method in the vtable. Generics, by contrast, use **static dispatch**: the compiler generates a specialised copy per type (monomorphisation) and calls the method directly, which allows inlining. Static dispatch is a little faster; trait objects allow **heterogeneous collections** and types chosen at run time, such as plug-ins, and keep binaries smaller.

Not every trait can become a trait object: it must be **dyn compatible** (formerly "object safe"). Roughly, its methods cannot be generic and cannot return `Self`, because the vtable needs a fixed set of concrete functions. `Clone` is the classic example of a trait that cannot be used as `dyn Clone`.

## How

- `Box<dyn Trait>`, `&dyn Trait` or `Rc<dyn Trait>` for a value of any implementing type.
- `Vec<Box<dyn Trait>>` for heterogeneous collections.
- Dynamic dispatch through a vtable; generics use static dispatch.
- Choose generics for one type per use and speed; trait objects for mixed types at run time.
- Dyn-compatible traits: no generic methods, no `Self` return values (or mark them `where Self: Sized`).

## Common mistakes

**`Box<dyn Trait>` where generics would do.** Static dispatch is simpler and faster when one type is used at a time.

**Generic methods on traits meant for `dyn`.** They make the trait not dyn compatible.

**Downcasting trait objects all the time.** If you need the concrete type, an enum is probably a better fit.

## Key points

- `dyn Trait` erases the concrete type behind a pointer.
- Trait objects enable heterogeneous collections and run-time choice.
- Calls go through a vtable (dynamic dispatch); generics dispatch statically.
- Only dyn-compatible traits can be used as trait objects.
