# Practice: A door as a state machine

Model a door with an enum of states, so impossible transitions are errors instead of bugs.

Specification:
- enum Door { Open, Closed, Locked { code: u32 } } derives Debug and PartialEq.
- enum Action { Open, Close, Lock(u32), Unlock(u32) }.
- Door::apply(self, action) -> Result<Door, String> allows: Closed + Open -> Open; Open + Close -> Closed; Closed + Lock(c) -> Locked with code c; Locked + Unlock(c) with the right code -> Closed.
- A wrong code gives Err("wrong code"); every other combination gives Err("cannot ACTION when STATE") using lower-case names, such as "cannot lock when open".

Examples:
- Door::Closed.apply(Action::Lock(42)) is Ok(Door::Locked { code: 42 })

## Hints

- match on the pair (self, action) and list the allowed transitions first.
- A guard (if given == code) checks the unlock code.
- A final catch-all arm turns everything else into an error message.

## Explanation

apply takes self by value, so after a transition the old state can't be used by mistake. This enum version is the alternative the book describes to trait-object states: all transitions are visible in one match, and the compiler checks every combination is handled.
