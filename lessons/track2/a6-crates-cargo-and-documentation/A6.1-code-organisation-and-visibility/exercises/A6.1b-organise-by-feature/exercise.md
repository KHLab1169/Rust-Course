# Organise by feature

Sketch the src/ layout for a todo application with users, tasks and notifications, first organised by type (models, services, handlers) and then by feature (users, tasks, notifications). Note one advantage of each.

## Hints

- By type puts all structs together, all services together, and so on.
- By feature puts everything about tasks in one module.
- Think about how many files a typical change touches.

## Explanation

Most growing Rust codebases drift toward organising by feature, because module privacy then matches the boundaries of the domain.

## Checklist

- Sketch the src/ layout for a todo application with users, tasks and notifications, first organised by type (models, services, handlers) and
- By feature (users, tasks, notifications)
- Note one advantage of each
- You could explain each point out loud to someone else
