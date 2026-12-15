macro_rules! max {
    ($x:expr) => {
        $x
    };
    ($x:expr, $($rest:expr),+) => {{
        // Replace this: it returns the first value without comparing.
        let a = $x;
        $( let _ = $rest; )+
        a
    }};
}

fn main() {
    println!("{} {}", max!(3), max!(3, 9, 2));
}
