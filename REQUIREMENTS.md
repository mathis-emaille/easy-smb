# Product Requirements Document (PRD)
## Roaming SMB Manager
### Intelligent SMB Drive Mapping for Windows

## 1. Executive Summary

**Roaming SMB Manager** is a Windows desktop application that automatically manages SMB mapped drives based on the current network context. Its purpose is to prevent Windows File Explorer from hanging, freezing, or becoming slow when configured SMB shares are no longer reachable because the device has moved to another network.

The application will detect network changes in real time, determine which SMB shares should be available, map them when appropriate, and unmap them when they are no longer relevant or reachable. The product must work without requiring a reboot, user logoff, or manual intervention during network transitions.

This project is intended to be open source and designed as a reliable MVP for technical users on Windows laptops and workstations.

---

## 2. Product Vision

The product is **not** an SMB client implementation. It is an **intelligent orchestrator for Windows SMB drive mappings**.

It must:

- run in the logged-in user session
- monitor network changes continuously
- determine which shares should be active
- map and unmap SMB drives automatically
- avoid stale network mappings that degrade Explorer performance
- provide a modern desktop UI for configuration and diagnostics
- store secrets securely using native Windows mechanisms
- expose logs and explainable decision-making

The app should make SMB drive behavior predictable and reliable across changing network environments such as home, office, VPN, hotspot, and offline use.

---

## 3. Problem Statement

Windows File Explorer often becomes slow or unstable when persistent or manually added network drives point to SMB servers that are no longer reachable. This commonly affects laptops that move between multiple networks.

Typical symptoms include:

- File Explorer loading indefinitely
- freezes when opening "This PC"
- delays when browsing the sidebar
- stalled context menus or save/open dialogs
- repeated attempts to reconnect dead SMB shares

Native Windows behavior is insufficient for this use case because it does not intelligently adapt mapped drives to changing network context. Users are left with brittle scripts, manual reconnect/disconnect steps, or unreliable workarounds.

---

## 4. Goals

### 4.1 Product Goals

- eliminate or greatly reduce Explorer freezes caused by unreachable SMB mappings
- automatically adapt mapped drives to the current network
- provide a clean, modern, user-friendly interface
- make SMB drive behavior observable and understandable
- ship an open-source MVP that is actually usable

### 4.2 Technical Goals

- support runtime network changes without reboot or logoff
- perform mapping operations in the correct user session context
- use native Windows APIs for mapping and credential storage
- avoid depending on PowerShell scripts at runtime
- provide robust diagnostics and logging
- ensure secrets are never stored in plaintext config files

---

## 5. Non-Goals

The MVP will **not**:

- implement the SMB protocol itself
- replace Windows File Explorer
- support macOS or Linux
- provide enterprise fleet management features
- support every network filesystem type in V1
- include cloud sync or remote account systems
- include a plugin marketplace or extension framework

---

## 6. Target Users

### Primary Users

- developers
- sysadmins
- advanced Windows users
- laptop users who move across multiple networks
- users with NAS devices or internal SMB servers

### Secondary Users

- small technical teams
- home lab users
- consultants working across office, home, and VPN environments

---

## 7. Core Use Cases

### Primary Use Cases

1. On login, the app detects the current network and maps only the relevant SMB drives.
2. When leaving a known network, the app unmaps SMB drives that are no longer valid.
3. When reconnecting to a known network, the app remaps the correct drives automatically.
4. When enabling a VPN, the app activates VPN-specific SMB shares.
5. When waking from sleep, the app resynchronizes mapping state.
6. When credentials fail, the app surfaces the issue clearly without retrying aggressively forever.
7. The user can inspect why a share is or is not mapped.

### Advanced Use Cases

1. One SMB share is active on home Wi-Fi but not on public networks.
2. A different set of drives appears only when a specific VPN is active.
3. Two network profiles may target different credentials for different environments.
4. A share may be configured as manual or on-demand rather than automatic.
5. Existing Windows mapped drives can be imported or migrated into app-managed configuration.

---

## 8. Functional Scope

## 8.1 MVP Scope

The MVP must include:

- SMB share management
- network profile management
- share-to-profile association rules
- real-time network change detection
- automatic map/unmap engine
- secure credential handling
- diagnostics and logs
- modern desktop UI
- tray integration
- config export/import
- honest manual test documentation

## 8.2 Post-MVP Scope

Nice-to-have features for future versions:

- WebDAV/NFS support
- lazy mount on first access
- full CLI
- richer diagnostics bundle
- signed auto-update
- team/shared config support
- policy-based enterprise deployment

---

## 9. Functional Requirements

## 9.1 Share Management

The application must allow users to create, edit, remove, enable, and disable SMB share definitions.

Each share must support at least the following fields:

- unique internal ID
- display name
- UNC path (example: `\\server\share`)
- drive letter
- enabled/disabled flag
- mount mode
- persistence mode
- credential mode
- optional notes
- optional icon path or label

### Mount Modes

- **Automatic**: map/unmap automatically according to network context
- **Manual**: only map/unmap when manually triggered
- **On-demand**: optional for MVP if feasible; may be deferred

### Persistence Modes

- **App-managed temporary mapping** (default)
- **Windows persistent mapping** (optional advanced setting)

The default behavior must favor app-managed temporary mappings so the app controls the actual presence of drives.

---

## 9.2 Network Profile Management

The application must allow users to create, edit, remove, enable, and disable network profiles.

A profile represents a network context in which one or more SMB shares should be active.

Each profile may match using one or more signals, such as:

- Windows network name
- Windows network GUID if available
- interface alias or name
- interface type
- DNS suffix
- gateway IP
- local IP range/subnet
- VPN presence
- reachability of one or more probe hosts

Profiles must be understandable and practical. The UI should avoid overcomplication while still allowing deterministic behavior.

