fn swap_ends(v: &mut [i32]) {
    if v.len() < 3 {
        return;
    }
    let p = v.as_mut_ptr();
    // SAFETY: len >= 2, so index 0 and len - 1 are both valid,
    // distinct elements of this exclusively borrowed slice.
    unsafe {
        std::ptr::swap(p, p.add(v.len() - 1));
    }
}

fn main() {
    let mut v = [1, 2, 3, 4];
    swap_ends(&mut v);
    println!("{v:?}");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn matches_safe_version() {
        let mut a = [5, 6, 7];
        let mut b = a;
        swap_ends(&mut a);
        b.swap(0, 2);
        assert_eq!(a, b);
        let mut one = [9];
        swap_ends(&mut one);
        assert_eq!(one, [9]);
    }
}
