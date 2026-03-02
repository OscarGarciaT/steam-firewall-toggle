use std::path::PathBuf;
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ};
use winreg::RegKey;

/// Attempt to find steam.exe by reading the Windows Registry.
/// Tries HKLM (64-bit/WOW6432Node) first, then falls back to HKCU.
pub fn detect_steam_path() -> Option<PathBuf> {
    // Try HKLM\SOFTWARE\WOW6432Node\Valve\Steam -> InstallPath
    if let Some(path) = try_hklm() {
        return Some(path);
    }
    // Fallback: HKCU\SOFTWARE\Valve\Steam -> SteamPath
    try_hkcu()
}

fn try_hklm() -> Option<PathBuf> {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let key = hklm
        .open_subkey_with_flags(r"SOFTWARE\WOW6432Node\Valve\Steam", KEY_READ)
        .ok()?;
    let install: String = key.get_value("InstallPath").ok()?;
    let exe = PathBuf::from(&install).join("steam.exe");
    exe.is_file().then_some(exe)
}

fn try_hkcu() -> Option<PathBuf> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let key = hkcu
        .open_subkey_with_flags(r"SOFTWARE\Valve\Steam", KEY_READ)
        .ok()?;
    let steam_path: String = key.get_value("SteamPath").ok()?;
    let exe = PathBuf::from(&steam_path).join("steam.exe");
    exe.is_file().then_some(exe)
}
