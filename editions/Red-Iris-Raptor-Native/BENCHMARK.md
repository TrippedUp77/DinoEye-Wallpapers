> Original native-release measurements before the mouse-capture maintenance patch. See the [maintenance benchmark](../../INPUT-FIX-BENCHMARK.md) for measurements of the patched build.

# Red Iris Raptor native comparison

Windows 11, Lively installer 2.2.1.0, Intel Arc 140V, 3840×2400. The HTML from Desktop/Creative/Red-Iris-Raptor-Optimized.zip matched the installed web edition by SHA-256. The new renderer uses winit and wgpu DX12 with the red edition's original artwork, reflections and motion parameters.

| Measurement | Original HTML | Rust DX12 |
|---|---:|---:|
| Working set MiB | 562.92 | 135.13 |
| Private commit MiB | 314.08 | 116.89 |
| CPU as % of one logical processor | 14.39 | 2.40 |
| GPU 3D engine % | 14.36 | 5.62 |
| Shared GPU memory MiB | 203.17 | 147.44 |
| Dedicated GPU memory MiB | 0 | 0 |
| Processes | 7 | 1 |
| Render loop FPS | 60.00 | 60.00 |
| Interval p50 / p95 / p99 ms | 16.70 / 16.90 / 17.30 | 16.66 / 17.05 / 17.18 |

Resource tests used the same desktop in Lively sequentially, 7 seconds of warm-up then 15 Windows counter samples over 17.26 s for HTML and 16.92 s for Rust. CPU is process time divided by wall time. Other resource figures are means. Includes the wallpaper player and descendants, excludes common Lively services and DWM. Summed working sets may count shared pages multiple times. Shared GPU memory overlaps RAM. These short runs had unsynchronized idle gaze and system load.

Timing is application cadence only. No display-level trace was available. The native run logged 1,059 complete frame intervals after five animation seconds via --probe inside Lively. HTML timing used 909 paint intervals in a separate offscreen WebView2 159.0.4402.78 control at 3840×2400, so timing hosts differed. Partial final rows in buffered traces were ignored.

A synchronized time-zero native window capture and HTML canvas export matched exactly on 99.9098% of pixels. Mean absolute RGB channel error was 0.002 on a 0–255 scale, maximum 13. This checks a single pose. The embedded app blinked and looked around. Mouse messages sent directly to the hosted window moved the gaze, narrowed radius from 13.5 to 4.83 and triggered a ring with peak intensity 0.999. Radius returned to 13.5. Physical desktop forwarding was not separately verified.

The archive was extracted to a new library entry and activated with Lively setwp. The final release launched without diagnostic arguments. No child processes or WebView modules were observed. The GUI drop gesture was not tested. The amber selection was restored. As in the amber port, manual pause is limited by Lively's Type 0 player. Foreground coverage detection is included but was not separately validated for red.

ZIP SHA-256 E451EBA6E15789511E70CF017ADF61EA29234EE767BB47044558040216BAD147

Executable SHA-256 4EDC105D6667A4CF252BBBF6504F821A950127A6BD7EBF0460D03766790A999E

After these instrumented tests, the user independently confirmed successful desktop operation of the native edition. The animated preview was captured from the verified executable in a standalone 1280 x 800 window; it is not a performance recording.
