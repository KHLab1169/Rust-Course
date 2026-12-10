# Modules and privacy

Group related code with mod, the module tree that starts at the crate root, private by default, pub on items, and how privacy works for struct fields and enum variants.

## Idea

**Modules** organise code inside a crate into a tree of named scopes. `mod front_of_house { ... }` declares a module; modules can nest, and the crate root is the implicit top of the tree, called `crate`. Modules group related code and, just as importantly, control **privacy**.

Everything in Rust is **private by default**: an item (function, struct, enum, module, constant) is visible only inside the module where it is defined and its children. `pub` makes an item visible to the parent module and beyond. That default lets you hide implementation details and change them freely, exposing only a small, deliberate public interface.

Privacy has two details worth remembering. For **structs**, `pub struct` makes the type public but its **fields stay private** unless each is marked `pub`; a struct with private fields can only be created through a public constructor, which is how you guarantee its fields are always valid. For **enums**, `pub enum` makes **all variants** public, because an enum with hidden variants would be unusable. Child modules can see everything in their ancestors (private items included); parents cannot see into children's private items.

## How

- `mod name { ... }` declares a module; nest freely.
- Items are private by default; `pub` exposes them to the parent and beyond.
- `pub struct` with private fields + a `pub fn new` keeps invariants.
- `pub enum` exposes all variants.
- Children see their ancestors' private items; parents don't see children's.

## Common mistakes

**Making everything `pub`.** You lose the ability to change internals. Expose the minimum.

**`pub struct` and expecting public fields.** Fields need their own `pub`.

**Public fields on types with invariants.** Keep them private and provide methods.

## Key points

- Modules form a tree rooted at `crate`.
- Items are private by default; `pub` opens them up.
- Struct fields have their own privacy; enum variants follow the enum.
- Private fields plus constructors guarantee valid instances.
