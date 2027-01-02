<p align="center"><img src="docs/brand/cover.webp" width="100%" alt="IMO Studio — Create places and edit Luau on Android, Windows or Linux."></p>

<p align="center"><strong>Create places and edit Luau on Android, Windows or Linux.</strong></p>

<p align="center">
  <a href="https://github.com/imnotnathan99-dev/IMO-Studio/releases/latest/download/IMO-Studio-arm64-v8a.apk"><img src="docs/brand/android.png" alt="Download IMO Studio for Android (ARM64)" width="230"></a>
  <a href="https://github.com/imnotnathan99-dev/IMO-Studio/releases/latest/download/IMO-Studio-Windows-x64.zip"><img src="docs/brand/windows.png" alt="Download IMO Studio for Windows (x64 ZIP)" width="230"></a>
  <a href="https://github.com/imnotnathan99-dev/IMO-Studio/releases/latest/download/IMO-Studio-Linux-x86_64.tar.gz"><img src="docs/brand/linux.png" alt="Download IMO Studio for Linux (x64 tar.gz)" width="230"></a>
</p>

<p align="center"><a href="https://github.com/imnotnathan99-dev/IMO-Studio/releases/latest/download/IMO-Studio-arm64-v8a.apk"><strong>Download Android APK</strong></a> &nbsp; · &nbsp; <a href="https://github.com/imnotnathan99-dev/IMO-Studio/releases/latest">All downloads</a> &nbsp; · &nbsp; <a href="https://github.com/imnotnathan99-dev/RuForma-Studio">RuForma Studio ↗</a></p>

<p align="center">
  <a href="https://github.com/imnotnathan99-dev/IMO-Studio/releases/latest">Release notes</a> &nbsp; · &nbsp;
  <a href="https://github.com/imnotnathan99-dev/IMO-Studio/releases/latest/download/SHA256SUMS.txt">Checksums</a> &nbsp; · &nbsp;
  <a href="#pair-the-editors">Pair the editors</a> &nbsp; · &nbsp;
  <a href="#connect-an-ai">Connect an AI</a> &nbsp; · &nbsp;
  <a href="docs/DONATE.md">Donate</a> &nbsp; · &nbsp;
  <a href="https://discord.gg/sctV55rXT">Discord</a>
</p>

