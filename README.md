# Steam Firewall Toggle

<p align="center">
  <img src="assets/logo.svg" alt="Steam Firewall Toggle" width="128"/>
</p>

A Windows utility that toggles Windows Firewall block rules for `steam.exe`. Auto-detects Steam's install path and provides a single toggle button.

## Features

- **Auto-detection** — Finds `steam.exe` from the Windows Registry (HKLM/HKCU)
- **One-click toggle** — Create, enable, and disable firewall block rules instantly
- **Status indicator** — Color-coded status (red = blocked, green = unblocked, gray = no rules)
- **Manual selection** — Browse for `steam.exe` if auto-detection fails
- **Standalone binary** — Single `.exe`, no runtime dependencies (~3.7 MB)

## Usage

1. **Download** or build `steam-firewall-toggle.exe`
2. **Run** — Windows will show a UAC prompt (admin required for firewall rules)
3. **Create Rules** — On first launch, click to create firewall rules (inactive by default)
4. **Block/Unblock** — Toggle the rules on or off with a single click

### Verifying Rules

You can verify the firewall rules in Windows:

```
netsh advfirewall firewall show rule name="Steam Firewall Toggle - Block Inbound"
netsh advfirewall firewall show rule name="Steam Firewall Toggle - Block Outbound"
```

Or open `wf.msc` (Windows Firewall with Advanced Security) and look for rules named "Steam Firewall Toggle".

## Building

Requires [Rust](https://rustup.rs/) on Windows.

```bash
# Release build (optimized, ~3.7 MB)
cargo build --release
```

Binary is at `target/release/steam-firewall-toggle.exe`.

## Project Structure

```
src/
  main.rs       — Entry point, COM init, eframe launch
  app.rs        — Application logic and user interaction
  firewall.rs   — Windows Firewall COM API (INetFwPolicy2)
  registry.rs   — Steam path detection via Windows Registry
build.rs        — Embeds UAC manifest for admin elevation
```

## License

MIT

## Author

**OscarGarciaT**
