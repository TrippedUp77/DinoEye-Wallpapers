# Red Iris Raptor • Blood experiment

> **Experimental research/reference material only.** This is a successful native Blood/OpenGL proof of concept, not the recommended alternative to Red Iris Raptor in Rust/DX12. The existing Rust release remains the supported daily wallpaper: [native releases](https://github.com/TrippedUp77/DinoEye-Wallpapers/releases/tag/v0.2.1-native-inputfix).
>
> The Blood implementation ran at 60 render FPS at 3840×2400 on Intel Arc 140V, but the measured GPU 3D-engine usage was 21.76% versus 8.62% for Rust; resident working set 176.4 versus 130.0 MiB. This comparison also changes graphics APIs and does not establish a language-level performance difference. Windows Blood 0.0.26 is experimental. Only an isolated copy of the Lively application player was tested; actual live desktop integration, physical icon interaction, other devices and long-run stability remain unverified. Unsigned executable; use an isolated test environment.


Review build for Windows x64. Nothing in this folder requires Rust, a browser or a server to run. Red-Iris-Raptor-Blood.zip is the candidate wallpaper. Keep the source and validation folder outside the Lively ZIP.

## Running and installation

For standalone preview extract the wallpaper ZIP in a new folder and run BloodRaptor.exe. Close the preview with Alt+F4 or the taskbar. The app has one borderless top-level window with an internal, non-interactive OpenGL drawable. It uses the current display driver and requires desktop OpenGL 4.1 with instancing and WGL swap control. Software-only or remote sessions may lack these capabilities.

After approval the installer edition of Lively can import the ZIP via drag and drop. The manifest uses application type 0 and a relative executable path. Lively supplies window placement, size and mouse messages. The Microsoft Store version has different application support. This unsigned experimental package has no updater, installer, input hooks or network dependency. Diagnostics are off by default.

Move to steer and narrow the pupil. Stop to relax it. Clicking the left button sends a ring. Looking around starts after five seconds of inactivity. The blinking and gaze sequence is randomized.

## Architecture

The current Rust resume-fix reference was identified from the local KUDA Engineering DinoEye and December 28 resume reports and verified against the release binary. Its three cached artwork files were reused byte for byte. No original executable or source project was edited.

* source/main.blood owns the program entry, shader compilation, geometry and texture uploads, instance layout, uniform updates, redraw deadlines, iris physics, eyelid limits, idle gaze, blink and click state, draw call and presentation. No per-frame asset upload.
* source/eye.vert and eye.frag are the GPU programs translated from the reference WGSL. They render 7,558 instanced glyph cells with a fitted 16:10 viewport, black clear and 256-second scroll epochs. The 3840×512 mask and 576×576 iris are embedded by assets.S.
* source/window.c provides Win32 and WGL bindings, including the window procedure, native message wait, timer and typed forwarding for OpenGL entry points unavailable as direct Windows exports. It creates a replacement child drawable on host changes to avoid stale black surfaces. No C animation or fallback renderer. The child passes hit testing to its parent. The parent never calls SetCapture or registers global mouse input.
* Foreground, minimize and coverage geometry events wake the blocked loop. Coverage is checked every 350 ms as a fallback. Multiple partial windows, power states and virtual desktops can differ. Lively 2.2.1.0 leaves manual Type 0 application pause inactive. Use Close Wallpaper to fully shut it down.

## Rebuild

Tested with [Blood v0.0.26](https://github.com/anomalyco/blood/releases/tag/v0.0.26) and [LLVM-MinGW 20261215 UCRT x64](https://github.com/mstorsjo/llvm-mingw/releases/tag/20261215). Put both bin directories on PATH for the build session. In source run blood test --engine vm and then build.ps1 in PowerShell 7 where local scripts are allowed. The script checks and lints, emits Blood LLVM IR to a unique temp directory and uses Clang to compile and link with Windows system libraries. It retains IR for inspection. This experimental linkage uses the portable LLVM target instead of the Visual Studio linker. A normal blood build alone does not include the bridge and assets. To repackage, replace BloodRaptor.exe in a fresh copy of the extracted original experiment ZIP and archive its contents at root with the license notices. No compiler is required on the playback machine.

The proof folder is a smaller independent Blood test. It requests a WGL context, clears red, reads back one pixel and tests SwapBuffers. Build as above with context.c in place of window.c and assets.S and omit -mwindows. Exit code 0 means the readback and presentation worked.

Diagnostic arguments are --still (time-zero reference) and --probe (buffered CSV in working directory, only use briefly). Exit 2 indicates window or graphics context initialization failed. Exit 3 indicates pipeline setup failed, 4 is presentation failure, and 5 or 6 indicate drawable or synchronization failure.

## References

[Blood on Windows](https://github.com/anomalyco/blood/blob/v0.0.26/docs/windows-bootstrap.md) · [Blood agent guide](https://github.com/anomalyco/blood/blob/v0.0.26/skills/blood/SKILL.md) · [GPU package boundaries](https://github.com/anomalyco/blood/blob/v0.0.26/pkg/gpu/README.md) · [Lively 2.2.1.0 application player](https://github.com/rocksdanister/lively/blob/v2.2.1.0/src/Lively/Lively/Core/Wallpapers/ExtPrograms.cs). The official Blood distribution's bundled guide/ffi.md describes extern service, manifests and native FFI.
