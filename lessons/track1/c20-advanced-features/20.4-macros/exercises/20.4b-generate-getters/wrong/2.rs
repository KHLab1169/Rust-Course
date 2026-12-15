macro_rules! getters {
    ( $name:ident { $( $field:ident : $ty:ty ),* $(,)? } ) => {
        pub struct $name {
            $( $field: $ty ),*
        }
        impl $name {
            $(
                pub fn $field(&self) -> $ty {
                    self.$field.clone()
                }
            )*
        }
    };
}

getters!(Config { host: String, port: u16, verbose: bool });

fn main() {
    let c = Config { host: "localhost".into(), port: 8080, verbose: true };
    println!("{}:{} verbose={}", c.host(), c.port(), c.verbose());
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn getters_work() {
        let c = Config { host: "h".into(), port: 1, verbose: false };
        assert_eq!(*c.port(), 1);
        assert_eq!(c.host(), "h");
    }
}
