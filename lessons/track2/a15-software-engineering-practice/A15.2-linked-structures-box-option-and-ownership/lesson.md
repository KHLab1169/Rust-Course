# Linked structures: Box, Option and ownership

Build lists and trees with Option<Box<Node>>, move nodes with take(), and see why ownership makes linked structures the classic hard case in Rust and why Vec usually wins.

## Idea

Linked structures, lists and trees whose nodes point to other nodes, are the classic place where Rust feels different. In C a node holds a raw pointer that may be null; in Rust a node **owns** its children through `Option<Box<Node>>`. `Box` puts the child on the heap and gives the type a fixed size (a struct cannot contain itself directly), and `Option` stands for "there may be no child", with `None` playing the role of null, checked by the compiler.

Because every node has exactly one owner, moving nodes around means moving ownership. The key tool is `Option::take()`: it moves the value out of a field and leaves `None` behind, which is how you detach a node through a `&mut` reference without leaving a dangling pointer. `as_ref()` and `as_mut()` give you `Option<&T>` and `Option<&mut T>` for looking without taking. With those, a stack, a reversed list or a binary search tree needs no `unsafe` at all.

Structures where nodes are shared or point backwards (doubly linked lists, graphs) do not fit single ownership. The safe options are `Rc<RefCell<Node>>` with `Weak` for back edges, or, usually better, an **arena**: keep all nodes in a `Vec` and refer to them by index, as petgraph and many compilers do. Finally, remember that `Vec` and `VecDeque` beat linked lists for almost every real workload, because contiguous memory suits the CPU cache; linked structures earn their place when nodes must not move or when you split and join long sequences.

## How

- A child is `Option<Box<Node<T>>>`: None for no child, Box for an owned heap node.
- `self.head.take()` moves the node out and leaves None; then relink.
- `as_ref()` / `as_mut()` to look at or change a node without taking it.
- Shared or backward links: an arena (`Vec<Node>` plus indices) or `Rc<RefCell<..>>` with `Weak`.
- Long lists of boxes: write a loop-based `Drop` to avoid deep recursion.

## Common mistakes

**Trying to move a field out through `&mut`.** Use `take()` or `std::mem::replace`.

**`Rc<RefCell<..>>` cycles without Weak.** The nodes are never freed.

**Using a linked list where a Vec or VecDeque would do.** It is usually slower.

**Recursive Drop on a very long list.** It can overflow the stack.

## Key points

- `Option<Box<Node>>` is the safe nullable owning pointer.
- `take()` moves a value out and leaves None.
- Graphs and back links: arenas with indices, or Rc plus Weak.
- Contiguous collections usually win on real hardware.
