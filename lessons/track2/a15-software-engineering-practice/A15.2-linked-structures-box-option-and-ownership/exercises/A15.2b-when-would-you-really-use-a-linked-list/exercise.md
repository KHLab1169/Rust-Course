# When would you really use a linked list?

Read the opening of 'Learn Rust With Entirely Too Many Linked Lists' and the std::collections guidance on LinkedList. In five or six sentences, explain why Vec or VecDeque is usually faster than a linked list on modern hardware, name one case where a linked structure is still the right tool, and say how you would store a graph (nodes that point at each other) in safe Rust.

## Hints

- Think about where the items sit in memory and what the CPU cache does with that.
- Splicing two lists together, or intrusive lists in kernels, are the usual exceptions.
- Graphs: indices into a Vec (an arena), or Rc<RefCell<...>> with Weak for back edges.

## Explanation

Interviewers like this question because the honest answer is about hardware and ownership, not about Big-O tables.

## Checklist

- Explains the cache and allocation cost of linked nodes
- Names a real case for a linked structure
- Gives a safe way to store a graph (arena indices or Rc/Weak)
