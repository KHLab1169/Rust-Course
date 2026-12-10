# Practice: A channel pipeline

Write count_words_parallel(lines, workers) that sends work to several threads over a channel and collects the counts.

Specification:
- lines: Vec<String>, workers: usize (at least 1).
- Give each worker every workers-th line (worker i gets lines i, i + workers, ...).
- Each worker sends one (worker_id, word_count) message on an mpsc channel.
- Return the total word count. Make sure the receiving loop ends: drop the original sender.

Examples:
- 3 lines with 2, 3 and 1 words and 2 workers give 6

Edge cases: more workers than lines works (some send 0); no lines returns 0.

## Hints

- Each thread needs its own sender: let tx = tx.clone(); before spawning.
- skip(id).step_by(workers) picks every workers-th line starting at id.
- rx.iter() ends only when every sender is dropped, including the original one.

## Explanation

Channels move data between threads without shared state. The classic hang is forgetting drop(tx): the receiver keeps waiting for a sender that will never send, so the loop never ends.
