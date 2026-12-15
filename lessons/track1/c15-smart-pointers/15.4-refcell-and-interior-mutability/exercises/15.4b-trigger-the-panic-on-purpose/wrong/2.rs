use std::cell::RefCell;

fn fixed() -> i32 {
    let cell = RefCell::new(1);
    {
        let mut w = cell.borrow_mut();
        *w += 0;
    } // the mutable borrow ends here
    let r = cell.borrow();
    *r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "already mutably borrowed")]
    fn overlapping_borrows_panic() {
        let cell = RefCell::new(1);
        let _w = cell.borrow_mut();
        let _r = cell.borrow(); // panics at run time
    }

    #[test]
    fn scoped_borrows_are_fine() {
        assert_eq!(fixed(), 2);
    }
}
