# Native input maintenance validation

2026-12-23, Windows 11, Lively 2.2.1.0, Intel Arc 140V, 3840 x 2400 desktop. The same renderer, motion source, shaders, and baked artwork were verified byte-for-byte unchanged in both patched source trees. Rust release tests passed for both.

## Active desktop

| Measurement | Amber | Red Iris Raptor |
| --- | ---: | ---: |
| Mean working set (MiB) | 129.73 | 129.66 |
| Mean private commit (MiB) | 115.62 | 114.71 |
| CPU (% of one logical processor) | 1.70 | 2.34 |
| Mean GPU 3D engine % | 8.45 | 8.39 |
| Mean shared GPU memory (MiB) | 147.44 | 147.44 |
| Application render cadence (FPS) | 60.001 | 60.001 |
| Median interval (ms) | 16.664 | 16.666 |
| p95 interval (ms) | 17.045 | 17.090 |
| p99 interval (ms) | 17.171 | 17.169 |
| Maximum interval (ms) | 17.565 | 17.452 |
| Complete frame intervals analyzed | 771 | 752 |

Sequential in-Lively tests: 5 seconds of warm-up, then 12 Windows resource counter samples. Wall-time sample periods 13.78 s and 13.35 s. CPU is total process CPU time during the sample interval divided by wall time. Mean working set and GPU readings include only the corresponding native renderer, not common Lively services or DWM. Integrated GPU shared memory overlaps system RAM; do not add them as independent allocations. Frame telemetry uses complete 3840 x 2400 rows after five active animation seconds, sampled from the application diagnostic log. This is render cadence, not display-level presentation timing. These short unsynchronized runs are not a battery-life, gaming-impact, or universal-performance guarantee. Resource utilisation varies with workload and clocks. No claim is made that GPU usage is identical to the earlier builds.

## Input compatibility

The desktop selection and icon drag problem reproduced with Red Iris active and Lively mouse forwarding enabled. Disabling forwarding restored desktop input but removed interaction. Winit's native mouse-button handler invokes SetCapture, so receiving forwarded button messages could interfere with Explorer's own mouse capture. The patch intercepts button events only on its own embedded window; ordinary mouse motion continues through Winit, and left presses trigger the existing shockwave animation without requesting capture or focus. No system-wide input hook. Both editions retain native DX12 rendering, and the original Lively input setting was restored.

The patched Red Iris was physically tested by the user: tracking, shockwave, desktop selection rectangle, and icon dragging all worked. Both builds were run in Lively and produced active render traces. A separate physical mouse-interaction verification on Amber was not yet recorded; the same input module is used in both. When fully covered, the same patched executables had no measured CPU/GPU activity in a separate short observation.

## Checksums

Red Iris ZIP SHA-256: 3B78651BF1DABE28555CB21DC2C63C6A47981FB2D73C51095A50B374C28FFEA0

Red Iris executable SHA-256: DD3205E11AFB1C24E8FDBE5654A520CDC999FCE1312E68D7744E05A64E4E2B38

Amber ZIP SHA-256: CCB3DEAAE3B21110F2030B866646929CA148BD5448271CDF1AC8CFDBEA75A8F4

Amber executable SHA-256: EC5A63DBE51A96C489BDF0813AF38011E37D228F6F72AC65B3E6E32523B0109B

[Raw maintenance measurements](validation/input-fix-20261223).