# S26 SM-S942B port references

Snapshot date: 2026-12-07. The working branch is `port/s26-sm-s942b-exynos`.

## Base and existing device support

| Repository | Branch / revision | Use and limits |
|---|---|---|
| `Lifeboy-star/OneiOS` (fork of `akshaynexus/OneiOS`) | `main` at `a172c3081ff33b58392313561361d8b65831b4d4` before this port branch | Hosted XNU/One UI base. S26 Exynos host row is `galaxy-s26-exynos`, `m1s`, `s5e9965`; the current profile uses `gpu=2d`. This row is host-side support, not an SM-S942B phone boot. |
| `akshaynexus/OneiOS` | `main` at `a172c3081ff33b58392313561361d8b65831b4d4` | Source of the hosted kernel/runtime and the upstream S26, A56 and boot logging documentation. Read `docs/s26.md`, `docs/a56.md`, `kernel/patches/oneios-hosted/README.md`, and `tools/oneios-tool/README.md`. |
| `akshaynexus/OneOS` | submodule commit `eccc7c93b310a25063d726cb7455b3d467e756ea` | Android-side switch app used by OneiOS. It does not replace One UI or install native iOS firmware. |
| `burugou05-wq/OneiOS` | `main` at `e85405f122dcdb45e347aa4a4f06b7556af6fd48` | S26 base-model reference. Its reported Home Screen and in-place return are for docomo `SC-51G` / Snapdragon `m1q`, not this Exynos SM-S942B. |

## Compatibility and debugging references

| Repository | Branch / revision | Use and limits |
|---|---|---|
| `Musicalista/OneiOS-A56` | `main` at `a4612a1ab94d4b9c9cdccec38ba43dcf6f64d4e9` | iOS 16.5 (20F66) on an Exynos 1580 Galaxy A56, reportedly to lock screen. Compatibility reference only; not evidence for the S26. Check its profile and docs before reusing changes. |
| `akshaynexus/iOSPlus10` | `main` at `146e889430bab755329dde7104cc0fa002f44bfb` | Native UEFI/USB debugging reference: `README-bootlog.md`, `README-panic.md`, USB logging and `op10tool`. The target path here is hosted under One UI, so do not transplant native boot patches unless a supported native boot path is established. |

## Tracker snapshot

- Device slug: `s26`; catalog lists `m1q` and `m1s`, but its model list does not currently include `SM-S942B`.
- Existing tracker boot entry is `in-progress` based on host-tested S26 support and a separate `SC-51G` fork claim. Other hardware areas are unknown.
- Keep `m1s` / `SM-S942B` explicit in any tracker detail. Do not copy the Snapdragon device's results onto this phone.
- No tracker record has been changed by this repository snapshot.

## Evidence boundary

Read-only ADB inventory on 2026-12-08 confirmed this connected handset reports `SM-S942B`, `m1s`, `s5e9965`, Android 17 / SDK 37 and kernel 6.12. It reported 1080x2340 display geometry with 120 Hz support, ten online CPUs, and Samsung Exynos 2600 graphics driver plumbing. No serial, IMEI, account or location data was collected. The upstream Exynos profile still says no physical `m1s` unit was captured when it was written. Panel/touch part numbers, Wi-Fi/Bluetooth chip, audio codec and iOS guest GPU behavior remain unverified; Android inventory does not prove an iOS boot or guest hardware acceleration.
