# IMO Studio for Android

Personal, unofficial modification of [RuStudio 0.11.4](https://github.com/rustudio-org/rustudio/tree/edff2965812f9c97f8db61b45a2502b0b9cebfc1), dated 2026-12-22. Original credits and GPL-3.0-only terms are in CREDITS.md and LICENSE. This copy was prepared locally from the upstream snapshot.

## Branding changes

IMO Studio is an unofficial RuStudio remake. Build 23 uses the supplied crowned avatar on Android and in the editor, credits RuStudio on the home screen, setup and About, and changes the Studio Dark and Studio Light accents to red. Custom themes can override these colors. The original source credits are preserved.

## Using the app

The ARM64 build targets 64-bit Android 9 or later. Keep the official app installed if you use it. IMO Studio has separate storage under id.nathan.imostudiotouch. Export a copy of an existing place to Files before opening it here. Keep backups outside the app, especially before uninstalling or changing signing keys.

This ARM64 test build installs as IMO Studio alongside Red, AI and Link. It has separate storage, settings and sign-in. Use a copy of your place. Do not uninstall the original to test it.

## Play changes

Build 20 avoids waiting on an avatar refresh if a cached avatar is already present for the Android worker. The cached appearance may be out of date. Session checks and first avatar loads still run. Standard-tier devices retain raw asset and loose texture caches of up to 16 MiB each through solo Play transitions when memory is available. Pending retry lists now deduplicate with hash sets.

Automatic Play caps graphics at level 3, dropping sun shadows and grass. 3D resolution starts at up to 42% per dimension after pixel ratio limits. It can drop to 33% or 25% when frame times are high and recover to 50% when stable. Lower user resolution wins. Editor text and manual graphics settings are unaffected.

Compare the first and second Play on a blank Baseplate, then on the same local project. Compare time to movement and 30 seconds of walking in each app. Unit tests are in crates/rustudio-player/src/play_scale.rs. No phone performance benchmark is included.

## How performance settings work

| Estimate | Minimal | Small | Standard |
| --- | ---: | ---: | ---: |
| Default FPS limit | 20 | 30 | 30 |
| Default 3D resolution | 33% | 50% | 50% |
| Automatic graphics ceiling | 2 | 3 | 5 |
| Scene pixel ratio cap | 1.0 | 1.15 | 1.5 |
| Part / GUI texture budgets in MiB | 24 / 12 | 40 / 20 | 96 / 48 |
| Terrain worker limit | 1 | 2 | 3 |
| Queued download workers | 3 | 5 | 7 |

The app reads total memory from Linux MemTotal and checks available parallelism once. A 32-bit process, at most 2304 MiB of memory or at most two reported CPUs selects Minimal. Otherwise up to 4096 MiB, missing memory data or up to four available CPUs selects Small. Other devices use Standard. This is a conservative estimate using available CPUs, without measuring CPU clock speed. Under Android memory pressure, Standard uses Small graphics limits. Thermal caps still apply.

IMO Studio also reduces character processing parallelism and simultaneous preloads, and limits texture sizes on small devices. Slower initial loading, blurrier textures and fewer lighting effects are possible. These limits cannot guarantee a particular FPS or cap total memory. Large places may exceed memory, especially at 2 GB. Start with a blank or small place, then test a copy of your project. If panning stutters, try 33% 3D resolution in Performance. Text stays separate.

The Android app ID, document provider authority and internal broadcast actions are separate from upstream. Automatic mobile diagnostics, Android app backup and built-in official updates are disabled. The APK install permission is removed. Online functions such as Roblox login, cloud files and asset loading can still use the network. Keep the APK private. It has no account or device lock.

## Rebuilding

Use Linux with Rust stable, JDK 17, Android SDK platform 35, build tools 35.0.0 and NDK 27.2.12479018. Set ANDROID_SDK_ROOT to the SDK directory. From the extracted source root run

```sh
rustup target add aarch64-linux-android
export CARGO_PROFILE_RELEASE_ANDROID_LTO=false
export CARGO_PROFILE_RELEASE_ANDROID_CODEGEN_UNITS=32
export CARGO_PROFILE_RELEASE_ANDROID_OPT_LEVEL=2
bash tools/android/build-apk.sh --arm64
```

For a 32-bit Android OS use armv7-linux-androideabi and --arm32 instead. Output goes to target/android. The script uses a local debug keystore by default. For your own future upgrades keep the same private signing key. A fresh key cannot update an already installed APK. The source archive contains no signing key.

## Forma Link, build 20

Build 20 added an Android
share receiver and a separate application ID. It accepts a single content
URI with a binary .rbxm or a Forma Link text file. Decoding uses the
existing local model import path. No external service receives the model.
To verify sample files from the repository root, run
`cargo run -p rustudio-core --example forma_check -- /path/to/Example.rbxm`.

## Floating observer in build 21

This build recompiles the native editor and keeps the Forma share receiver. Choose IMO Studio in the Android share menu. Files, credentials and MCP sessions are separate from IMO Studio Link. Reconnect the client through the new app's MCP panel and refresh its tools. Keep Read enabled. The existing mobile relay sends tool results, including model previews, to your connected client.

Select a model, mesh or parts in Edit and ask an image-capable assistant to inspect the selection with observer_view. It can also provide an instance path. Example arguments

```json
{"target":"Workspace.Car","view":"orbit","azimuth":35,"elevation":25,"zoom":1}
```

Use front (+Z), back, left, right, top, bottom or orbit. Zoom ranges from 0.5 to 4. The 384 × 384 orthographic PNG shows isolated geometry and base colors, without textures, effects, or terrain. Unloaded meshes can appear as boxes. Hold the model still until the scan finishes. A red drone marks the observer position when it is in the viewport for up to 45 seconds. It never enters the saved place or physics. Send `{"hide":true}` to hide it early.

Manual Play remains available. Both AI tool interfaces reject Play, Run, Stop, input injection, direct Luau execution, plugin controls, generic UI actions and control of your camera. AI can still edit script source when you allow edits. Review edited scripts before starting Play yourself. These restrictions apply to this build's tools only. Disconnect old clients from other builds.

The Android release profile uses a fresh local debug signature. No private signing key is included. A standalone test harness exercised the tool list, JSON-RPC denial and seven synthetic box views. This is not a phone benchmark or a live relay test.

## Red mobile interface in build 22

Use Mobile in setup. Home opens a new place, local files, templates and graphics controls. The original account flow is retained. This separate ARM64 test app has its own local data and requires a fresh sign-in for account features. Keep your old app until you have transferred your projects.

The optional Ergonomic horizontal tool strip has File, Home, Model, Toolbox, View and Performance. Swipe the tab strip and tool row independently. Home retains customized tools. Model includes grouping and solid operations. View opens Explorer, Properties, Output and other panels. Custom vertical toolbars retain their original layout. Performance is also available in the editor menu.

Performance presets change the existing renderer settings. Lite requests 33% resolution and 30 FPS with effects off. Balanced uses adaptive quality with 50% resolution and a 60 FPS limit. Quality uses manual high detail at 75% and a 60 FPS limit. Manual settings are available for frame limit, resolution, shading, grass, shadows, ambient occlusion and bloom. Device limits still apply.

The layout is an independent Studio Lite-inspired design. Isolated desktop UI tests exercised the Model tab and Lite button in four phone-size rectangles. All profiles passed settings save and reload tests. No physical Android device, live authentication, relay or performance benchmark was used. The existing shared MCP relay remains configured.

## Touch layout in build 23

Select Mobile during setup. Home includes New place, Open file, Place ID and Graphics (Performance on wider screens). Templates, local Files and Cloud are in the bottom bar. Cloud includes account experiences, Shared and available Groups. Sign in using the original account controls.

The new initial toolbar puts Select, Move, Scale, Rotate, Panels and Tools in a single swipeable row. Explorer, Properties and the assistant are in Panels. Open the editor menu and Customize UI to change layouts. The previous ribbon remains available with the Ergonomic preset.

Launcher and in-app artwork use the supplied 52167 image. Android defaults to the supplied regular and bold Minecraft typefaces for interface text, retaining monospace script text, icon fonts and fallback glyphs. See assets/imo/README.txt for the original typeface notes. Confirm redistribution rights for supplied assets before any public release.

This separately signed build has its own storage and login. Retain older installs and export your places before moving them. It retains the existing MCP relay and Forma receiver. Home layout and file button tested in isolation at four sizes with supplied fonts. No on-device test or benchmark was performed.
