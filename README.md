# AppleBlox

AppleBlox is a macOS launcher for Roblox, inspired by [Bloxstrap](https://github.com/pizzaboxer/bloxstrap). It brings launcher customization and quality-of-life tools together in one app.

<p align="center">
  <img src=".github/assets/logo.png" alt="AppleBlox logo" width="240">
</p>

[![GitHub Actions Workflow Status](https://img.shields.io/github/actions/workflow/status/AppleBlox/appleblox/build.yml?color=%23F43F5E)](https://github.com/AppleBlox/appleblox/actions)
[![GitHub Downloads](https://img.shields.io/github/downloads/AppleBlox/appleblox/total?color=%23F43F5E)](https://github.com/AppleBlox/appleblox/releases)
[![GitHub License](https://img.shields.io/github/license/AppleBlox/appleblox?color=%23F43F5E)](LICENSE)
[![Discord](https://img.shields.io/discord/1263512148450082837?logo=discord&logoColor=white&label=Discord&color=4d3dff)](https://discord.gg/MWHgn8VNZT)

## Get AppleBlox

- **Stable releases:** [GitHub Releases](https://github.com/AppleBlox/appleblox/releases/latest)
- **Development builds:** [Nightly builds](https://nightly.link/AppleBlox/appleblox/workflows/build/dev?preview)
- **Documentation:** [docs.appleblox.com](https://docs.appleblox.com)
- **Community:** [Join the Discord](https://discord.gg/MWHgn8VNZT)

## Features

AppleBlox provides tools for customizing and managing the Roblox client, including:

- Discord Rich Presence
- FastFlags management
- Client asset, font, and icon customization
- Mods and mod backups
- Multi-instance support
- Region selection when joining supported game servers

See the [documentation](https://docs.appleblox.com) for feature details and usage instructions.

## Development

AppleBlox is a macOS application. The current UI is built with Svelte and Vite. The project is migrating its desktop backend from NeutralinoJS to Tauri 2 and Rust; this migration is not complete, and some native integrations and Neutralino APIs still need to be ported.

### Requirements

- macOS
- [Bun](https://bun.sh/)
- [Rust](https://www.rust-lang.org/tools/install) and Cargo
- Xcode Command Line Tools

### Get started

```sh
git clone https://github.com/AppleBlox/appleblox.git
cd appleblox
bun install
```

### Tauri migration commands

```sh
bun run tauri:dev       # Start the Tauri app with the Vite development server
bun run tauri:build     # Build the Tauri app
bun run vite:build      # Build the frontend only
bun test                # Run unit tests
```

### Legacy Neutralino commands

The existing Neutralino development and packaging workflow remains available during the migration:

```sh
bun run dev             # Start the Neutralino development environment
bun run build           # Build the Neutralino application packages
bun run release         # Build and create PKG installers
```

## Project layout

- `frontend/` — Svelte application and UI
- `frontend/src/windows/main/ts/roblox/` — Roblox integration and launch behavior
- `src-tauri/` — Tauri configuration and Rust application shell
- `scripts/build/` — Existing macOS packaging and sidecar build scripts

## Contributing

Bug reports, pull requests, and ideas are welcome. Please open an issue to discuss larger changes. You can also reach the community on [Discord](https://discord.gg/MWHgn8VNZT).

## Credits

- Logo: @typeofnull
- Inspiration: [Bloxstrap](https://github.com/pizzaboxer/bloxstrap)
- Icons: [Lucide](https://lucide.dev/) and Icons8
- Native sidecars: contributors to the AppleBlox project
