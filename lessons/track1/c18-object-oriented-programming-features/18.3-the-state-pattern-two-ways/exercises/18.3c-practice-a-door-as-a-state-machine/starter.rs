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
        todo!()
    }
}
