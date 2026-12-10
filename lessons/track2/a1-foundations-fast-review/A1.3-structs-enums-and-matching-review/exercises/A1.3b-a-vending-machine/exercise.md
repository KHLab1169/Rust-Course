# A vending machine

Model a vending machine as enum State { Idle, HasMoney(u32), Dispensing(String) } with a method next(self, event: Event) -> State, where Event is InsertCoin(u32), Select(String, u32) (an item and its price) or Cancel. Return an error message as a String when an event is invalid in the current state.

## Hints

- fn next(self, event: Event) -> Result<State, String>
- Match on the pair (self, event) to list valid transitions.
- A catch-all arm returns Err with a message naming the state.

## Explanation

Matching on a tuple of (state, event) lists every legal transition in one place, which makes reviewing and testing a state machine straightforward.

## Checklist

- Model a vending machine as enum State { Idle, HasMoney(u32), Dispensing(String) } with a method next(self, event: Event) -> State, where Event is InsertCoin(u32), Select(String, u32) (an item and its price) or Cancel
- Return an error message as a String when an event is invalid in the current state
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
