<div align="center">
  <img src=".github/assets/logo.png" alt="AppleBlox" width="220">

  # AppleBlox

  ### Your Roblox setup. Your way.

  A macOS launcher for customizing, managing, and launching Roblox—with a Rust-powered desktop backend in the works.

  <p>
    <a href="https://github.com/AppleBlox/appleblox/releases/latest"><strong>Download</strong></a>
    ·
    <a href="https://docs.appleblox.com"><strong>Documentation</strong></a>
    ·
    <a href="https://discord.gg/MWHgn8VNZT"><strong>Discord</strong></a>
  </p>

  [![Build status](https://img.shields.io/github/actions/workflow/status/AppleBlox/appleblox/build.yml?color=%23F43F5E)](https://github.com/AppleBlox/appleblox/actions)
  [![Downloads](https://img.shields.io/github/downloads/AppleBlox/appleblox/total?color=%23F43F5E)](https://github.com/AppleBlox/appleblox/releases)
  [![License](https://img.shields.io/github/license/AppleBlox/appleblox?color=%23F43F5E)](LICENSE)
  [![Discord](https://img.shields.io/discord/1263512148450082837?logo=discord&logoColor=white&label=Discord&color=4d3dff)](https://discord.gg/MWHgn8VNZT)
</div>

---

AppleBlox is a macOS Roblox launcher inspired by [Bloxstrap](https://github.com/pizzaboxer/bloxstrap). It brings client customization, launch tools, and quality-of-life features into one place.

> **Project status:** AppleBlox is actively migrating from NeutralinoJS to Tauri 2 and Rust. The current app still relies on Neutralino APIs and native sidecars for parts of its functionality, so the Tauri backend is a work in progress—not yet a full feature-parity replacement.

## What you can do

| Customize | Launch | Connect |
| --- | --- | --- |
| Manage FastFlags and presets | Launch Roblox through AppleBlox | Show game activity with Discord Rich Presence |
| Install and manage client mods | Run multiple Roblox instances | Choose preferred regions when joining supported servers |
| Change supported fonts, icons, and client assets | Keep mod backups for restore | Review recent game and server activity |

Feature availability can depend on the Roblox client version and the integration involved. Visit the [AppleBlox documentation](https://docs.appleblox.com) for setup steps and current details.

### A closer look

- **FastFlags:** organize and apply Roblox client configuration from AppleBlox.
- **Mods:** install file-based replacements for supported Roblox resources; AppleBlox maintains backups to support restoring the original files.
- **Client appearance:** customize supported assets, fonts, and icon colors.
- **Multi-instance:** manage launching more than one Roblox client.
- **Discord Rich Presence:** share supported Roblox activity through Discord.
- **Region selection:** prioritize supported server regions when joining. This feature uses the RoValra service and sends the server metadata needed for its region information.

## Download

- **Stable release:** [Download the latest release](https://github.com/AppleBlox/appleblox/releases/latest)
- **Development build:** [Browse nightly builds](https://nightly.link/AppleBlox/appleblox/workflows/build/dev?preview)
- **Guides and feature documentation:** [docs.appleblox.com](https://docs.appleblox.com)
- **Help and community:** [Join the AppleBlox Discord](https://discord.gg/MWHgn8VNZT)

## Development

AppleBlox targets macOS. Its frontend is built with Svelte and Vite. The Tauri migration adds a Rust desktop shell and a compatibility bridge while existing Neutralino functionality is ported incrementally.

### Prerequisites

- macOS
- [Bun](https://bun.sh/)
- [Rust stable](https://www.rust-lang.org/tools/install) and Cargo (the Rust shell declares a minimum Rust version of 1.77)
- Xcode Command Line Tools

### Set up

```sh
git clone https://github.com/AppleBlox/appleblox.git
cd appleblox
bun install
```

### Tauri and Rust migration

```sh
bun run tauri:dev       # Run the Tauri app with Vite's development server
bun run tauri:build     # Build the Tauri desktop app
bun run vite:build      # Build the Svelte frontend only
```

The Tauri shell and bridge are still being developed. Some Neutralino filesystem, process, event, and platform integrations have not yet been replaced; do not assume the Tauri build currently provides complete feature parity with the existing launcher.

### Existing Neutralino workflow

The current legacy development and packaging scripts remain in the repository during migration:

```sh
bun run dev             # Start the Neutralino development environment
bun run build           # Build Neutralino application packages
bun run release         # Build and create PKG installers
```

### Tests

Run the unit tests with:

```sh
bun test
```

Tests use isolated data directories and mock Neutralino APIs where appropriate. See `tests/` and the relevant `*.test.ts` files for the existing test setup.

## Under the hood

```text
Svelte UI
   │
   ├── Current launcher path ── Neutralino APIs + macOS sidecars
   │
   └── Migration path ───────── Tauri 2 webview + Rust commands
                                  (feature parity in progress)
```

- `frontend/` — Svelte interface, pages, and components
- `frontend/src/windows/main/ts/roblox/` — Roblox integration, launch flow, mods, and FastFlags
- `frontend/src/compat/` — Transitional frontend compatibility bridge
- `src-tauri/` — Tauri configuration and Rust application shell
- `scripts/build/` — Existing build orchestration and packaging
- `scripts/build/sidecar/` — macOS Objective-C, Swift, and shell utilities used by existing integrations

## Contributing

Contributions, bug reports, and thoughtful feature ideas are welcome. For larger changes, please open an issue first so the approach can be discussed. You can also ask questions in the [Discord community](https://discord.gg/MWHgn8VNZT).

## Credits

- Inspired by [Bloxstrap](https://github.com/pizzaboxer/bloxstrap)
- Icons by [Lucide](https://lucide.dev/) and Icons8
- Logo by @typeofnull
- Thanks to the AppleBlox contributors and community

AppleBlox is licensed under [GPL-3.0-only](LICENSE).
