---
name: mteam-cli
description: Use the mteam CLI to configure M-Team PT API access, search torrents, inspect torrent details and file lists, and download .torrent files or obtain download URLs. Use when a user asks to search, inspect, or download torrents from M-Team.
---

# mteam-cli

`mteam` is a command-line client for the M-Team PT API.

## Prerequisites

1. Verify `mteam` is installed:
   ```bash
   command -v mteam && mteam --version
   ```
   If not installed, install via:
   ```bash
   curl -fsSL https://raw.githubusercontent.com/TnZzZHlp/mteam-cli/main/install.sh | bash
   ```
2. Verify configuration (never print or expose the raw API key):
   ```bash
   mteam config show
   ```
   Configuration follows XDG Base Directory Specification (`$XDG_CONFIG_HOME/mteam-cli/config.toml` or `~/.config/mteam-cli/config.toml`).
   Environment variables `MTEAM_API_KEY` and `MTEAM_BASE_URL` override the config file; CLI flags `--api-key` and `--base-url` take highest priority.

   If `api_key` is not configured, ask the user to run `mteam config set-key` (interactive prompt) or set `MTEAM_API_KEY` themselves.

## Core Commands

### 1. Search Torrents

Always prefer `--json` when processing results programmatically.

```bash
mteam search "关键词" [OPTIONS]
```

Key options:
- `-m, --mode <MODE>`: `normal` (default), `adult`, `movie`, `tvshow`, `music`, `anime`, `waterfall`, `rss`, `rankings`, `all`
- `-c, --category <ID>`: filter by category ID (repeatable)
- `-d, --discount <DISCOUNT>`: `NORMAL`, `PERCENT_70`, `PERCENT_50`, `FREE`, `_2X_FREE`, `_2X`, `_2X_PERCENT_50`
- `--sort <FIELD>`: `CREATED_DATE`, `SIZE`, `SEEDERS`, `LEECHERS`, `TIMES_COMPLETED`, `NAME`
- `--asc`: sort ascending (default is descending)
- `-p, --page <N>`: page number (default `1`)
- `-n, --page-size <N>`: items per page (`1..=200`, default `20`)
- `--json`: emit structured JSON

Example:
```bash
mteam search "4K" --mode movie --discount FREE --sort SEEDERS -n 10 --json
```

### 2. Inspect Torrent Detail

```bash
mteam detail <ID> [--files] [--raw] [--json]
```

- `--files`: also fetch and include the torrent file list (`/torrent/files`)
- `--raw`: keep raw BBCode description instead of stripping tags
- `--json`: emit JSON output

Example:
```bash
mteam detail 123456 --files --json
```

### 3. Download Torrent or Get Download URL

```bash
mteam download <ID> [ID...] [-o <PATH>] [--url-only]
```

- Default: calls `/torrent/genDlToken`, downloads `.torrent` file(s) into `download_dir` (or current directory `.`).
- `-o, --output <PATH>`: target directory (or explicit `.torrent` file path when downloading a single ID).
- `--url-only`: print only the temporary download URL without writing `.torrent` files (useful for passing to qBittorrent / Transmission / aria2).

Examples:
```bash
# Save to a specific directory
mteam download 123456 789012 -o ./torrents

# Get temporary download link only
mteam download 123456 --url-only
```

### 4. Configuration Commands

```bash
mteam config show
mteam config set-key            # interactive prompt (recommended)
mteam config set-url <BASE_URL> # default: https://api.m-team.cc/api
mteam config set-download-dir <DIR>
```

## Recommended Agent Workflow

1. Run `mteam search <query> --json` (add `--mode`, `--discount`, `--sort` as needed) to find candidate torrent IDs.
2. Summarize top candidates (ID, title, size, seeders, discount) or inspect a specific item with `mteam detail <ID> --files --json`.
3. Only after confirming the target ID (or when the user explicitly requests downloading), run `mteam download <ID>` or `mteam download <ID> --url-only`.

## Safety Notes

- Never log, echo, or paste the user's `api_key` or temporary download URLs containing tokens into public files or commit messages.
- Do not pass `--api-key <key>` on shared command lines unless explicitly required; rely on XDG config or `MTEAM_API_KEY`.
