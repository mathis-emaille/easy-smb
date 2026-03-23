# Roaming SMB Manager

A modern Windows desktop application that intelligently manages SMB mapped drives based on network context, preventing Windows File Explorer freezes when NAS or SMB hosts become unreachable on foreign networks.

## Features

- **Dynamic mapping and unmapping**: Automatically manages drives based on network changes.
- **Profile association**: Assign specific network shares to designated Wi-Fi connections or DNS structures.
- **Deep Windows API integration**: Zero dependency system mappings preventing the need for complex PowerShell or batch loops.
- **Secure secret management**: Fully utilises native Windows Credential Manager to protect user secrets.

## Architecture and Stack

- **Backend Core Engine**: Rust `tokio` driven background Orchestrator
- **Desktop Wrapper**: Tauri 2
- **Persistent Storage**: `rusqlite`
- **UI Frontend**: React 18, Vite, Tailwind CSS with `shadcn` aesthetics

For a detailed breakdown of the internal systems, refer to the [Architecture Documentation](docs/ARCHITECTURE.md).

## Setup and Build Process

1. Ensure compliance with prerequisites including `rustc`, `cargo`, and `Node.js`
2. Navigate to the frontend directory: `cd apps/desktop`
3. Install UI dependencies: `npm install`
4. Run locally for development purposes: `npm run tauri dev`
5. Compile for release: `npm run tauri build`

## Configuration

Detailed configuration mechanisms regarding Rules, Shares, and Profiles can be found in `docs/CONFIGURATION.md`.

## Security

We leverage the operating system's native secure vaults. Check `docs/SECURITY.md` for more insight.

## License

MIT
