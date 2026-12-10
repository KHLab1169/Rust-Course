# Read the lock file

Open Cargo.lock in the dice project and find the exact version of rand that Cargo chose. Explain in your notes why the file should be committed for programs.

## Hints

- Search the file for name = "rand".
- The version line under it is the exact version.
- Think about what happens when a teammate builds the project six months from now.

## Explanation

Cargo.toml says which versions are acceptable; Cargo.lock says which exact ones were used. Committing the lock file makes builds repeatable, which matters a lot when you are tracking down a bug that only appears on one machine.

## Checklist

- Open Cargo.lock in the dice project and find the exact version of rand that Cargo chose
- Explain in your notes why the file should be committed for programs
- You could explain each point out loud to someone else
