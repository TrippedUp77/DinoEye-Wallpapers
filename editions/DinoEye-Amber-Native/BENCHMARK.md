> Original native-release measurements before the mouse-capture maintenance patch. See the [maintenance benchmark](../../INPUT-FIX-BENCHMARK.md) for measurements of the patched build.

# DinoEye Amber · native comparison

Windows 11 Home build 26300, Intel Arc 140V, 3840×2400 at 120 Hz, Lively installer 2.2.1.0. Both players target 60 FPS.

## Measurements in Lively

| Metric | Amber HTML | Rust DX12 |
|---|---:|---:|
| Mean working set, MiB | 586.0 | 129.3 |
| Mean private committed memory, MiB | 338.9 | 116.0 |
| CPU, % of one logical processor | 28.04 | 1.88 |
| Mean GPU 3D engine use | 15.46% | 7.88% |
| Shared GPU memory, MiB | 213.1 | 147.4 |
| Dedicated VRAM, MiB | 0 | 0 |
| Player processes | 7 | 1 |

Both used the same desktop in sequence. The HTML measurement includes the Lively WebView2 player and its six descendants. Native includes DinoEye.exe with buffered diagnostic timing enabled. Common Lively services and DWM are excluded. Working sets can count shared pages more than once. Private committed memory is a second measure. GPU memory overlaps system memory on this integrated GPU and should not be added to working set.

Windows GPU Engine and GPU Process Memory counters plus process CPU times and memory, 15 samples per edition. A foreground window covered native during part of startup, including the first counter reading. Both comparisons use the last 12 active sample intervals, CPU from sample 3 to 15 divided by elapsed wall time and other metrics averaged over samples 4–15. HTML elapsed 13.15 s, native 12.50 s. This is a short live-desktop comparison. User input, randomized gaze and background load were not synchronized. No claim of a universal savings percentage.

## Pacing and visual validation

| Application interval | HTML | Native |
|---|---:|---:|
| Average FPS | 60.00 | 60.00 |
| Median, ms | 16.70 | 16.65 |
| p95, ms | 16.90 | 17.09 |
| p99, ms | 17.20 | 17.18 |

PresentMon could not access the Windows trace session. These measure application rendering cadence, not displayed frame times or dropped presents. Native uses 552 complete active 3840×2400 intervals after five animation seconds in Lively. HTML uses 910 intervals from a separate offscreen WebView2 159.0.4402.78 control at 3840×2400 running the original file, timed at paint entry after initial warm-up. This part is not an identical-host comparison.

With both eyes centered at time zero, a native DX12 window capture and original WebView2 canvas export matched on 99.9416% of 9,216,000 RGB pixels. Maximum difference was one 8-bit channel level. This checks one synchronized pose. Moving poses were inspected separately.

Windows mouse messages sent directly to the embedded test window moved the gaze right by 28.07 cells, narrowed the pupil to 3.98 from 11.8 and triggered a ring with peak strength near 1. The pupil recovered to 11.8. This test preceded the added coverage guard. The final build recorded tracking, idle movement and full blink closure, and its Rust interaction test passed. Physical desktop-to-Lively mouse forwarding was not independently verified.

## Compatibility

The final ZIP was extracted into Lively's library and activated via setwp. Lively embedded one 3840×2400 client window and the captured image showed the amber eye. The GUI drag-and-drop path was not tested. The running executable loaded D3D12 and had no child processes or browser modules. The original HTML selection was restored.

Lively's manual Pause did not stop the application during testing. Lively 2.2.1.0 leaves application suspension disabled in [ExtPrograms.cs](https://github.com/rocksdanister/lively/blob/v2.2.1.0/src/Lively/Lively/Core/Wallpapers/ExtPrograms.cs). The added foreground coverage check stopped frame submissions and CPU time held at 0.265625 s for three seconds under a maximized window. The frame trace showed a 7.72 s sleep gap followed by resumed rendering. Manual pause remains unsupported. Keep the HTML version if this is essential.

Release ZIP SHA-256 089749E66D4BDBAAFC0C6785FBC3F0212D29C7F9FFCEBFD8A400D8581D25AAD7

Executable SHA-256 B8F3874E00475AA909C0BF6809C66736D35F48BA0BCD2278E542D0FD41591277
