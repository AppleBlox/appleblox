<div align="center">
  <img src=".github/assets/logo.png" alt="AppleBlox logo" width="190">

  # AppleBlox

  ### Your Roblox setup. Your way.

  A macOS launcher for customizing and managing Roblox — now being rebuilt with Rust.

  [![Build status](https://img.shields.io/github/actions/workflow/status/vuminhnhat880-code/appleblox/build.yml?branch=rust-migration&style=for-the-badge&color=F43F5E)](https://github.com/vuminhnhat880-code/appleblox/actions)
  [![License](https://img.shields.io/github/license/vuminhnhat880-code/appleblox?style=for-the-badge&color=7C3AED)](LICENSE)
  [![macOS](https://img.shields.io/badge/platform-macOS-111827?style=for-the-badge&logo=apple)](https://www.apple.com/macos/)
  [![Rust + iced](https://img.shields.io/badge/rewrite-Rust%20%2B%20iced-DEA584?style=for-the-badge&logo=rust)](./src-rust/)

  <p>
    <a href="https://github.com/vuminhnhat880-code/appleblox"><strong>This fork</strong></a>
    ·
    <a href="https://github.com/AppleBlox/appleblox/releases/latest"><strong>Upstream downloads</strong></a>
    ·
    <a href="https://docs.appleblox.com"><strong>Documentation</strong></a>
    ·
    <a href="https://discord.gg/MWHgn8VNZT"><strong>Discord</strong></a>
  </p>
</div>

---

> [!IMPORTANT]
> **The full Rust rewrite is in progress.** The iced app is an experimental preview with navigation and basic FastFlag name validation—not feature parity. The existing Svelte/NeutralinoJS launcher remains the feature-complete option while the rewrite continues.

## The project

AppleBlox is a macOS Roblox launcher inspired by [Bloxstrap](https://github.com/pizzaboxer/bloxstrap). The original launcher brings customization, launch tools, and quality-of-life features together in one app. This fork is progressively rebuilding that experience as a native Rust application.

### The original launcher

| Customize | Launch | Connect |
| --- | --- | --- |
| FastFlags and presets | Roblox launch workflows | Discord Rich Presence |
| Supported client mods and assets | Multiple Roblox instances | Recent game and server activity |
| Fonts and client appearance | Restore backed-up resources | Region selection via RoValra |

Availability can depend on the Roblox client version and the integration. See the [AppleBlox documentation](https://docs.appleblox.com) for guides and feature details.

### Rewrite status

| Area | Status |
| --- | --- |
| Native iced window and page navigation | Available in the preview |
| FastFlag allowlist/name validation | Available in the preview |
| Roblox launch and account flows | Not ported |
| FastFlag profiles, presets, and client settings writes | Not ported |
| Mods, integrations, and settings persistence | Not ported |
| App packaging and update workflow | In progress |

The earlier Tauri migration added Rust-backed desktop APIs but kept the Svelte interface. The iced application in [`src-rust/`](src-rust/) is the actual all-Rust UI rewrite.

## Try the Rust preview

### Build a macOS app

From the repository root, run:

```sh
sh scripts/build/build-rust-app.sh
```

The script builds for the Mac architecture you are using and creates:

```text
dist/AppleBlox-Rust-Preview-<architecture>.app
dist/AppleBlox-Rust-Preview-macos-<architecture>.zip
```

The preview is ad-hoc signed for local testing, not notarized by Apple. If macOS blocks an app downloaded from GitHub, use Finder's **Control-click → Open** flow to approve it.

### Run from source

```sh
cargo run --manifest-path src-rust/Cargo.toml
```

To build only the Rust executable:

```sh
cargo build --release --manifest-path src-rust/Cargo.toml
```

## Development

### Requirements

- macOS
- [Rust stable](https://www.rust-lang.org/tools/install) and Cargo (Rust 1.80 or newer for `src-rust/`)
- [Bun](https://bun.sh/) for the existing launcher
- Xcode Command Line Tools

### Get the source

```sh
git clone https://github.com/vuminhnhat880-code/appleblox.git
cd appleblox
git switch rust-migration
```

### Run each app

```sh
cargo run --manifest-path src-rust/Cargo.toml  # Rust + iced preview
bun install
bun run dev                                    # Existing NeutralinoJS launcher
bun run tauri:dev                              # Experimental Tauri/Svelte migration
```

### Test

```sh
cargo fmt --manifest-path src-rust/Cargo.toml -- --check
cargo test --manifest-path src-rust/Cargo.toml
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo test --manifest-path src-tauri/Cargo.toml
bun test
```

### Existing launcher builds

These commands build the current NeutralinoJS application, not the iced rewrite:

```sh
bun run build
bun run release
```

The legacy scripts also support `build:arm64`, `build:x64`, and `build:universal`.

## Repository map

```text
src-rust/          New all-Rust iced application
src-tauri/         Transitional Rust/Tauri backend
frontend/          Existing Svelte launcher and bootstrapper
scripts/build/     Existing packaging tools and Rust preview bundler
```

## Privacy

AppleBlox does not collect personal data. When Region Selection is used, server metadata needed for region lookups is sent to the [RoValra service](https://www.rovalra.com/). No personal data is required for that lookup.

## Screenshots

These show the **existing Svelte launcher**, not the unfinished iced preview.

<div align="center">
  <img src=".github/assets/src1.png" alt="AppleBlox launcher screenshot 1" width="48%">
  <img src=".github/assets/src2.png" alt="AppleBlox launcher screenshot 2" width="48%">
  <img src=".github/assets/src3.png" alt="AppleBlox launcher screenshot 3" width="48%">
  <img src=".github/assets/src4.png" alt="AppleBlox launcher screenshot 4" width="48%">
</div>

## Contributing

Bug reports, fixes, and thoughtful feature ideas are welcome. For larger changes, open an issue before starting so the approach can be discussed. You can also join the [AppleBlox Discord](https://discord.gg/MWHgn8VNZT).

## Credits

- Inspired by [Bloxstrap](https://github.com/pizzaboxer/bloxstrap)
- Icons by [Lucide](https://lucide.dev/) and Icons8
- Logo by @typeofnull
- Thanks to the AppleBlox contributors and community

AppleBlox is licensed under [GPL-3.0-only](LICENSE).
