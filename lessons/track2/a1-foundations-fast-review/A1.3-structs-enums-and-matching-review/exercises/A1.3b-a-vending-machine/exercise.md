# A vending machine

Model a vending machine as a State enum with a next(self, event) method that returns the new state, or an error message when the event isn't allowed.

Specification:
- enum State { Idle, HasMoney(u32), Dispensing(String) } and enum Event { InsertCoin(u32), Select(String, u32), Cancel } are written for you. Select holds an item and its price.
- fn next(self, event: Event) -> Result<State, String> allows these moves:
- Idle with InsertCoin(c) gives HasMoney(c); HasMoney(m) with InsertCoin(c) gives HasMoney(m + c).
- HasMoney(m) with Select(item, price) gives Dispensing(item) when m is at least price, and otherwise Err("need N more"), where N is price - m.
- HasMoney with Cancel gives Idle.
- Anything else gives Err("event not allowed in S"), where S is the state written with {:?}.

Examples:
- Idle, then InsertCoin(200), then Select("gum", 150), gives Dispensing("gum").
- HasMoney(100) with Select("chips", 150) gives Err("need 50 more").

Edge cases: exactly enough money is enough. Idle with Cancel gives Err("event not allowed in Idle").

## Hints

- Match on the pair (self, event) to list the valid moves.
- A guard such as if m >= price splits the Select arm in two.
- A catch-all arm (s, _) returns Err with format!("event not allowed in {s:?}").

## Explanation

Matching on a tuple of (state, event) lists every legal transition in one place, which makes reviewing and testing a state machine straightforward.
