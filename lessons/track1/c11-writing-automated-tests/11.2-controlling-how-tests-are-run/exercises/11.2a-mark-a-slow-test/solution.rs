#[cfg(test)]
mod tests {
    #[test]
    fn quick() {
        assert_eq!(1 + 1, 2);
    }

    #[test]
    #[ignore = "slow"]
    fn slow() {
        std::thread::sleep(std::time::Duration::from_secs(3));
        assert!(true);
    }
}
// cargo test               -> 1 passed; 0 failed; 1 ignored
// cargo test -- --ignored  -> 1 passed (the slow one)