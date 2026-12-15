use std::thread::{self, JoinHandle};

fn spawn_all(names: &[&str]) -> Vec<JoinHandle<usize>> {
    names
        .iter()
        .rev()
        .map(|name| {
            let owned = name.to_string(); // 'static: owns its data
            thread::spawn(move || owned.len())
        })
        .collect()
}

fn main() {
    let hs = spawn_all(&["ada", "grace"]);
    let lens: Vec<usize> = hs.into_iter().map(|h| h.join().unwrap()).collect();
    println!("{lens:?}");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lengths() {
        let lens: Vec<usize> = spawn_all(&["a", "bcd"]).into_iter().map(|h| h.join().unwrap()).collect();
        assert_eq!(lens, vec![1, 3]);
    }
}
