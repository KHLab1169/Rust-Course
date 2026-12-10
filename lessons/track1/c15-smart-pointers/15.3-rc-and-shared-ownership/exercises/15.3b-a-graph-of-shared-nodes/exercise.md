# A graph of shared nodes

Build nodes A, B, C, D where B and C both point to D, using Rc<Node> with a Vec of children. Print D's strong count and the names reachable from A.

## Hints

- struct Node { name: &'static str, children: Vec<Rc<Node>> }
- Build from the bottom up, D first, then B and C cloning the Rc of D, then A.
- A recursive function can print the names depth-first.

## Explanation

D's count is 3, one for the variable d and one for each parent. Notice D is printed twice when walking, because two paths reach it; this is a DAG, not a tree.

## Checklist

- Build nodes A, B, C, D where B and C both point to D, using Rc<Node> with a Vec of children
- Print D's strong count and the names reachable from A
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
