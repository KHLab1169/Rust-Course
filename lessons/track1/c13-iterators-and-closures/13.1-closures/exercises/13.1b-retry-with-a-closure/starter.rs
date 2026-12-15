fn retry<T, E>(times: u32, mut op: impl FnMut() -> Result<T, E>) -> Result<T, E> {
    todo!()
}

fn main() {
    let mut calls = 0;
    let r: Result<&str, &str> = retry(5, || {
        calls += 1;
        if calls < 3 { Err("not yet") } else { Ok("done") }
    });
    println!("{r:?} after {calls} calls");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn succeeds_on_the_third_try() {
        // let mut calls = 0;
        // let r: Result<u32, &str> = retry(5, || { ... });
        // assert_eq!(r, Ok(3));
    }
}