**RuForma Studio for iPhone and iPad** · [Download the companion IPA](https://github.com/imnotnathan99-dev/RuForma-Studio/releases/latest/download/RuForma-Studio.ipa) · [AltStore Classic update source](https://raw.githubusercontent.com/imnotnathan99-dev/RuForma-Studio/main/site/source.json)

Use RuForma to model and animate, then pair with IMO Studio. The IPA is for RuForma Studio and requires Apple signing.

**Android 9 or later** with compatible graphics is required. The Android button downloads the 64-bit ARM APK. Other devices can use [32-bit ARM](https://github.com/imnotnathan99-dev/IMO-Studio/releases/latest/download/IMO-Studio-armeabi-v7a.apk) or [x86-64](https://github.com/imnotnathan99-dev/IMO-Studio/releases/latest/download/IMO-Studio-x86_64.apk).

> [!IMPORTANT]
> **Back up projects outside the app before updating.** These APKs use temporary signatures. Android may reject an update over a differently signed install. Uninstalling can erase local projects.

**Windows** users can extract the ZIP and run `install.cmd` or `rustudio.exe`. On **Linux**, extract the archive, run `sh install.sh` and open `~/.local/bin/imo-studio`.

## Inside IMO Studio

[Open the interactive gallery](https://imnotnathan99-dev.github.io/IMO-Studio/#gallery) to see the editor at full size.

| Fire and ice portals | AI prompt and preview |
| --- | --- |
| ![Two portals lighting the baseplate](site/img/portals.webp) | ![Claude and the glowing portal](site/img/prompt.webp) |
| **Fire slash** | **Connected assistants** |
| ![A curved trail of sparks](site/img/slash.webp) | ![Two assistants in the workspace](site/img/assistants.webp) |

## Choose a preset

| Preset | 3D resolution | Best for |
| --- | --- | --- |
| Low | 25% per axis | Large scenes on slower phones |
| Medium | Up to 50% | Everyday editing with adaptive rendering on Android |
| High | 100% within device limits | Checking lighting and surface detail |

## Create on a phone

- **Start a place.** Choose **New place** or open a local `.rbxl` or `.rbxlx` file. Choose **Low** for the lightest viewport, **Medium** for automatic detail or **High** for full effects.
- **Fit your screen.** Open **Performance** and use **−**, **Fit** or **+** to change UI size. On touch layouts you can toggle vibration here too.
- **Arrange objects.** Open **Panels → Toolbox** to find assets. Use **Multi Select** in Explorer to move several at once.
- **Edit Luau.** Use **Copy All** and **Cut All** for an entire script. **Paste** inserts text at the cursor or replaces your selection.

<p align="center"><img src="docs/screenshots/editor.webp" width="100%" alt="IMO Studio editor on a phone"></p>

## Pair the editors

1. Sign in to Roblox in [IMO Studio](https://github.com/imnotnathan99-dev/IMO-Studio). Tap **Pair RuForma** on mobile or open **MCP → RuForma**, then **Create & copy IMO code**.
2. In [RuForma Studio](https://github.com/imnotnathan99-dev/RuForma-Studio), open **IMO** (under **More** on smaller screens). Choose **Paste IMO code** and **Send to IMO**.
3. Return to the RuForma tab in IMO. Review the mesh, bone and animation counts, then choose **Insert into Workspace**.

Each private code accepts one visible scene up to 16 MiB and expires in 15 minutes. No pairing password or donation is required. [Transfer details](https://github.com/imnotnathan99-dev/IMO-Studio/tree/main/tools/ruforma-link)

## Connect an AI

Open **MCP Server** and review **Permissions**. Use the local endpoint on desktop or a trusted relay on Android. Enable MCP and choose **Copy URL**. Keep the URL private and use **Activity** to check requests. [Set up your own relay](tools/mcp-worker/README.md)

Connected assistants have floating name tags. Use `toolbox_search` to find assets and review insert requests from `toolbox_insert`. The `upload_vfx_asset` tool requests approval for a GLB, texture or sound. Check the destination and rights before uploading.

## Support IMO Studio

Open **Donate** on Home or **File → Donate via QRIS** on desktop and choose **Generate QRIS**. A pixel heart appears on the device that created the QR when KiPay confirms payment. Donations to IMO Productions are optional.

[How donations work](docs/DONATE.md) · [Open KiPay checkout](https://api.kipay.biz.id/pay/qpg_pub_FEyxlND6S9qE_OUKuUDnWAzjoNwi0cfI) · [Get RuForma Studio](https://github.com/imnotnathan99-dev/RuForma-Studio)

<details>
<summary>Build from source</summary>

Install stable Rust and Cargo. On Ubuntu, install `build-essential`, `pkg-config`, `libasound2-dev`, and `libudev-dev`. On Windows, use the MSVC toolchain with Visual Studio C++ Build Tools and the Windows SDK.

```sh
cargo build --release --locked -p rustudio --bin rustudio
```

The desktop executable keeps the upstream name `rustudio`. Windows users can also run [Build-and-install-Windows.cmd](Build-and-install-Windows.cmd). For Android, see the [build script](tools/android/build-apk.sh) and [Android notes](IMO-STUDIO.md).

</details>

## Project and license

Maintained by [@imnotnathan99](https://www.tiktok.com/@imnotnathan99) and based on [RuStudio 0.11.4](https://github.com/rustudio-org/rustudio/tree/edff2965812f9c97f8db61b45a2502b0b9cebfc1). IMO Studio is independent of Roblox Corporation and the upstream developers. Using an unofficial client with Roblox services may put your account at risk. Never share your password or session cookie.

[GPL-3.0-only](LICENSE) · [Credits](CREDITS.md) · [Font notices](assets/imo/README.txt) · [Upstream documentation](UPSTREAM.md)
