# rcl - Rust Command-Line LeetCode

A CLI tool for LeetCode practice — pull official problem lists (Hot 100, etc.), navigate with next/prev, view solutions in terminal, auto-login via browser cookies.

## Installation

**Option 1: Download prebuilt binary (recommended)**

Go to [Releases](https://github.com/yxrxy/rcleetcode/releases) and download the binary for your platform:

```bash
# Linux / macOS
chmod +x rcl-linux-amd64
sudo mv rcl-linux-amd64 /usr/local/bin/rcl

# macOS ARM (Apple Silicon)
chmod +x rcl-macos-arm64
sudo mv rcl-macos-arm64 /usr/local/bin/rcl
```

**Option 2: Install from source (requires Rust toolchain)**

```bash
cargo install --git https://github.com/yxrxy/rcleetcode.git
```

## Quick Start

```bash
# 1. Initialize workspace
rcl init

# 2. Login (auto-extracts cookies from browser)
rcl auth login

# 3. Update problem cache
rcl cache update

# 4. Pull Hot 100 and activate
rcl pull hot100
rcl use top-100-liked

# 5. Start solving
rcl next          # fetch next problem, generate code template
rcl do            # open solution file in editor
rcl test          # test against LeetCode
rcl submit        # submit solution
rcl solution      # view solutions in terminal
rcl next          # next problem
```

## Commands

| Command | Description |
|---------|-------------|
| `rcl init` | Initialize workspace |
| `rcl auth login` | Login (auto-extracts cookies from browser) |
| `rcl auth login --manual` | Manual cookie input |
| `rcl auth whoami` | Show current user |
| `rcl cache update` | Fetch and cache all problem metadata |
| `rcl pick <id>` | Fetch problem and generate code template |
| `rcl info <id>` | View problem details in terminal |
| `rcl now` | Show current problem info and description |
| `rcl do` | Open solution file in editor |
| `rcl cat` | Print current solution code |
| `rcl cat q` | Print problem description |
| `rcl cat tc` | Print test cases |
| `rcl test [id]` | Run code against LeetCode test cases |
| `rcl submit [id]` | Submit solution |
| `rcl solution` | View solutions in terminal (interactive select) |
| `rcl solution -1` | View first solution directly |
| `rcl open <id>` | Open problem in browser |
| `rcl edit <id>` | Open solution file in editor |

**Problem List Management:**

| Command | Description |
|---------|-------------|
| `rcl pull hot100` | Pull LeetCode Hot 100 |
| `rcl pull interview150` | Pull Top Interview 150 |
| `rcl pull <slug>` | Pull any LeetCode study plan |
| `rcl create <name>` | Create a local problem list |
| `rcl import <URL>` | Import from a LeetCode discussion post URL |
| `rcl ls` | List all problem lists |
| `rcl use <name>` | Activate a problem list |
| `rcl show [name]` | Show list contents and progress |
| `rcl next` | Next problem in active list |
| `rcl prev` | Previous problem |
| `rcl goto <id>` | Jump to a specific problem in the list |
| `rcl add <name> <ids...>` | Add problems to a list |
| `rcl remove <name> <ids...>` | Remove problems from a list |
| `rcl delete <name>` | Delete a problem list |

## Supported Study Plan Aliases

| Alias | Study Plan |
|-------|-----------|
| `hot100` / `top100` | LeetCode Hot 100 |
| `interview150` | Top Interview 150 |
| `leetcode75` / `75` | LeetCode 75 |
| `sql50` | Top SQL 50 |
| `dp` | Dynamic Programming |
| `binary-search` | Binary Search |

You can also pass any studyplan slug directly: `rcl pull top-100-liked`.

## Workspace Structure

```
my-leetcode/
├── rcleetcode.yaml              # Configuration
├── lists/                       # Problem lists (YAML)
│   ├── top-100-liked.yaml
│   └── top-interview-150.yaml
└── cpp/                         # Solutions by language (default: C++)
    ├── 0001.two-sum/
    │   ├── solution.cpp         # Code template
    │   ├── testcases.txt        # Test cases
    │   └── question.md          # Problem description
    └── ...
```

## Configuration

`rcleetcode.yaml`:

```yaml
language: zh            # Problem description language
leetcode:
  site: cn              # cn or us
code:
  lang: cpp             # Default language (cpp / go / python3 / java / rust)
editor:
  command: ""           # Editor command (vim / code)
```

## Authentication

Priority (high to low):

1. Environment variables `LEETCODE_SESSION` + `LEETCODE_CSRFTOKEN`
2. Config file `~/.config/rcleetcode/auth.yaml`
3. Auto-extract from browser (Chrome / Firefox / Edge / Brave, etc.)

## License

MIT
