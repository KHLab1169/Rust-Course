pub fn largest<T: PartialOrd>(list: &[T]) -> Option<&T> {
    let mut best = list.first()?;
    for item in list {
        if item < best {
            best = item;
        }
    }
    Some(best)
}

pub trait Describe {
    fn name(&self) -> String;
    fn describe(&self) -> String {
        format!("This is {}.", self.name())
    }
}

pub struct Dog {
    pub name: String,
}

pub struct Robot {
    pub model: String,
}

impl Describe for Dog {
    fn name(&self) -> String {
        self.name.clone()
    }
}

impl Describe for Robot {
    fn name(&self) -> String {
        self.model.clone()
    }

    fn describe(&self) -> String {
        format!("Beep. I am {}.", self.model)
    }
}
