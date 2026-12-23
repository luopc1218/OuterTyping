use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, MOD_WIN, VK_F1, VK_F10,
    VK_F11, VK_F12, VK_F2, VK_F3, VK_F4, VK_F5, VK_F6, VK_F7, VK_F8, VK_F9, VK_OEM_3, VK_RETURN,
    VK_SPACE, VK_TAB,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SendMode {
    /// Copy to clipboard, restore game focus, and send Ctrl+V (clipboard preserved as fallback).
    Paste,
    /// Copy to clipboard and restore game focus without any SendInput (maximum anti-cheat safety).
    CopyOnly,
    /// Copy to clipboard, restore game focus, and type characters via KEYEVENTF_UNICODE.
    UnicodeType,
}

impl SendMode {
    pub fn badge_label(self) -> &'static str {
        match self {
            SendMode::Paste => "Ctrl+V",
            SendMode::CopyOnly => "仅复制",
            SendMode::UnicodeType => "逐字输入",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Global hotkey to summon the input bar (default "Alt+~" to avoid Alt+Enter fullscreen conflicts).
    pub hotkey: String,
    /// Strategy used after confirming input.
    pub send_mode: SendMode,
    /// Press Enter automatically after pasting / typing (ignored in CopyOnly mode).
    pub auto_enter: bool,
    /// Switch the OuterTyping input box IME to Chinese when summoned.
    pub switch_zh_on_open: bool,
    /// Switch target game window IME back to English when closing the bar.
    pub switch_en_on_close: bool,
    /// Delay (ms) after restoring game focus before sending Ctrl+V or Unicode keys.
    pub paste_delay_ms: u64,
    /// Interval (ms) between key down / up events.
    pub key_interval_ms: u64,
    /// Delay (ms) before sending the trailing Enter key when auto_enter is enabled.
    pub enter_delay_ms: u64,
    /// Delay (ms) between characters in UnicodeType mode.
    pub unicode_char_delay_ms: u64,
    /// Logical width (at 96 DPI) of the floating input bar.
    pub width: i32,
    /// Logical height (at 96 DPI) of the floating input bar.
    pub height: i32,
    /// Remembered custom screen X coordinate (None = auto-centered on game monitor).
    pub pos_x: Option<i32>,
    /// Remembered custom screen Y coordinate (None = auto lower-middle on game monitor).
    pub pos_y: Option<i32>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            hotkey: "Alt+~".to_string(),
            send_mode: SendMode::Paste,
            auto_enter: false,
            switch_zh_on_open: true,
            switch_en_on_close: true,
            paste_delay_ms: 80,
            key_interval_ms: 15,
            enter_delay_ms: 50,
            unicode_char_delay_ms: 8,
            width: 560,
            height: 56,
            pos_x: None,
            pos_y: None,
        }
    }
}

impl Config {
    /// Resolve portable config path next to the executable, falling back to %APPDATA%.
    pub fn config_path() -> PathBuf {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                let portable = dir.join("config.toml");
                if portable.exists() || is_dir_writable(dir) {
                    return portable;
                }
            }
        }
        if let Ok(appdata) = std::env::var("APPDATA") {
            let dir = PathBuf::from(appdata).join("OuterTyping");
            let _ = fs::create_dir_all(&dir);
            return dir.join("config.toml");
        }
        PathBuf::from("config.toml")
    }

    pub fn load_or_create() -> Self {
        let path = Self::config_path();
        if let Ok(content) = fs::read_to_string(&path) {
            if let Ok(cfg) = toml::from_str::<Config>(&content) {
                return cfg;
            }
        }
        let cfg = Config::default();
        let _ = cfg.save();
        cfg
    }

    pub fn save(&self) -> std::io::Result<()> {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let body = toml::to_string_pretty(self).unwrap_or_default();
        let header = "# OuterTyping 配置文件\n\
# hotkey 示例: \"Alt+~\", \"Ctrl+~\", \"Alt+Space\", \"Alt+T\", \"Ctrl+Shift+T\"\n\
# send_mode 可选: \"paste\" (复制+Ctrl+V), \"copy_only\" (仅复制), \"unicode_type\" (逐字输入)\n\n";
        fs::write(path, format!("{header}{body}"))
    }
}

fn is_dir_writable(dir: &std::path::Path) -> bool {
    let probe = dir.join(".outer_typing_write_probe");
    if fs::write(&probe, b"").is_ok() {
        let _ = fs::remove_file(&probe);
        true
    } else {
        false
    }
}

/// Parse a human-readable hotkey string into Win32 modifiers and virtual-key code.
/// Falls back to Alt+~ if the string is invalid.
pub fn parse_hotkey(spec: &str) -> (HOT_KEY_MODIFIERS, u32) {
    let mut mods = MOD_NOREPEAT;
    let mut vk: Option<u32> = None;

    for raw in spec.split('+') {
        let token = raw.trim().to_ascii_uppercase();
        match token.as_str() {
            "ALT" => mods |= MOD_ALT,
            "CTRL" | "CONTROL" => mods |= MOD_CONTROL,
            "SHIFT" => mods |= MOD_SHIFT,
            "WIN" | "SUPER" => mods |= MOD_WIN,
            "ENTER" | "RETURN" => vk = Some(VK_RETURN.0 as u32),
            "SPACE" => vk = Some(VK_SPACE.0 as u32),
            "TAB" => vk = Some(VK_TAB.0 as u32),
            "~" | "`" | "TILDE" | "GRAVE" => vk = Some(VK_OEM_3.0 as u32),
            "F1" => vk = Some(VK_F1.0 as u32),
            "F2" => vk = Some(VK_F2.0 as u32),
            "F3" => vk = Some(VK_F3.0 as u32),
            "F4" => vk = Some(VK_F4.0 as u32),
            "F5" => vk = Some(VK_F5.0 as u32),
            "F6" => vk = Some(VK_F6.0 as u32),
            "F7" => vk = Some(VK_F7.0 as u32),
            "F8" => vk = Some(VK_F8.0 as u32),
            "F9" => vk = Some(VK_F9.0 as u32),
            "F10" => vk = Some(VK_F10.0 as u32),
            "F11" => vk = Some(VK_F11.0 as u32),
            "F12" => vk = Some(VK_F12.0 as u32),
            s if s.len() == 1 => {
                let b = s.as_bytes()[0];
                if b.is_ascii_alphanumeric() {
                    vk = Some(b as u32);
                }
            }
            _ => {}
        }
    }

    match vk {
        Some(code) => (mods, code),
        None => (MOD_ALT | MOD_NOREPEAT, VK_OEM_3.0 as u32),
    }
}
