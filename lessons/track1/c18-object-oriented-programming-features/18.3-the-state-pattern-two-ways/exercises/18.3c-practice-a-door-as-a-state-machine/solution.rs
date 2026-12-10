#[derive(Debug, PartialEq)]
pub enum Door {
    Open,
    Closed,
    Locked { code: u32 },
}

pub enum Action {
    Open,
    Close,
    Lock(u32),
    Unlock(u32),
}

impl Door {
    pub fn apply(self, action: Action) -> Result<Door, String> {
        match (self, action) {
            (Door::Closed, Action::Open) => Ok(Door::Open),
            (Door::Open, Action::Close) => Ok(Door::Closed),
            (Door::Closed, Action::Lock(code)) => Ok(Door::Locked { code }),
            (Door::Locked { code }, Action::Unlock(given)) if given == code => Ok(Door::Closed),
            (Door::Locked { .. }, Action::Unlock(_)) => Err(String::from("wrong code")),
            (state, action) => {
                let a = match action {
                    Action::Open => "open",
                    Action::Close => "close",
                    Action::Lock(_) => "lock",
                    Action::Unlock(_) => "unlock",
                };
                let s = match state {
                    Door::Open => "open",
                    Door::Closed => "closed",
                    Door::Locked { .. } => "locked",
                };
                Err(format!("cannot {a} when {s}"))
            }
        }
    }
}