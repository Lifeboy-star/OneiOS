# s26tool

`s26tool` is the S26 port's small dispatcher for the existing hosted and native debugging CLIs. It forwards arguments and exit status; it does not duplicate their logging, symbolication, USB, image or phone logic.

Build with Rust 1.85 or newer:

```sh
cargo build --release --manifest-path tools/s26tool/Cargo.toml
```

Commands:

- `s26tool hosted <oneios-tool arguments>` calls `oneios-tool` directly.
- `s26tool phone <phone arguments>` calls `oneios-tool phone ...`.
- `s26tool boot-log hosted [arguments]` calls `oneios-tool phone log ...`.
- `s26tool panic [arguments]` calls `oneios-tool log panic ...`.
- `s26tool native <op10tool arguments>` calls `op10tool` directly.
- `s26tool boot-log native [arguments]` calls `op10tool bootlog ...`.
- `s26tool ctl [arguments]` calls `op10tool ctl ...` for its native USB command server.

For the Galaxy S26 SM-S942B, use the hosted path only if an officially supported root path is available. `op10tool` is a reference dispatcher for a future supported native boot path; it does not authorize or imply bootloader unlocking or flashing. Install the upstream tools separately using their documented Cargo commands.