---

## 9.3 Share/Profile Association Rules

The application must support mapping rules that associate shares with one or more profiles.

Each rule must support:

- share reference
- profile reference
- rule priority or evaluation order
- action policy
- optional override behavior

Default behavior when no profile matches must be configurable, for example:

- keep unmapped
- keep current state
- treat as mismatch and unmap

---

## 9.4 Real-Time Network Monitoring

The application must detect changes in network state without requiring restart.

It must react to:

- app startup
- user logon
- network connectivity changes
- Wi-Fi to Ethernet transitions
- one network to another network transitions
- VPN enable/disable events where detectable
- resume from sleep/hibernate

The implementation must debounce noisy transitions and avoid repeated rapid map/unmap loops.

---

## 9.5 Intelligent Mapping Engine

The mapping engine is the heart of the product.

It must:

- compute desired state from configuration + current network context
- inspect actual system state
- determine required actions
- serialize or carefully coordinate mapping operations
- avoid race conditions
- detect and handle errors
- log reasons for all important decisions

The engine must not blindly retry forever. It must include:

- bounded reachability checks
- retry backoff
- transition logging
- conflict detection
- state reconciliation after failure

---

## 9.6 Secure Credential Handling

The application must support:

- using current Windows identity
- using custom username/password per share
- secure credential storage via Windows Credential Manager
- editing and removing credentials
- associating shares with credential references

Passwords and secret material must **never** be stored in:

- SQLite database
- JSON export
- plaintext config files
- logs
- diagnostics bundle

Only non-secret references and metadata may be stored in app persistence.

---

## 9.7 Diagnostics and Observability

The application must provide visibility into:

- current detected network context
- matched network profile
- desired mapping state per share
- actual mapping state per share
- last action taken
- last error per share
- recent event log entries

The application must also allow export of a diagnostics bundle that excludes secrets.

---

## 9.8 Import / Export

### Configuration Export

The app must export a share/profile/rule configuration to JSON without secret material.

### Configuration Import

The app must import such JSON and reconstruct the app configuration.

### Migration Support

If feasible in MVP, the app should detect existing mapped drives and offer to import them into managed configuration. If not implemented, manual migration steps must be documented.

---

## 10. State Machine Requirements

Each share must be governed by an explicit internal state machine, or an equivalent design with equally strong guarantees.

Recommended states:

- `Disabled`
- `Idle`
- `ProfileMismatch`
- `HostUnreachable`
- `PendingBackoff`
- `Authenticating`
- `Mapped`
- `Degraded`
- `AuthFailed`
- `Conflict`
- `Suspended`

The engine must:

- compute desired state
- compare desired state to actual state
- perform safe transitions
- log each important transition with rationale

Example transitions:

- `Idle -> Authenticating -> Mapped`
- `Mapped -> HostUnreachable -> PendingBackoff`
- `PendingBackoff -> Idle`
- `Authenticating -> AuthFailed`
- `Mapped -> Conflict`
- `Mapped -> ProfileMismatch -> Unmap`

The state model must be testable and not buried in ad hoc UI logic.

---

## 11. Persistence Model

## 11.1 SQLite Responsibilities

SQLite must store:

- application configuration
- shares
- network profiles
- association rules
- non-secret credential metadata/reference
- runtime state cache
- logs/event history
- schema version and migrations

## 11.2 Windows Credential Manager Responsibilities

Windows Credential Manager must store:

- usernames/passwords or secret material required for SMB authentication

## 11.3 Export Format

A JSON export format must be provided for:

- shares
- profiles
- rule associations
- settings
- non-secret credential references

Exports must be human-readable and versioned.

---

## 12. Architecture Requirements

## 12.1 Overall Architecture

The application should be composed of at least these logical parts:

1. **User-session agent**
2. **Desktop UI**
3. **Persistence layer**
4. **Windows integration layer**
5. **Diagnostics/logging layer**

## 12.2 User-Session Agent

The core mapping engine must run in the normal logged-in user session.

Responsibilities:

- network event subscription
- current network context reconstruction
- desired-state computation
- actual-state inspection
- map/unmap execution
- retry and backoff handling
- diagnostics event emission

This must not be implemented as a system service that owns drive mappings.

## 12.3 Desktop UI

Responsibilities:

- configuration management
- live state display
- log viewing
- diagnostics export
- manual actions
- onboarding/import/migration flow

## 12.4 Persistence Layer

Responsibilities:

- SQLite access
- schema migrations
- config loading/saving
- runtime state cache
- log persistence

## 12.5 Windows Integration Layer

Responsibilities:

- network change detection
- SMB mapping/unmapping
- actual mapping enumeration
- credential manager access
- autostart integration
- tray integration
- notifications

---

## 13. Technical Stack

## 13.1 Backend

- **Rust** (stable)
- `windows` / `windows-rs` for Win32 and COM bindings
- `tokio` for async orchestration where appropriate
- `serde` for serialization
- `rusqlite` or equivalent SQLite integration
- `tracing` + `tracing-subscriber` for structured logs
- `thiserror` / `anyhow` for error handling

## 13.2 Desktop UI

- **Tauri 2**
- **React**
- **TypeScript**
- **Vite**
- modern component library such as shadcn/ui or equivalent
- tray icon support
- optional dark mode support

## 13.3 Windows APIs

The implementation should use native Windows mechanisms where possible, including:

- Network List Manager or equivalent connectivity APIs
- `WNetAddConnection2`
- `WNetCancelConnection2`
- Windows Credential Manager
- user-session autostart mechanisms
- tray and notification integration

---

## 14. Recommended Repository Structure

```text
/apps/desktop
/crates/core
/crates/win_integration
/crates/store
/crates/model
/crates/diagnostics
/docs
/scripts