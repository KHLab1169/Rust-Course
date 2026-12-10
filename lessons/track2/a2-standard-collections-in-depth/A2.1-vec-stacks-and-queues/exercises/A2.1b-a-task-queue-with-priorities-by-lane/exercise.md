# A task queue with priorities by lane

Simulate a support queue with two VecDeques, urgent and normal. Process tickets so that up to two urgent tickets are handled for every normal one, until both are empty, and return the processing order.

## Hints

- Loop while either queue is non-empty.
- Take up to two from urgent, then one from normal.
- Collect ticket ids into a Vec in the order processed.

## Explanation

Fair scheduling between lanes stops normal tickets from starving, a real requirement in support and job systems. VecDeque::from builds a queue straight from an array.

## Checklist

- Simulate a support queue with two VecDeques, urgent and normal
- Process tickets so that up to two urgent tickets are handled for every normal one, until both are empty, and return the processing order
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
