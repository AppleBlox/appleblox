<div align="center">
  <img src=".github/assets/logo.png" alt="AppleBlox" width="220">

  # AppleBlox

  ### Your Roblox setup. Your way.

  A macOS launcher for customizing and managing Roblox. This fork is migrating the desktop backend from NeutralinoJS to Rust and Tauri 2.

  <p>
    <a href="https://github.com/vuminhnhat880-code/appleblox"><strong>This fork</strong></a>
    ·
    <a href="https://github.com/AppleBlox/appleblox/releases/latest"><strong>Upstream downloads</strong></a>
    ·
    <a href="https://docs.appleblox.com"><strong>Documentation</strong></a>
    ·
    <a href="https://discord.gg/MWHgn8VNZT"><strong>Discord</strong></a>
  </p>

  [![Build status](https://img.shields.io/github/actions/workflow/status/vuminhnhat880-code/appleblox/build.yml?branch=rust-migration&color=%23F43F5E)](https://github.com/vuminhnhat880-code/appleblox/actions)
  [![License](https://img.shields.io/github/license/vuminhnhat880-code/appleblox?color=%23F43F5E)](LICENSE)
  [![Discord](https://img.shields.io/discord/1263512148450082837?logo=discord&logoColor=white&label=Discord&color=4d3dff)](https://discord.gg/MWHgn8VNZT)
</div>

---

AppleBlox is a macOS Roblox launcher inspired by [Bloxstrap](https://github.com/pizzaboxer/bloxstrap). It brings client customization, launch tools, and quality-of-life features into one app.

> **Migration status: in progress.** This fork is an experimental Rust/Tauri port, not yet a complete replacement for the existing NeutralinoJS launcher. The Svelte frontend is shared, but some features still depend on Neutralino APIs and macOS sidecars. Do not expect full feature parity from the Tauri app yet.

## What AppleBlox does

| Customize | Launch | Connect |
| --- | --- | --- |
| Manage Roblox FastFlags and presets | Launch Roblox through AppleBlox | Show supported game activity in Discord |
| Install and manage client mods | Run multiple Roblox instances | Track recent game and server activity |
| Customize supported fonts and client assets | Restore original files from backups | Prioritize supported server regions |

Availability can depend on the Roblox client version and the integration involved. See the [AppleBlox documentation](https://docs.appleblox.com) for user guides and feature details.

### Features

- **FastFlags:** manage Roblox client configuration and presets.
- **Mods:** install file-based replacements for supported Roblox resources. AppleBlox backs up original files to support restoration.
- **Client appearance:** customize supported assets, fonts, and icon colors.
- **Multi-instance:** launch and manage more than one Roblox client.
- **Discord Rich Presence:** show supported Roblox activity on Discord.
- **Game history and activity:** review supported recent game and server information.
- **Region selection:** prioritize supported server regions when joining. This uses the RoValra service and sends the server metadata required to look up region information.

## About this fork

The `rust-migration` branch ports desktop functionality to **Rust + Tauri 2** while keeping the existing **Svelte + Vite** interface. A transitional compatibility layer lets existing frontend modules call native Rust commands while the migration proceeds.

### Changes in this fork

- **Tauri desktop shell:** adds a Rust application shell and Tauri configuration alongside the existing NeutralinoJS app.
- **Native process bridge:** runs commands with executable arguments kept separate, supports managed process start/update/termination, and forwards process output and exit events to the frontend.
- **Rust filesystem APIs:** adds text and binary file operations, ranged reads, directory enumeration, copying, removal, file metadata, and filesystem watchers.
- **Platform APIs:** exposes operating-system details, environment values, common system paths, and app metadata through Rust commands.
- **Tauri integrations:** connects native dialogs, clipboard access, and notifications to the Svelte frontend.
- **Local asset mounts:** serves explicitly mounted preview/bootstrapper files over a loopback-only HTTP server, with path traversal checks and restricted CORS origins.
- **Compatibility updates:** routes existing Neutralino-style frontend calls through the Tauri bridge and updates command execution to pass arguments without shell parsing where possible.

These are migration changes, not a claim that every AppleBlox feature has been ported. The existing Roblox UI and integrations are still shared with the legacy launcher.

### Not migrated yet

- Tauri deep-link and URL protocol handling for Roblox launches.
- The bootstrapper and multi-window workflow.
- Process input/output IPC used by some integrations.
- Porting updater orchestration and replacing legacy Objective-C, Swift and shell sidecars.
- Removing the remaining NeutralinoJS APIs and dependencies after equivalent behavior is implemented and tested.

The current stable AppleBlox release is available from the [upstream project](https://github.com/AppleBlox/appleblox/releases). Builds from this fork are experimental.

## Development

AppleBlox targets macOS. The interface uses Svelte and Vite; the migration backend uses Tauri 2 and Rust.

### Requirements

- macOS
- [Bun](https://bun.sh/)
- [Rust stable](https://www.rust-lang.org/tools/install) and Cargo (the Rust crate declares a minimum Rust version of 1.77)
- Xcode Command Line Tools

### Get the source

```sh
git clone https://github.com/vuminhnhat880-code/appleblox.git
cd appleblox
git switch rust-migration
bun install
```

### Run the applications

```sh
bun run dev             # Existing NeutralinoJS development workflow
bun run tauri:dev       # Experimental Tauri app with Vite
bun run vite:dev        # Vite frontend only
```

The Tauri dev command starts the Vite development server and launches the Tauri shell. Some launcher flows still rely on Neutralino-era behavior, so the existing `bun run dev` workflow remains available during the migration.

### Build

```sh
bun run vite:build      # Build the frontend
bun run tauri:build     # Build the experimental Tauri desktop app
bun run build           # Build the existing Neutralino packages
bun run release         # Build the existing packages and installers
```

The legacy build scripts support architecture-specific builds:

```sh
bun run build:arm64
bun run build:x64
bun run build:universal
```

### Test

```sh
bun test
```

Rust backend checks can be run from the repository root:

```sh
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo check --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml
```

Frontend tests use isolated data directories and mock Neutralino APIs where appropriate. Rust tests cover native command execution, filesystem behavior and the local asset server.

## Project layout

```text
frontend/
  src/
    compat/                 Transitional Neutralino-compatible API backed by Tauri
    windows/main/            Main Svelte application and Roblox integrations
    windows/bootstrapper/    Existing bootstrapper interface
src-tauri/
  src/                       Rust commands and local asset server
  capabilities/              Tauri permissions
scripts/
  build/                     Existing build and packaging orchestration
  build/sidecar/             Legacy macOS Objective-C, Swift and shell utilities
```

```text
Svelte interface
   ├── Existing launcher ── NeutralinoJS + macOS sidecars
   └── Migration target ─── Tauri 2 + Rust commands
                            (feature parity in progress)
```

## Contributing

Bug reports, fixes and thoughtful feature ideas are welcome. For larger changes, open an issue before starting so the approach can be discussed. You can also ask questions in the [AppleBlox Discord](https://discord.gg/MWHgn8VNZT).

## Credits

- Inspired by [Bloxstrap](https://github.com/pizzaboxer/bloxstrap)
- Icons by [Lucide](https://lucide.dev/) and Icons8
- Logo by @typeofnull
- Thanks to the AppleBlox contributors and community

AppleBlox is licensed under [GPL-3.0-only](LICENSE).
