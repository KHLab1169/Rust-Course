# A bounded queue

Use mpsc::sync_channel(2) so a fast producer has to wait for a slow consumer. Print when each item is sent and received to see the back-pressure.

## Hints

- sync_channel(2) holds at most two unreceived messages.
- send blocks when the buffer is full.
- Make the consumer sleep 50 ms per item and the producer not sleep at all.

## Explanation

Back-pressure stops a fast producer from filling memory when the consumer cannot keep up, the same idea as a bounded queue in a load-testing tool. An unbounded channel would let the producer race ahead.

## Checklist

- Use mpsc::sync_channel(2) so a fast producer has to wait for a slow consumer
- The producer gets ahead by only a few items, then waits for the consumer
- The program ends on its own once the last item is received
- Print when each item is sent and received to see the back-pressure
- cargo build shows no warnings
- cargo clippy has nothing to report
