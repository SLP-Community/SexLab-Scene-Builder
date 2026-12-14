use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ThemePref {
    #[default]
    System,
    Light,
    Dark,
}

impl ThemePref {
    pub const ALL: [ThemePref; 3] = [ThemePref::System, ThemePref::Light, ThemePref::Dark];

    pub fn label(self) -> &'static str {
        match self {
            ThemePref::System => "System",
            ThemePref::Light => "Light",
            ThemePref::Dark => "Dark",
        }
    }

    /// Hand the choice to egui. `System` lets egui follow the OS theme itself.
    pub fn apply_theme(self, ctx: &egui::Context) {
        super::style::apply_styling(ctx, self);
    }
}

/// OS dark-mode guess. Used only as egui's fallback when winit has not reported a theme yet.
pub fn system_is_dark() -> bool {
    use std::sync::Mutex;
    use std::time::{Duration, Instant};

    static CACHE: Mutex<Option<(Instant, bool)>> = Mutex::new(None);
    const TTL: Duration = Duration::from_secs(3);

    let mut guard = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((at, dark)) = *guard {
        if at.elapsed() < TTL {
            return dark;
        }
    }
    let dark = dark_from_env();
    *guard = Some((Instant::now(), dark));
    dark
}

/// Read the OS's dark/light preference.
#[cfg(target_os = "windows")]
fn dark_from_env() -> bool {
    use std::ffi::c_void;

    #[link(name = "advapi32")]
    unsafe extern "system" {
        fn RegGetValueW(
            hkey: *mut c_void,
            lp_sub_key: *const u16,
            lp_value: *const u16,
            dw_flags: u32,
            pdw_type: *mut u32,
            pv_data: *mut c_void,
            pcb_data: *mut u32,
        ) -> i32;
    }

    const HKEY_CURRENT_USER: *mut c_void = 0x8000_0001u32 as *mut c_void;
    const RRF_RT_REG_DWORD: u32 = 0x0000_0010;
    const ERROR_SUCCESS: i32 = 0;

    fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    let subkey = to_wide(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
    let value = to_wide("AppsUseLightTheme");
    let mut data: u32 = 1; // assume light if the read fails for any reason
    let mut size: u32 = std::mem::size_of::<u32>() as u32;

    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            &mut data as *mut u32 as *mut c_void,
            &mut size,
        )
    };

    status == ERROR_SUCCESS && data == 0
}

#[cfg(target_os = "macos")]
fn dark_from_env() -> bool {
    std::process::Command::new("defaults")
        .args(["read", "-g", "AppleInterfaceStyle"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().eq_ignore_ascii_case("dark"))
        .unwrap_or(false)
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn dark_from_env() -> bool {
    // Most reliable first: the desktop portal (KDE, GNOME, and most others), then desktop-specific
    // config, then GTK settings, then environment hints.
    linux_portal_dark()
        .or_else(linux_kde_dark)
        .or_else(linux_gsettings_dark)
        .or_else(linux_gtk_ini_dark)
        .or_else(linux_env_dark)
        .unwrap_or(false)
}

/// `org.freedesktop.appearance` / `color-scheme` from the settings portal.
/// 1 = prefer dark, 2 = prefer light, 0 = no preference (treated as "unknown").
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn linux_portal_dark() -> Option<bool> {
    let out = std::process::Command::new("gdbus")
        .args([
            "call",
            "--session",
            "--dest",
            "org.freedesktop.portal.Desktop",
            "--object-path",
            "/org/freedesktop/portal/desktop",
            "--method",
            "org.freedesktop.portal.Settings.Read",
            "org.freedesktop.appearance",
            "color-scheme",
        ])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    // Output looks like `(<<uint32 1>>,)`.
    let text = String::from_utf8_lossy(&out.stdout);
    match text.split("uint32").nth(1)?.trim_start().chars().next()? {
        '1' => Some(true),
        '2' => Some(false),
        _ => None,
    }
}

/// KDE Plasma: judge by the window background colour in `kdeglobals`, falling back to the
/// colour scheme's name.
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn linux_kde_dark() -> Option<bool> {
    let text = std::fs::read_to_string(dirs::config_dir()?.join("kdeglobals")).ok()?;
    let mut in_window_colors = false;
    let mut scheme: Option<String> = None;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_window_colors = line == "[Colors:Window]";
            continue;
        }
        if in_window_colors {
            if let Some(v) = line.strip_prefix("BackgroundNormal=") {
                let mut rgb = v.split(',').filter_map(|p| p.trim().parse::<f32>().ok());
                let (r, g, b) = (rgb.next()?, rgb.next()?, rgb.next()?);
                return Some(0.299 * r + 0.587 * g + 0.114 * b < 128.0);
            }
        } else if let Some(v) = line.strip_prefix("ColorScheme=") {
            scheme = Some(v.to_string());
        }
    }
    scheme.map(|s| s.to_lowercase().contains("dark"))
}

/// GNOME-style settings, also set by many other desktops and by `nwg-look` / `gsettings`.
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn linux_gsettings_dark() -> Option<bool> {
    let get = |key: &str| -> Option<String> {
        let out = std::process::Command::new("gsettings")
            .args(["get", "org.gnome.desktop.interface", key])
            .output()
            .ok()?;
        out.status
            .success()
            .then(|| String::from_utf8_lossy(&out.stdout).to_lowercase())
    };
    if let Some(s) = get("color-scheme") {
        if s.contains("prefer-dark") {
            return Some(true);
        }
        if s.contains("prefer-light") {
            return Some(false);
        }
    }
    get("gtk-theme").map(|s| s.contains("dark"))
}

/// `~/.config/gtk-{4,3}.0/settings.ini`.
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn linux_gtk_ini_dark() -> Option<bool> {
    let base = dirs::config_dir()?;
    for dir in ["gtk-4.0", "gtk-3.0"] {
        let Ok(text) = std::fs::read_to_string(base.join(dir).join("settings.ini")) else {
            continue;
        };
        let mut theme_dark = None;
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let (k, v) = (k.trim(), v.trim().to_lowercase());
            match k {
                "gtk-application-prefer-dark-theme" => {
                    if v == "1" || v == "true" {
                        return Some(true);
                    }
                }
                "gtk-theme-name" => theme_dark = Some(v.contains("dark")),
                _ => {}
            }
        }
        if theme_dark.is_some() {
            return theme_dark;
        }
    }
    None
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn linux_env_dark() -> Option<bool> {
    if std::env::var("GTK_THEME")
        .map(|t| t.to_ascii_lowercase().contains("dark"))
        .unwrap_or(false)
    {
        return Some(true);
    }
    std::env::var("COLORFGBG")
        .ok()
        .and_then(|v| v.split(';').last()?.parse::<u8>().ok())
        .map(|bg| bg < 8)
}
