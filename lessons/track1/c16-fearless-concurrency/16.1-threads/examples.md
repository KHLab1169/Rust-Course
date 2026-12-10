# Examples for 16.1

## Worked example: spawn, join, move and scope

A spawned thread might outlive the function that started it, so it cannot borrow local variables; move gives it ownership instead. thread::scope guarantees every thread ends before the scope does, so borrowing is allowed there. When main returns, any threads still running are stopped.

## Example 1: spawn, join, move and scope

Each thread returned a value that `join` delivered; joining in spawn order gives a predictable result order even though the threads finished in reverse. The second thread needed `move` to own its copy of the words. Inside `thread::scope`, two threads borrowed halves of the data and wrote into separate halves of `totals`, with no `move` and no copies.

## Example 2: A thread cannot borrow a local without move

The new thread might outlive `main`'s `scores`, so borrowing it is refused; the compiler explains that the closure may outlive the current function and suggests `move`. With `move ||`, the vector's ownership transfers into the thread, and `main` can no longer use it, which is exactly what makes it safe.
