use std::sync::mpsc;
use std::thread;

pub fn count_words_parallel(lines: Vec<String>, workers: usize) -> usize {
    let workers = workers.max(1);
    let (tx, rx) = mpsc::channel();
    for id in 0..workers {
        let tx = tx.clone();
        let mine: Vec<String> = lines.iter().skip(id).step_by(workers).cloned().collect();
        thread::spawn(move || {
            let count = mine.iter().map(|l| l.split_whitespace().count()).sum::<usize>();
            tx.send((id, count)).unwrap();
        });
    }
    drop(tx);
    rx.iter().take(1).map(|(_, count)| count).sum()
}
