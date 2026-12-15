fn retry<T, E>(times: u32, mut op: impl FnMut() -> Result<T, E>) -> Result<T, E> {
    let first = op();
    if first.is_ok() {
        return first;
    }
    for _ in 1..times {
        if let Ok(v) = op() {
            return Ok(v);
        }
    }
    first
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
    fn gives_up() {
        let mut n = 0;
        let r: Result<(), u32> = retry(3, || {
            n += 1;
            Err(n)
        });
        assert_eq!(r, Err(3));
    }
}
