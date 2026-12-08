# Galaxy S26 SM-S942B port plan

Target: Samsung Galaxy S26 SM-S942B, codename `m1s`, Exynos 2600 / `s5e9965`. The requested compatibility floor is **iOS 16.5**; later guest versions may be considered after that floor is supported. Work is on `port/s26-sm-s942b-exynos`, based on OneiOS `main` at `a172c3081ff33b58392313561361d8b65831b4d4`.

## Current evidence

- On 2026-12-08, read-only ADB inventory returned model `SM-S942B`, device `m1s`, SoC `s5e9965`, Android 17 (SDK 37), and Linux kernel 6.12. The handset matches the requested Exynos target. No serial, IMEI, account or location data was collected or saved.
- Android reports CPUs 0-9 online. The per-core `cpuinfo_max_freq` values group as six at 2.764 GHz, three at 3.264 GHz, and one at 3.801 GHz. `/proc/meminfo` reported `MemTotal` 11,910,616 kB; available memory is transient and was not recorded.
- Android reports a 1080x2340 built-in display and supports 120 Hz; the active mode during the read was 60 Hz. The input list includes `sec_touchscreen` and `sec_touchpad`. These are inventory observations only; no touch events were injected or tested.
- Android exposes `/dev/dri` card and render nodes, devfreq `23400000.sgpu`, and Samsung EGL/Vulkan properties with `com.samsung.pregpudriver.ex2600`. This confirms Android graphics plumbing exists, not that iOS uses it or that a guest GPU path works.
- OneiOS already contains a host profile for `galaxy-s26-exynos` (`m1s`, `s5e9965`), with a 1080x2340@120 fallback, automatic RAM sizing and a software 2D GPU backend. That is host-side integration; this phone has not been booted with it.
- OneiOS `docs/s26.md` describes a separate Snapdragon `SC-51G` run and distinguishes it from the Exynos row. Its results do not prove this target works.
- OneiOS `docs/a56.md` and the A56 profile describe iOS 16.5 (20F66) work on a different Exynos phone. Reuse it as a version-compatibility reference only.
- The tracker slug is `s26`. Its existing boot row is `in-progress` from host-side S26 support and an `SC-51G` claim; the remaining areas are unknown. The catalog does not list SM-S942B yet, so any S26 tracker details must name `m1s` / SM-S942B explicitly.
- Exact panel/touch part numbers, Wi-Fi/Bluetooth component, audio codec, and iOS guest GPU behavior are still unverified.

## Feasibility gate and safety

OneiOS runs XNU as a process on top of One UI and requires a rooted Android host; it is not native Apple firmware. Public reports reviewed during planning say the S26/One UI 8.5 lacks an official bootloader-unlock path. Do not attempt an exploit, unlock, wipe or flash. If an official supported root path is unavailable, limit work to source review and host-side integration.

No Apple restore images, firmware, kernel collections, device trees, logs with personal data or other vendor files belong in GitHub or the tracker. Build any authorized Apple image inputs locally and keep them outside the repository. Ask before any action that wipes or flashes the handset, and before uploading any image or video.

## Bring-up order

1. **Read-only host inventory:** when ADB is available and the phone authorizes USB debugging, capture `ro.product.model`, `ro.product.device`, `ro.soc.model`, build/kernel version, CPU topology, display modes, input nodes, GPU nodes, memory and Android HAL service names. Keep serials and other personal data out of saved or public output.
2. **Memory map and board details:** compare the observed `m1s` values to `profiles/host-galaxy-s26-exynos-s5e9965.toml`, `runtime/bridges/hw/host_device.rs`, `docs/s26.md`, and Android kernel/device-tree sources. Record only deltas supported by the inventory.
3. **Screen and storage:** confirm panel modes, display path, brightness and local image/data storage behavior before any guest launch. Keep the existing One UI data intact.
4. **Touch and buttons:** use the OneiOS input bridge and `oneios-tool`; prove each input path from a device log/capture before marking it working.
5. **GPU acceleration:** begin from the upstream 2D fallback. Inspect the Xclipse 960/amdgpu stack and port references before enabling a 3D path. Do not record a GPU method or frame rate until a phone-side draw is measured.
6. **Wi-Fi and audio:** compare Android HAL and OneiOS bridge/component sources; bring each up separately and keep unsupported modem/cellular behavior unknown.
7. **iOS 16.5 floor:** use the documented 20F66/A56 compatibility work to identify the required guest and kernel components. Maintain a distinct version manifest/profile and never claim S26 compatibility from A56 results.

## Boot logging and central tool

Use the hosted-boot path for Samsung devices that cannot use an officially supported native boot route. Before a first hosted boot, wire in the existing OneiOS first-start diagnosis, blocked-thread and persistent-log kernel facilities described in `kernel/patches/oneios-hosted/README.md`; use `oneios-tool phone log`, `oneios-tool log panic`, `phone pull-log`, and `ioslog` as documented in `tools/oneios-tool/README.md` and `docs/booter.md`.

The central entry point for this port is **`s26tool`** in `tools/s26tool`. It dispatches hosted commands to `oneios-tool` and native reference commands to `op10tool`; it must not duplicate their image, phone, log or panic implementations. For any future officially supported native route, consult `iOSPlus10`'s `README-bootlog.md`, `README-panic.md`, `README-usb.md` and USB UDP logging docs before selecting applicable patches. Do not wire native-only patches into the hosted image.

## First implementation milestone

Keep the inherited `galaxy-s26-exynos` defaults unchanged until read-only handset facts and an iOS 16.5 guest compatibility review identify a justified change. The first implementation commit adds this port plan, the reference snapshot, the tracker skill/rules, and the `s26tool` dispatcher. It does not claim that a guest boots or alter the phone.

## Tracker status policy

The existing S26 tracker boot status must retain its upstream evidence and must not be overwritten as if it were this phone. Only add or change a status after a pushed document, build record or public boot log supports that exact claim. Preferences for `Lifeboy-star/OneiOS s26`: ask before tracker status updates and ask before release/progress posts. Image and video uploads always require separate approval.
