# mteam-cli

一个使用 Rust 编写的轻量级 M-Team PT 命令行工具（二进制名 `mteam`），支持遵循 XDG 规范的 API Key 配置、种子搜索、种子详情与文件列表查看，以及 `.torrent` 种子文件下载。

## 特性

- **XDG 规范配置**：明文 TOML 存储在 `$XDG_CONFIG_HOME/mteam-cli/config.toml`（回退 `~/.config/mteam-cli/config.toml`），Unix 下自动设置 `0700`/`0600` 权限，支持环境变量与命令行参数覆盖。
- **种子搜索**：支持关键词、分区模式、分类、促销筛选、排序、分页，提供终端表格与 `--json` 输出。
- **种子详情**：查看标题、副标题、大小、做种/下载/完成数、促销状态、IMDb/豆瓣信息、清理后的简介，支持 `--files` 查看文件列表与 `--raw`/`--json` 输出。
- **种子下载**：支持单个或批量 ID 下载 `.torrent` 文件，或使用 `--url-only` 仅输出临时下载链接以便对接下载器。
- **零 OpenSSL 依赖**：基于 `rustls`，Linux 发行版提供 musl 静态二进制包。

## 安装

### 一键安装脚本（Linux / macOS）

```bash
curl -fsSL https://raw.githubusercontent.com/TnZzZHlp/mteam-cli/main/install.sh | bash
```

自定义安装目录或指定版本：

```bash
MTEAM_VERSION=v1.0.0 INSTALL_DIR="$HOME/.local/bin" \
  curl -fsSL https://raw.githubusercontent.com/TnZzZHlp/mteam-cli/main/install.sh | bash
```

### 从源码编译（需要 Rust 1.85+）

```bash
cargo install --git https://github.com/TnZzZHlp/mteam-cli --tag v1.0.0
```

或在仓库根目录执行：

```bash
cargo build --release
# 生成二进制位于 target/release/mteam
```

## 快速开始

### 1. 配置 API Key

在 M-Team 网页端 **控制台 -> 实验室 -> 存取令牌** 创建 API Key，然后执行：

```bash
# 交互式输入（推荐，避免密钥留在 shell 历史中）
mteam config set-key

# 或直接传入
mteam config set-key <YOUR_API_KEY>

# 可选：自定义 API 地址（默认 https://api.m-team.cc/api）和默认下载目录
mteam config set-url https://api.m-team.cc/api
mteam config set-download-dir ~/Downloads

# 查看当前配置（API Key 会脱敏展示）
mteam config show
```

配置优先级：**命令行参数** (`--api-key`, `--base-url`) > **环境变量** (`MTEAM_API_KEY`, `MTEAM_BASE_URL`) > **配置文件** > **默认值**。

### 2. 搜索种子

```bash
# 基础搜索
mteam search "Dune"

# 按分区、促销、做种数排序并限制条数
mteam search "4K" --mode movie --discount FREE --sort SEEDERS -n 10

# 输出 JSON（适合脚本与 AI Agent 处理）
mteam search "HDR" --json
```

支持的 `--mode`：`normal`、`adult`、`movie`、`tvshow`、`music`、`anime`、`waterfall`、`rss`、`rankings`、`all`。  
支持的 `--discount`：`NORMAL`、`PERCENT_70`、`PERCENT_50`、`FREE`、`_2X_FREE`、`_2X`、`_2X_PERCENT_50`。  
支持的 `--sort`：`CREATED_DATE`、`SIZE`、`SEEDERS`、`LEECHERS`、`TIMES_COMPLETED`、`NAME`（配合 `--asc` 升序）。

### 3. 查看种子详情

```bash
# 查看详情
mteam detail 123456

# 同时查看种子内文件列表
mteam detail 123456 --files

# 保留原始 BBCode 简介或输出 JSON
mteam detail 123456 --raw
mteam detail 123456 --files --json
```

### 4. 下载种子

```bash
# 下载单个或多个种子到默认下载目录
mteam download 123456
mteam download 123456 789012 -o ./torrents

# 单种子指定保存文件名
mteam download 123456 -o ./movie.torrent

# 仅获取临时下载链接（不落盘）
mteam download 123456 --url-only
```

## Agent Skill

仓库内置了面向 AI Coding Agent 的 Skill 文档：[skills/mteam-cli/SKILL.md](skills/mteam-cli/SKILL.md)，包含命令速查、JSON 输出用法及安全规范。

可将 `skills/mteam-cli` 复制或软链到你的 Agent skills 目录（例如 `~/.agents/skills/mteam-cli`），让 Agent 直接使用 `mteam` 进行搜索、查详情和下载。

## 开发与测试

```bash
cargo test
cargo clippy -- -D warnings
```
