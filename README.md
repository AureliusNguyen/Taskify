# Taskify

A fast CLI task tracker built in Rust.

## Prerequisites

Install Rust via [rustup](https://rustup.rs):

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

## Install

```bash
cargo install --git https://github.com/AureliusNguyen/Taskify
```

## Usage

```
Taskify <COMMAND>
```

### Commands

| Command          | Description                                            |
| ---------------- | ------------------------------------------------------ |
| `add <text>`     | Add a task. Use commas to add multiple at once         |
| `list [filter]`  | List tasks. Filter by `done`, `todo`, or a search term |
| `done <id>`      | Mark a task as done                                    |
| `undone <id>`    | Mark a task as not done                                |
| `rm <id>`        | Remove a task                                          |
| `rm done`        | Remove all done tasks                                  |
| `search <query>` | Search tasks by keyword                                |
| `help`           | Show help                                              |

### Examples

```bash
# Add tasks
Taskify add do leetcode
Taskify add do leetcode, do homework, buy groceries

# List and filter
Taskify list
Taskify list done
Taskify list todo

# Mark done / undone
Taskify done 1
Taskify done 3
Taskify undone 1

# Remove
Taskify rm 1

# Remove all tasks marked as DONE
Taskify rm done

# Search
Taskify search leetcode
```

## Storage

Tasks are saved to `tasks.json` in the current directory.

## Tech

- [clap](https://docs.rs/clap) for CLI argument parsing
- [serde](https://docs.rs/serde) + [serde_json](https://docs.rs/serde_json) for JSON persistence
