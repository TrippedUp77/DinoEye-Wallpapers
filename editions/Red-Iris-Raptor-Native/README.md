# Red Iris Raptor for Windows x64

Native port of the final optimized Red Iris Raptor edition. The original project and HTML builds are unchanged. The program uses winit and wgpu on DirectX 12 with one resizable borderless window. Lively controls its placement. No network, browser, WebView, WASM, plugins or asset downloads are required by the executable.

![Red Iris Raptor native animated preview](preview.gif)

Captured from the released native executable, demonstrating motion and pupil response.

[Download the input-fix maintenance release](https://github.com/TrippedUp77/DinoEye-Wallpapers/releases/tag/v0.2.1-native-inputfix)

**Input compatibility:** this build handles forwarded wallpaper button messages without capturing Explorer mouse input. Cursor tracking, click shockwaves, and native rendering remain intact. Keep Lively mouse interaction enabled. See [maintenance benchmark](../../INPUT-FIX-BENCHMARK.md).

## Installation

Use the Windows installer edition of Lively. Select **Red Iris Raptor - Native DX12 (Input Fix)** if already installed, or drop **Red-Iris-Raptor-DX12-InputFix.zip** onto the Lively Library. The ZIP contains an unsigned executable. Inspect the source or build locally before running if desired. Use Lively mouse input forwarding. Move the mouse over the desktop to narrow the pupil and left-click for a shockwave. After five seconds the eye looks around on its own. The original web wallpaper remains available.

Lively 2.2.1.0 does not suspend Type 0 applications on manual pause. The program checks for coverage by the foreground window every 350 ms, waits on minimize and occlusion, and holds its animation clock during long gaps. A combination of several partial windows may evade detection. Use Close Wallpaper to stop it completely. Visible idle scrolling is intentionally 60 Hz. The idle path skips settled tracking and reflex math.

## Building

Use 64-bit Windows with a DX12 adapter, stable x64 Rust and its corresponding Windows linker. Tested with Rust 1.100.1 x86_64-pc-windows-gnu, Rust's self-contained linker and w64devkit 2.12.1 binutils. Standard MSVC Rust with Visual Studio C++ Build Tools should also work but was not tested. Dependencies are pinned in Cargo.lock. Cargo needs registry access on the first build unless cached.

Run in this directory on a Windows x64 host

    cargo test --release --locked
    cargo build --release --locked

The executable is target/release/RedRaptor.exe. Use package.ps1 on a system that permits local scripts, or ZIP the executable, LivelyInfo.json, thumbnail.jpg, LICENSE and THIRD-PARTY.txt together at the archive root. The helper creates a new ZIP and will not overwrite an existing one.

## Design

- The embedded art is immutable data baked from the MIT Red Iris Raptor build at 3840×2400. No source language from the web player is executed or required to rebuild. The source HTML SHA-256 is 9FFAC35F45F0F9D09B738C90B142BF49ACC410B9C1ED22D0EED5D0E0727A3E9C.
- art/cells.bin holds 7,558 little-endian instances with nine f32 values each (column, row, three colors, scroll offset, velocity, strip index and eyelid threshold). art/code.bin is a 3840×512 R8 inverse mask of sixteen scrolling glyph strips. art/iris.bin holds 576×576 RGBA8 artwork.
- One instanced triangle-strip draw uses cached geometry and textures. Updates are 48 bytes of push constants. WGSL computes blink clipping, slit, rim, twin reflections and click ring. Every 256 seconds the renderer updates scroll offsets to maintain precision. No per-frame texture upload, mesh generation or CPU readback. wgpu creates transient command and swapchain objects internally.
- src/motion.rs implements time-based tracking, pupil response, randomized blinks and idle gaze. src/visibility.rs uses Windows geometry only. The 16:10 image is fitted into the client area with black margins. Other sizes reuse the 4K atlas and may differ from the web version's per-size font rasterization.
- Optional diagnostics only. --still requests a fixed 3840×2400 frame. --probe writes buffered frame intervals in microseconds, width, height, time, gaze X/Y, openness, radius and wave strength to %TEMP%/RedRaptor-frames.csv. Run briefly as the file grows until exit. Neither option is enabled in the package.

The [City Grow integration guide](https://github.com/Miosp/city_grow_lively) informed the installer and hardware acceleration checks. No GPL implementation was incorporated. See the [Lively application player](https://github.com/rocksdanister/lively/blob/v2.2.1.0/src/Lively/Lively/Core/Wallpapers/ExtPrograms.cs) for its disabled suspend/resume methods and the [Lively command guide](https://github.com/rocksdanister/lively/wiki/Command-Line-Controls) for library selection.

See BENCHMARK.md for actual test results and limitations.
