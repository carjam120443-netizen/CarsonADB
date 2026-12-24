# CarsonADB

CarsonADB is an experimental Rust-based ADB-compatible Android device client.

The project currently ships a Windows desktop application and a command-line scaffold. It is designed to communicate with Android's existing `adbd` service; it does **not** replace `adbd`, grant root access, or bypass Android security.

## Windows desktop app

The desktop interface is built with [egui](https://github.com/emilk/egui).

To install a Windows build:

1. Open the repository's **Actions** tab.
2. Select the latest **Build Windows Installer** run.
3. Download the `CarsonADB-Windows-x64-Installer` artifact.
4. Run `CarsonADB-Setup-0.1.0-x64.exe`.

The installer adds CarsonADB to the Start Menu and offers an optional desktop shortcut.

## Build from source

Install stable Rust, then run:

```sh
cargo build
cargo test
cargo run -- version
cargo run -- devices
```

Build the desktop application:

```sh
cargo run --bin carsonadb-app
```

Build the Windows desktop executable:

```powershell
cargo build --release --target x86_64-pc-windows-msvc --bin carsonadb-app
```

## Current implementation status

- Desktop application shell and device-manager interface.
- ADB packet header encoding and decoding.
- Packet checksum and magic validation.
- CLI scaffolding for version, devices, and shell.
- Windows x64 installer pipeline using Inno Setup.

USB device discovery, ADB host negotiation, authentication, and shell services are not implemented yet. The desktop UI reports this honestly and does not display fake device results.

## Planned milestones

1. Implement USB device discovery.
2. Implement ADB transport negotiation and authentication.
3. Implement authenticated shell service support.
4. Add device information and battery diagnostics.
5. Add safe package-management and reboot commands.

## Security

CarsonADB follows Android's normal ADB authorization model. It does not attempt to bypass device authorization, verified boot, or privilege boundaries.

## License

License has not been selected yet.
