<p align="center">
  <img src="assets/imo/mobile.webp" width="42%" alt="IMO Studio mobile logo with the creator holding a phone">
  <img src="assets/imo/repository.webp" width="42%" alt="Crowned creator with a blue flame">
</p>

<h1 align="center">IMO Studio</h1>
<p align="center">An alternative Roblox Studio written in Rust for low-end phones and laptops. Unofficial RuStudio fork. Created by @imnotnathan99 on TikTok.</p>

## What changed from RuStudio

Modified in December 2026:

- Tuned to run better on phones, with less lag and fewer crashes
- New UI, name and logo
- Some features changed or removed

## Before you use it

- IMO Studio is **not made, approved or supported by Roblox**.
- It works with Roblox files and services. This may go against Roblox’s Terms of Use. Use it at your own risk.
- Signing in with your Roblox account can put that account at risk. Never share your password or cookie with anyone.
- Back up your places before you open or edit them.

## Download Build 23

[Open all downloads on GitHub Releases](https://github.com/imnotnathan99-dev/IMO-Studio/releases/tag/build-23)

| Device | Download | Installation |
| --- | --- | --- |
| Android 9+ · ARM64 | [APK](packages/IMO-Studio-23.apk) | Open the APK and select **Mobile** during setup. |
| Windows · x64 | [Windows ZIP](packages/IMO-Studio-Windows-x64.zip) | Extract the ZIP, then run `install.cmd` or launch `rustudio.exe` directly. |
| Linux · x86-64 | [Linux archive](packages/IMO-Studio-Linux-x86_64.tar.gz) | Extract the archive and run `sh install.sh` in the extracted folder. Launch with `~/.local/bin/imo-studio`. |

[Verify downloads with SHA-256](packages/SHA256SUMS.txt). The Android APK is a debug-signed test build. Back up your projects before updating. Desktop installs have separate shortcuts but may share settings and local data with RuStudio.

## On your phone

- **Home** opens a new place, local files, Roblox place IDs and performance controls.
- **Panels** opens Explorer, Properties, Toolbox and the assistant. **Tools** holds extra editing controls.
- **Lite** lowers 3D resolution to 33% with a 30 FPS limit. **Balanced** adjusts detail automatically. **Quality** favors sharper graphics.
- **Forma** can share a model with the Android app.
- **AI** can inspect isolated parts with `observer_view`. Play and Run remain manual. Only connect trusted clients. The Android MCP feature uses RuStudio’s shared relay, which carries tool requests, responses and previews.

## Build from source

Use a stable Rust toolchain with Cargo. On Ubuntu install `pkg-config libasound2-dev libudev-dev build-essential`. On Windows use the MSVC toolchain with Visual Studio C++ build tools and the Windows SDK. Double-click `Build-and-install-Windows.cmd` in the extracted source directory to compile and install locally, or build manually. Run `cargo build --release --locked -p rustudio --bin rustudio`. The desktop binary keeps its upstream filename. See [Android build instructions](IMO-STUDIO.md) and [upstream documentation](UPSTREAM.md).

## Credits

Based on [RuStudio 0.11.4](https://github.com/rustudio-org/rustudio/tree/edff2965812f9c97f8db61b45a2502b0b9cebfc1). Independent project, unaffiliated with Roblox Corporation or the upstream developers. See [GPL-3.0-only](LICENSE), [credits](CREDITS.md) and [font notes](assets/imo/README.txt). Third-party assets retain their respective rights.
