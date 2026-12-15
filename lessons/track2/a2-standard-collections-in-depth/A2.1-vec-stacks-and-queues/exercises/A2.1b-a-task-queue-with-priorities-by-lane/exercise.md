# A task queue with priorities by lane

Simulate a support queue with two VecDeques, urgent and normal. Process tickets so that up to two urgent tickets are handled for every normal one, until both are empty, and return the processing order.

Specification:
- fn process(urgent: VecDeque<u32>, normal: VecDeque<u32>) -> Vec<u32> returns the ticket ids in the order they're handled.
- Each round takes up to two tickets from the front of urgent, then up to one from the front of normal. Rounds repeat until both queues are empty.

Examples:
- process(VecDeque::from([1, 2, 3]), VecDeque::from([10, 11])) is vec![1, 2, 10, 3, 11].

Edge cases: when one queue is empty, the other is handled in order: urgent alone gives the urgent ids, normal alone gives the normal ids. Both empty gives an empty Vec.

## Hints

- Loop while either queue is non-empty.
- Take up to two from urgent, then one from normal.
- Collect ticket ids into a Vec in the order processed.

## Explanation

Fair scheduling between lanes stops normal tickets from starving, a real requirement in support and job systems. VecDeque::from builds a queue straight from an array.
