# EasySMB Architecture

![EasySMB User Interface](screenshot.png)

If you're curious about how EasySMB works under the hood, here's a quick breakdown. It's essentially two main parts bundled together using Tauri: a Rust background service and a React frontend.

## 1. The Rust Backend

The core logic lives in `crates/` and is split into a few different pieces:

### win_integration
This handles all the messy Windows API stuff directly so we don't need to run `.bat` or `.ps1` files.
- **smb.rs**: Hooks into `WNetAddConnection2W` to map and unmap the drives smoothly. It also does a quick TCP ping to port 445 to see if your NAS/server is actually online.
- **nlm.rs**: Uses the Network List Manager to know when you connect to a new Wi-Fi or plug in a cable, so the app knows when to re-check things.

### store
Just a simple SQLite database using `rusqlite` to save your configured shares (names, paths, drive letters).

### core
This is the main brain, inside `orchestrator.rs`.
It runs a continuous background loop in a Tokio thread. Every 15 seconds, it polls the reachability of your shares. If you're on your home network and your NAS is reachable, it maps the drive. If you go to a coffee shop and the NAS is suddenly gone, it unmaps it immediately so Windows File Explorer doesn't try to find it and freeze up.

## 2. Desktop Wrapper (Tauri)

The middleman inside `apps/desktop/src-tauri/src/lib.rs`.
Tauri takes the Rust backend and connects it to the React frontend. It also gives us the system tray icon, meaning you can close the app window but the background checker keeps running silently.

## 3. UI Frontend

A simple React 18 app inside `apps/desktop/src/` built with Vite and styled with Tailwind CSS. It communicates with the Rust backend using Tauri's IPC commands.
