# rcl - Rust Command-Line LeetCode

[中文](#中文) | [English](#english)

---

## 中文

**rcl** 是一个用 Rust 编写的命令行 LeetCode 刷题工具，支持从力扣拉取题目、生成代码模板、测试提交，以及**题单管理**（拉取 Hot 100 等官方题单，在题单内上下切换题目）。

### 安装

**方式一：下载预编译二进制（推荐）**

前往 [Releases](https://github.com/yxrxy/rcleetcode/releases) 下载对应平台的二进制文件，放到 `PATH` 中：

```bash
# Linux / macOS
chmod +x rcl-linux-amd64
sudo mv rcl-linux-amd64 /usr/local/bin/rcl

# 或 macOS ARM (Apple Silicon)
chmod +x rcl-macos-arm64
sudo mv rcl-macos-arm64 /usr/local/bin/rcl
```

**方式二：从 GitHub 源码安装（需要 Rust 工具链）**

```bash
cargo install --git https://github.com/yxrxy/rcleetcode.git

# 或克隆后本地安装
git clone https://github.com/yxrxy/rcleetcode.git
cd rcleetcode
cargo install --path .
```

### 快速开始

```bash
# 1. 初始化工作区
rcl init

# 2. 登录（自动从浏览器提取 cookie，零手动操作）
rcl auth login

# 3. 刷新题目缓存
rcl cache update

# 4. 拉取 Hot 100 题单并激活
rcl pull hot100
rcl use top-100-liked

# 5. 开始刷题
rcl next          # 自动拉取下一题并生成代码模板
rcl next          # 继续下一题，跨分组自动跳转
rcl prev          # 回到上一题
```

### 命令一览

| 命令 | 说明 |
|------|------|
| `rcl init` | 初始化工作区，生成 `rcleetcode.yaml` |
| `rcl auth login` | 登录（默认自动从浏览器提取 cookie） |
| `rcl auth login --manual` | 手动输入 cookie |
| `rcl auth whoami` | 显示当前用户 |
| `rcl auth logout` | 清除凭证 |
| `rcl cache update` | 拉取并缓存所有题目列表 |
| `rcl cache clear` | 清除缓存 |
| `rcl pick <题号>` | 拉取题目，生成代码模板（支持数字 ID / slug / `today` / `last`） |
| `rcl pick 1 -l go` | 指定语言拉取 |
| `rcl info <题号>` | 在终端查看题目详情 |
| `rcl test [题号]` | 提交代码到 LeetCode 测试（默认 `last`） |
| `rcl submit [题号]` | 提交代码（默认 `last`） |
| `rcl open <题号>` | 在浏览器中打开题目 |
| `rcl edit <题号>` | 用编辑器打开解题文件 |

**题单管理：**

| 命令 | 说明 |
|------|------|
| `rcl pull hot100` | 拉取力扣 Hot 100 官方题单 |
| `rcl pull interview150` | 拉取面试经典 150 题 |
| `rcl pull <slug>` | 拉取任意力扣学习计划 |
| `rcl create <名称>` | 创建本地题单 |
| `rcl create dp -p "70,198,213"` | 创建题单并指定题目 |
| `rcl import <URL>` | 从力扣讨论帖 URL 导入题单 |
| `rcl delete <名称>` | 删除题单 |
| `rcl ls` | 列出所有题单 |
| `rcl use <名称>` | 激活题单 |
| `rcl show [名称]` | 查看题单内容与当前进度 |
| `rcl next` | 切换到题单下一题 |
| `rcl prev` | 切换到题单上一题 |
| `rcl add <名称> <题号...>` | 向题单添加题目 |
| `rcl remove <名称> <题号...>` | 从题单移除题目 |

### 支持的官方题单别名

| 别名 | 力扣学习计划 |
|------|-------------|
| `hot100` / `hot-100` / `top100` | LeetCode Hot 100 |
| `interview150` / `interview-150` | 面试经典 150 题 |
| `leetcode75` / `75` | LeetCode 75 |
| `sql50` | SQL 经典 50 题 |
| `dp` / `动态规划` | 动态规划入门 |
| `binary-search` / `二分` | 二分查找 |

也可以直接传力扣 studyplan slug，例如 `rcl pull top-100-liked`。

### 工作区结构

```
my-leetcode/
├── rcleetcode.yaml              # 配置文件
├── lists/                       # 题单（YAML 文件）
│   ├── top-100-liked.yaml
│   └── top-interview-150.yaml
└── cpp/                         # 按语言分目录（默认 C++，可选 Go）
    ├── 0001.two-sum/
    │   ├── solution.cpp         # 代码模板
    │   ├── testcases.txt        # 测试用例
    │   └── question.md          # 题目描述
    └── 0049.group-anagrams/
        └── ...
```

### 配置文件

`rcleetcode.yaml`：

```yaml
author: ""
language: zh            # 题目描述语言

leetcode:
  site: cn              # cn 或 us

code:
  lang: cpp             # 默认编程语言（cpp / go / python3 / java / rust ...）
  out_dir: "{{lang}}"

editor:
  command: ""           # 编辑器命令（vim / code / ...）
```

### 认证方式

优先级从高到低：

1. 环境变量 `LEETCODE_SESSION` + `LEETCODE_CSRFTOKEN`
2. 配置文件 `~/.config/rcleetcode/auth.yaml`
3. 自动从浏览器提取（Chrome / Firefox / Edge / Brave 等）

### 技术栈

- **语言**: Rust
- **CLI**: clap (derive)
- **HTTP**: reqwest + tokio
- **浏览器 Cookie**: rookie
- **配置**: serde + serde_yaml

---

## English

**rcl** is a Rust-based command-line tool for practicing LeetCode problems. It supports fetching problems, generating code templates, testing/submitting solutions, and **problem list management** (pull official lists like Hot 100, navigate between problems with next/prev).

### Installation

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

# Or clone and install locally
git clone https://github.com/yxrxy/rcleetcode.git
cd rcleetcode
cargo install --path .
```

### Quick Start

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
rcl next          # continue, auto-jumps across sections
rcl prev          # go back
```

### Commands

| Command | Description |
|---------|-------------|
| `rcl init` | Initialize workspace, generate `rcleetcode.yaml` |
| `rcl auth login` | Login (auto-extracts cookies from browser by default) |
| `rcl auth login --manual` | Manual cookie input |
| `rcl auth whoami` | Show current user |
| `rcl auth logout` | Clear credentials |
| `rcl cache update` | Fetch and cache all problem metadata |
| `rcl cache clear` | Clear cache |
| `rcl pick <id>` | Fetch problem, generate code template (numeric ID / slug / `today` / `last`) |
| `rcl pick 1 -l go` | Pick with specific language |
| `rcl info <id>` | View problem details in terminal |
| `rcl test [id]` | Run code against LeetCode test cases (default: `last`) |
| `rcl submit [id]` | Submit solution (default: `last`) |
| `rcl open <id>` | Open problem in browser |
| `rcl edit <id>` | Open solution file in editor |

**Problem List Management:**

| Command | Description |
|---------|-------------|
| `rcl pull hot100` | Pull LeetCode Hot 100 |
| `rcl pull interview150` | Pull Top Interview 150 |
| `rcl pull <slug>` | Pull any LeetCode study plan |
| `rcl create <name>` | Create a local problem list |
| `rcl create dp -p "70,198,213"` | Create with specific problem IDs |
| `rcl import <URL>` | Import from a LeetCode discussion post URL |
| `rcl delete <name>` | Delete a problem list |
| `rcl ls` | List all problem lists |
| `rcl use <name>` | Activate a problem list |
| `rcl show [name]` | Show list contents and current progress |
| `rcl next` | Navigate to next problem in active list |
| `rcl prev` | Navigate to previous problem |
| `rcl add <name> <ids...>` | Add problems to a list |
| `rcl remove <name> <ids...>` | Remove problems from a list |

### Supported Study Plan Aliases

| Alias | LeetCode Study Plan |
|-------|-------------------|
| `hot100` / `hot-100` / `top100` | LeetCode Hot 100 |
| `interview150` / `interview-150` | Top Interview 150 |
| `leetcode75` / `75` | LeetCode 75 |
| `sql50` | Top SQL 50 |
| `dp` | Dynamic Programming |
| `binary-search` | Binary Search |

You can also pass any LeetCode studyplan slug directly, e.g., `rcl pull top-100-liked`.

### Workspace Structure

```
my-leetcode/
├── rcleetcode.yaml              # Configuration
├── lists/                       # Problem lists (YAML files)
│   ├── top-100-liked.yaml
│   └── top-interview-150.yaml
└── cpp/                         # Solutions by language (default: C++, optional: Go)
    ├── 0001.two-sum/
    │   ├── solution.cpp         # Code template
    │   ├── testcases.txt        # Test cases
    │   └── question.md          # Problem description
    └── 0049.group-anagrams/
        └── ...
```

### Configuration

`rcleetcode.yaml`:

```yaml
author: ""
language: zh            # Problem description language

leetcode:
  site: cn              # cn or us

code:
  lang: cpp             # Default language (cpp / go / python3 / java / rust ...)
  out_dir: "{{lang}}"

editor:
  command: ""           # Editor command (vim / code / ...)
```

### Authentication

Priority (high to low):

1. Environment variables `LEETCODE_SESSION` + `LEETCODE_CSRFTOKEN`
2. Config file `~/.config/rcleetcode/auth.yaml`
3. Auto-extract from browser (Chrome / Firefox / Edge / Brave, etc.)

### Tech Stack

- **Language**: Rust
- **CLI**: clap (derive)
- **HTTP**: reqwest + tokio
- **Browser Cookies**: rookie
- **Config**: serde + serde_yaml

## License

MIT
