# Red Iris Raptor · Blood experiment

**Decision** — Keep the Rust version as the everyday wallpaper. Blood reached the target cadence and reproduced the reference design. The OpenGL build required about 2.5× the 3D-engine use and 46 MiB more resident memory. This comparison includes differences in driver and rendering API. It cannot isolate a language cost.

## Final visible trial

Windows 11 x64, Intel Arc 140V, one 3840×2400 client at a time in the same private test host. An isolated copy of Lively 2.2.1.0 ExtPrograms launched each from a private folder. The test parent used SetParent and sized the application as a child. The host was offset 24 px left and 16 px up for both tests. No live wallpaper-manager session was involved.

| Measurement | Existing Rust DX12 | Blood OpenGL |
|---|---:|---:|
| Render-loop FPS | 59.75 | 60.00 |
| Frame interval median / p95 / p99, ms | 16.67 / 17.15 / 17.66 | 16.66 / 17.15 / 17.39 |
| Longest measured interval, ms | 42.54 | 17.82 |
| CPU, % of one logical processor | 3.44 | 3.31 |
| Working set, MiB | 130.0 | 176.4 |
| Private commit, MiB | 117.3 | 39.7 |
| GPU 3D engine, % | 8.62 | 21.76 |
| Shared GPU memory, MiB | 147.6 | 166.2 |
| Dedicated GPU memory, MiB | 0 | 0 |

Each player used its own buffered diagnostic flag. Three seconds of warm-up followed by 12 Windows performance-counter samples, 14.09 s Rust and 13.67 s Blood, single pass, same idle animation workload and geometry. Input and hiding were tested after resource sampling. Gaze and blink sequences are randomized. CPU is change in process CPU seconds divided by wall time × 100. Memory and per-process 3D utilization are sample means, excluding host and DWM. Private commit and working set measure different things. Shared GPU memory overlaps system RAM. The small CPU difference is inconclusive. An exploratory offscreen run gave different CPU and GPU readings and returned a black OpenGL capture. Only the visible trial is tabulated.

Frame intervals use animation seconds 3–15 at 3840×2400, 717 Rust and 720 Blood intervals. They measure application scheduling, not monitor scanout. The single Rust outlier does not establish a repeatable pacing advantage.

## Correctness and limitations

* The embedded fixed frames match at 9,215,995 of 9,216,000 pixels. Maximum channel error 1/255. Both frames and the analysis script are included. Moving frames were inspected separately. Exact equality throughout motion was not tested.
* The initial proof cleared a WGL framebuffer red, read it back and swapped on Intel OpenGL 4.6. The first full port produced a black child after reparenting. The final version recreates the internal drawable when the parent changes. Both visible fixed frames yielded 305 lit and 66 red samples on the same 480-point grid. The final normal launch also showed color before and after input and after waking. The entirely offscreen Windows capture path remains unreliable for OpenGL.
* Identical forwarded Win32 motion and mouse button messages reached each hosted window. Blood reached x 28.07, narrowed from radius 13.5 to 3.99, recovered to 13.5 and reached shockwave intensity 0.999. Both showed full blink closure and autonomous gaze changes. Mouse events are coalesced between rendered frames, so fast reversals can yield a different pupil width. Neither process held capture during left, right or middle button checks. Explorer icon selection, dragging and physical Lively forwarding remain untested.
* Hiding and showing produced a 3.03 s frame gap in Blood and 2.82 s in Rust. Over two settled hidden seconds Blood used 0.016 CPU seconds and Rust 0.000. Rendering resumed. The normal Blood release exited with code 0 on WM_CLOSE. This verifies visibility-based pause, not the Lively tray pause command. No system-wide pause mechanism is installed.
* The final ZIP was unpacked privately, its metadata parsed and its executable started with the copied Lively player. Library import UI, real WorkerW parenting, long-run stability, other GPUs and power usage were not tested. No changes were made to the live library, Smiley or the reference builds.

## Provenance

- Rust resume fix SHA-256 743E0778ACB8D4907E8A5895907CC14A1C8E83EFF535C32170EB93118DEA87F7
- Blood executable SHA-256 C75BB13BF794800F33412927CA2413FE508372F62D2F37833E7F0B8F3D8590D5
- Wallpaper ZIP SHA-256 5AB9D7E618F91381DFA17B626152228805FB2FA4507D2351B0A0D673EC8D0751

Blood 0.0.26 check, lint, one VM test and native IR build passed. The Windows target is experimental. See README.md for the toolchain, bridge and dependencies.
