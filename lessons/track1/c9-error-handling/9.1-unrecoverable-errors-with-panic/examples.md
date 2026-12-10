# Examples for 9.1

## Worked example: Causing and reading a panic

A panic means the program reached a state it cannot sensibly continue from, usually a bug. By default Rust unwinds, cleaning up each function's values on the way out. Setting panic = 'abort' under [profile.release] in Cargo.toml makes the program stop immediately and the binary smaller.

## Example 1: A panic stops the program with a message

The second call broke the function's precondition, so it panicked with a message explaining whose mistake it was, including the file and line. As the panic unwinds out of `main`, Rust still frees every value that is alive, so memory and open files are cleaned up; lesson 15.2 shows how to run your own cleanup code at that moment. The last line never ran.

## Example 2: expect puts your explanation into the panic

Indexing past the end of a Vec, `unwrap` on `None` or `Err`, and dividing an integer by zero all panic the same way on bad data. `expect` puts your own explanation in front of the underlying error, which makes it far more useful than a bare `unwrap`: the message says what was expected, and the location says where to look.
