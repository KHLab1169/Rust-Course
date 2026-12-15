use std::cell::RefCell;

fn fixed() -> i32 {
    let cell = RefCell::new(1);
    let mut w = cell.borrow_mut();
    *w += 1;
    let r = cell.borrow(); // panics: w still holds the mutable borrow
    *r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "already mutably borrowed")]
    fn overlapping_borrows_panic() {
        // let cell = RefCell::new(1);
        // ...
    }
}
