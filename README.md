# Claude Code Usage Widget

A lightweight macOS menu bar widget that shows your Claude Code usage limits at a glance.

Click the menu bar icon to see your current usage across all rate limit buckets — with color-coded progress bars and reset countdowns.

## Features

- **Menu bar widget** — lives in your macOS menu bar, click to open
- **Three usage buckets** — current session (5h), all models (7-day), and Sonnet-only (7-day)
- **Color-coded bars** — blue for normal, orange at 75%+, red at 90%+
- **Reset countdowns** — shows when each limit resets
- **Auto-refresh** — fetches fresh data every time the panel opens
- **Light/dark mode** — follows your macOS system appearance
- **Minimal footprint** — native app, no Electron, no background polling

## Prerequisites

- **macOS** (menu bar + NSPanel are macOS-only)
- **Google Chrome** with an active [claude.ai](https://claude.ai) session
- **Rust** toolchain ([rustup.rs](https://rustup.rs))
- **Node.js** 18+ and npm

## How It Works

The widget reads your `claude.ai` session cookies from Chrome's local cookie database (read-only, via a temp copy) and queries the Claude usage API. No credentials are stored, transmitted to third parties, or leave your machine.

**What it accesses:**

| Resource | Why | How |
|---|---|---|
| Chrome cookies DB | Read `claude.ai` session cookies | Copies to temp file, reads, deletes temp file |
| macOS Keychain | Decrypt Chrome's cookie encryption key | `security find-generic-password` (may prompt once) |
| `claude.ai/api/…/usage` | Fetch your usage data | Authenticated with your existing session |

**What it does NOT do:**

- Store or cache any credentials
- Send data anywhere except `claude.ai`
- Run in the background or poll on a timer
- Modify any Chrome data

## Install

```bash
git clone https://github.com/tanaynaik/claude-code-usage-widget.git
cd claude-code-usage-widget
npm install
npm run tauri:build
```

The built app will be at:

```
src-tauri/target/release/bundle/macos/Claude Code Usage.app
```

Copy it to `/Applications` (or wherever you like) and launch it.

### Development

```bash
npm run tauri:dev
```

This starts Vite's dev server and the Tauri app in development mode with hot reloading.

## Usage

1. Launch the app — a small icon appears in your menu bar
2. Click the icon to see your usage
3. The panel auto-hides when you click elsewhere
4. If you see an error, make sure you're logged into [claude.ai](https://claude.ai) in Chrome

## Troubleshooting

**"No sessionKey cookie found"**
Log into [claude.ai](https://claude.ai) in Google Chrome and try again.

**"Chrome cookies database not found"**
Make sure Google Chrome is installed at the default location.

**"Could not read Chrome Safe Storage from Keychain"**
The app needs Keychain access to decrypt Chrome cookies. You may need to allow this in System Settings > Privacy & Security.

**"Cloudflare blocked the request"**
Wait a moment and click Retry. This occasionally happens with rapid requests.

**Panel doesn't appear**
Make sure the app has accessibility permissions if prompted. Try quitting and relaunching.

## Tech Stack

- [Tauri v2](https://tauri.app) — native app shell
- [tauri-nspanel](https://github.com/ahkohd/tauri-nspanel) — macOS NSPanel for menu bar behavior
- Vanilla HTML/CSS/JS frontend
- Rust backend for cookie extraction and API calls

## License

MIT
