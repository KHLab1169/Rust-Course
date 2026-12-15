# A graph of shared nodes

Build nodes A, B, C and D, where B and C both point to the same D, using Rc<Node> with a Vec of children. Then list the names reachable from A.

Specification:
- struct Node { name: &'static str, children: Vec<Rc<Node>> } is written for you.
- fn build() -> (Node, Rc<Node>) builds A with the children B and C, which both have the child D, and returns A and D. There is one D, shared through Rc.
- fn names(n: &Node) -> Vec<&'static str> returns the names reachable from n, depth-first: n's own name, then the names under each child, in order.
- main prints D's strong count and names(&a).

Examples:
- With (a, d) = build(), names(&a) is vec!["A", "B", "D", "C", "D"] and Rc::strong_count(&d) is 3.

Edge cases: D appears twice in names because two paths reach it. For a node with no children, names returns just its own name.

## Hints

- Build from the bottom up: D first, then B and C, each holding Rc::clone(&d), then A.
- names starts with vec![n.name] and extends it with names(child) for each child.
- D's count is 3: one for the variable d and one for each parent.

## Explanation

D's count is 3, one for the variable d and one for each parent. Notice D is printed twice when walking, because two paths reach it; this is a DAG, not a tree.
