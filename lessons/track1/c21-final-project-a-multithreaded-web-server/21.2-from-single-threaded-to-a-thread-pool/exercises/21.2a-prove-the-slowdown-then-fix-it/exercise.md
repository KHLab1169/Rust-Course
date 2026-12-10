# Prove the slowdown, then fix it

Add a GET /sleep route that sleeps five seconds. Open /sleep and / in two tabs and observe / waiting. Then use your ThreadPool with four threads in main via pool.execute(|| handle_connection(stream)) and observe / responding immediately.

## Hints

- Add a match arm: "GET /sleep HTTP/1.1" => { thread::sleep(Duration::from_secs(5)); ("HTTP/1.1 200 OK", "hello.html") }
- Put ThreadPool in src/lib.rs and use hello::ThreadPool; in main.rs.
- The closure needs to own the stream, which happens automatically because handle_connection takes it by value.

## Explanation

With four workers, up to four slow requests can run before anyone has to wait. A fixed-size pool protects the server from creating unlimited threads under heavy load, the same reason load testers cap their concurrency.

## Checklist

- Add a GET /sleep route that sleeps five seconds
- Open /sleep and / in two tabs and observe / waiting
- Then use your ThreadPool with four threads in main via pool.execute(|| handle_connection(stream)) and observe / responding immediately
- You could explain each point out loud to someone else
