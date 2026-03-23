# EasySMB

![EasySMB User Interface](docs/screenshot.png)

A simple Windows desktop app I built to manage SMB mapped drives. It maps and unmaps your network drives automatically based on whether they're actually reachable, which stops Windows File Explorer from constantly freezing when you take your laptop away from your home or office network.

## Features

- **Auto-mapping & unmapping**: It checks if your host is online and handles the drive mapping automatically in the background.
- **Native Windows integration**: No messy PowerShell scripts or scheduled tasks. It uses direct Windows APIs.
- **Secure passwords**: EasySMB doesn't store your passwords. It just uses the native Windows Credential Manager.

## What's under the hood?

- **Backend**: Rust (running an async Tokio background orchestrator)
- **App framework**: Tauri 2
- **Database**: SQLite (via `rusqlite`)
- **Frontend**: React 18, Vite, and Tailwind CSS

If you want to know more about how it all works, check out the [Architecture Doc](docs/ARCHITECTURE.md).

## Building it yourself

1. Make sure you have `rustc`, `cargo`, and `Node.js` installed.
2. Hop into the frontend directory: `cd apps/desktop`
3. Install the UI dependencies: `npm install`
4. Run locally for testing: `npm run tauri dev`
5. Compile the final `.exe`: `npm run tauri build`

## Configuration & Security

- How shares work: see [docs/CONFIGURATION.md](docs/CONFIGURATION.md).
- How passwords and simple networking work: see [docs/SECURITY.md](docs/SECURITY.md).

## License

MIT - feel free to use and modify it!
