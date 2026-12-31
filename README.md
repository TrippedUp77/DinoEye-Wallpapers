# DinoEye Wallpapers

Interactive ASCII eye wallpapers for Windows, Smiley and Lively Wallpaper.

## Download wallpapers

Every ZIP link below downloads the wallpaper file directly. Choose your edition and import the ZIP without extracting it.

| Edition | Style | Download |
| --- | --- | --- |
| Red Iris Raptor Native v0.2.1 | Red and silver, native Rust / DirectX 12, no WebView | [Download native DX12 ZIP](https://github.com/TrippedUp77/DinoEye-Wallpapers/releases/download/v0.2.1-native-inputfix/Red-Iris-Raptor-DX12-InputFix.zip) |
| DinoEye Amber Native v0.2.1 | Amber-gold, native Rust / DirectX 12, no WebView | [Download native DX12 ZIP](https://github.com/TrippedUp77/DinoEye-Wallpapers/releases/download/v0.2.1-native-inputfix/DinoEye-Amber-DX12-InputFix.zip) |
| CrimsonDinoEye 1.0 | Red and silver ASCII, optimized WebGL renderer | [Download HTML ZIP](https://raw.githubusercontent.com/TrippedUp77/DinoEye-Wallpapers/main/releases/CrimsonDinoEye.zip) |
| ColoredDinoEye 1.0 | Amber-gold iris, reptilian scales | [Download HTML ZIP](https://raw.githubusercontent.com/TrippedUp77/DinoEye-Wallpapers/main/releases/ColoredDinoEye.zip) |

[View stable native release and release notes](https://github.com/TrippedUp77/DinoEye-Wallpapers/releases/tag/v0.2.1-native-inputfix).

**Experimental only:** [Red Iris Raptor Blood research ZIP](https://github.com/TrippedUp77/DinoEye-Wallpapers/releases/download/v0.1.0-blood-research/Red-Iris-Raptor-Blood.zip) · [Research release details](https://github.com/TrippedUp77/DinoEye-Wallpapers/releases/tag/v0.1.0-blood-research). Not the recommended daily-use edition.

## MechaEyeRed

MechaEyeRed is now an independent project. Visit its [dedicated repository](https://github.com/TrippedUp77/MechaEyeRed) for source, animated preview, and [direct HTML ZIP download](https://github.com/TrippedUp77/MechaEyeRed/releases/download/MechaEyeRed-v1.0/MechaEyeRed.zip). The original release and links remain available for historical compatibility.

## Animated previews

Each preview is captured from the corresponding edition of the wallpaper.

### Red Iris Raptor Native - Rust / DirectX 12
![Red Iris Raptor Native animated preview](editions/Red-Iris-Raptor-Native/preview.gif)

### DinoEye Amber Native — Rust / DirectX 12
![DinoEye Amber Native animated preview](editions/DinoEye-Amber-Native/preview.gif)

### CrimsonDinoEye — red and silver HTML
![CrimsonDinoEye animated preview](editions/CrimsonDinoEye/preview.gif)

### ColoredDinoEye — amber HTML
![ColoredDinoEye animated preview](editions/ColoredDinoEye/preview.gif)

## Native editions

**v0.2.1 maintenance update:** both native builds now avoid mouse capture when embedded in Lively. [See the release](https://github.com/TrippedUp77/DinoEye-Wallpapers/releases/tag/v0.2.1-native-inputfix) and [patched build benchmarks](INPUT-FIX-BENCHMARK.md). Earlier releases remain available in the Releases tab; the historical HTML comparisons below were measured before this input-only patch.

Both native editions use a single Rust executable and DirectX 12 instead of a web player. They retain cursor tracking, pupil response, idle gaze, blinking, click shockwaves, and a black OLED-friendly background.

Tested inside Lively on Windows 11 at 3840 × 2400, targeting 60 FPS.

### Amber native benchmark

| Metric | HTML / WebView2 | Native DX12 |
| --- | ---: | ---: |
| Mean working set | 586.0 MiB | 129.3 MiB |
| Mean private committed RAM | 338.9 MiB | 116.0 MiB |
| CPU (% of one logical processor) | 28.04% | 1.88% |
| Mean GPU 3D engine utilisation | 15.46% | 7.88% |
| Render cadence | 60 FPS | 60 FPS |

These are short, sequential measurements on one integrated-GPU system, not universal performance guarantees. See the [benchmark methodology and limitations](editions/DinoEye-Amber-Native/BENCHMARK.md) and [native source and build instructions](editions/DinoEye-Amber-Native).

### Red Iris Raptor native benchmark

| Metric | HTML / WebView2 | Native DX12 |
| --- | ---: | ---: |
| Mean working set | 562.92 MiB | 135.13 MiB |
| Mean private committed RAM | 314.08 MiB | 116.89 MiB |
| CPU (% of one logical processor) | 14.39% | 2.40% |
| Mean GPU 3D engine utilisation | 14.36% | 5.62% |
| Render cadence | 60 FPS | 60 FPS |

See the [Red Iris source and build instructions](editions/Red-Iris-Raptor-Native) and [benchmark methodology and limitations](editions/Red-Iris-Raptor-Native/BENCHMARK.md).

## Install

**Native edition:** use the Windows installer edition of Lively (not its Microsoft Store edition). Download the native release ZIP and drag it into the library. The executable is unsigned; inspect or build from source if preferred. Manual pause is not supported by this application-wallpaper player; the native edition automatically sleeps when fully covered by a foreground window.

**HTML editions:** download one ZIP and drag it into Lively Wallpaper. Do not extract it first. The HTML packages are self-contained.

## Credits

Project design direction and maintenance: TrippedUp77.
The final procedural reptilian design and colourways are by TrippedUp77. No reference footage is included.

## License

Licensed under the [MIT License](LICENSE). The native release includes applicable third-party license notices.
