# CarsonADB

A Rust-based, ADB-compatible command-line client.

CarsonADB is intended to communicate with Android devices through the Android Debug Bridge (ADB) protocol. It does **not** replace Android's `adbd` daemon and does not grant root access.

## Current status

**Early foundation / protocol scaffolding.** The project currently includes:

- A command-line interface with `version`, `devices`, and `shell` command scaffolds.
- ADB packet header encoding and decoding.
- Packet checksum and magic validation.
- Unit tests for packet serialization.

USB discovery, host/device connection negotiation, authentication, and shell services are not implemented yet. Consequently, `devices` and `shell` explain that their transport backends are still under development rather than pretending to communicate with a phone.

## Build

Install a current stable Rust toolchain, then run:

```sh
cargo build
cargo test
cargo run -- version
cargo run -- devices
```

## Planned milestones

1. Implement host-side USB device discovery.
2. Implement ADB transport selection and connection negotiation.
3. Implement authenticated shell service support.
4. Add device information and battery diagnostics.
5. Add safe package-management and reboot commands.

## Design notes

- Keep protocol framing separate from USB and command implementations.
- Treat device-provided data as untrusted input.
- Never assume that an ADB shell has root privileges.
- Do not bypass Android security, device authorization, or verified boot.

## License

License has not been selected yet.
