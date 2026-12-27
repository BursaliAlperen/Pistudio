# PiStudio

**PiStudio** is a Roblox place and model editor built from an open-source editor codebase and maintained independently in this repository. It brings together a native Android editor, desktop builds, and a browser-based editor.

> PiStudio is an independent project and is not affiliated with or endorsed by Roblox Corporation. It is distributed under GPL-3.0. Original upstream copyright and license notices are preserved in [CREDITS.md](CREDITS.md) and [LICENSE](LICENSE).

## What PiStudio can do

- **3D editor:** Explorer, Properties, Output, move/scale/rotate tools, terrain editing, asset manager, and editable Roblox instances.
- **Luau:** script editor with syntax highlighting, real Luau execution, and debugging/inspection tools.
- **Play testing:** Play and Run modes, client/server simulation, physics, characters, GUIs, sounds, and remote events.
- **Roblox files:** open and save `.rbxl`, `.rbxlx`, `.rbxm`, and `.rbxmx` files; import common 3D formats.
- **AI Assistant:** built-in Assistant with Gemini, OpenAI, and compatible API providers. PiStudio's project scanner can inspect the open DataModel without changing it.
- **Creator tools:** Toolbox, plugins, addons, themes, and Roblox account integration.
- **Mobile workflow:** Android touch controls plus USB/Bluetooth keyboard and mouse support.

## Android APK

The first PiStudio Android build targets **ARM64 (arm64-v8a)**, suitable for most modern Android phones and tablets.

1. Open the [PiStudio Actions page](https://github.com/BursaliAlperen/Pistudio/actions/workflows/android.yml).
2. Open the latest **Android APK** run for the `pistudio/phase-01-foundation` branch.
3. Download the `PiStudio-android-arm64-v8a` artifact and extract the APK.
4. Install the APK on Android 9 or newer. If Android blocks it, allow installation for the app used to open the APK.

The APK is built and signed by the Android CI workflow. The first development build uses a debug signing key unless repository release-signing secrets are configured. A debug-signed APK is suitable for testing; it is not the final public release signature.

## Browser editor

The WebAssembly editor uses WebGPU with WebGL2 fallback. See [docs/WEB.md](docs/WEB.md) for local builds and self-hosting.

## Build Android locally

Requirements: Rust toolchain, Android SDK 35, Android NDK 27, and JDK 17.

```sh
tools/android/build-apk.sh --arm64
```

Output:

```
target/android/PiStudio-<version>-arm64-v8a.apk
```

Other Android ABIs can be selected with `--arm32`, `--x86_64`, or `--universal`.

## Development

- [PiStudio roadmap](docs/PISTUDIO-ROADMAP.md)
- [Development guide](docs/DEVELOPING.md)
- [Web editor guide](docs/WEB.md)
- [Engine gaps](docs/ENGINE-GAPS.md)
- [Credits and upstream notices](CREDITS.md)

PiStudio is under active development. Android is the first mobile delivery target; there is no iOS app target.
