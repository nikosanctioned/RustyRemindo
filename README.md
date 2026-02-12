# RustyRemindo

Simple CLI reminder app written in Rust.

## Features

- Add reminders with optional due date.
- List pending reminders or all reminders.
- Mark reminders as done.
- Delete reminders.
- Persist reminders in a local file (`reminders.db` by default).

## Run

```bash
cargo run -- add "Pay electricity bill" --due 2026-02-20
cargo run -- list
cargo run -- done 1
cargo run -- list --all
cargo run -- delete 1
```

## Commands

```text
rusty-remindo add <text> [--due YYYY-MM-DD]
rusty-remindo list [--all]
rusty-remindo done <id>
rusty-remindo delete <id>
rusty-remindo help
```

## Storage file

- Default: `reminders.db` in the current working directory.
- Override with env var:

```bash
REMINDO_DB=/tmp/my-reminders.db cargo run -- list
```
