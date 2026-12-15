macro_rules! getters {
    ( $name:ident { $( $field:ident : $ty:ty ),* } ) => {
        pub struct $name {
            $( $field: $ty ),*
        }
        // Add an impl block here with a getter for each field.
    };
}

getters!(Config { host: String, port: u16, verbose: bool });

fn main() {
    let c = Config { host: "localhost".into(), port: 8080, verbose: true };
    // println!("{}:{} verbose={}", c.host(), c.port(), c.verbose());
}
