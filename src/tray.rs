use crate::config::{Config, SendMode};
use crate::system::{is_autostart_enabled, is_elevated};
use std::mem::size_of;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::Graphics::Gdi::{
    CreateBitmap, CreateDIBSection, DeleteObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
    DIB_RGB_COLORS, HBITMAP,
};
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIIF_INFO, NIM_ADD, NIM_DELETE,
    NIM_MODIFY, NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreateIconIndirect, CreatePopupMenu, DestroyIcon, DestroyMenu, GetCursorPos,
    SetForegroundWindow, TrackPopupMenu, HICON, ICONINFO, MF_CHECKED, MF_GRAYED, MF_SEPARATOR,
    MF_STRING, MF_UNCHECKED, TPM_BOTTOMALIGN, TPM_LEFTALIGN, WM_APP,
};

pub const WM_TRAYICON: u32 = WM_APP + 1;
pub const TRAY_ICON_ID: u32 = 1;

pub const IDM_SHOW: usize = 1001;
pub const IDM_MODE_PASTE: usize = 1002;
pub const IDM_MODE_COPY_ONLY: usize = 1003;
pub const IDM_MODE_UNICODE: usize = 1004;
pub const IDM_TOGGLE_AUTO_ENTER: usize = 1005;
pub const IDM_TOGGLE_SWITCH_ZH: usize = 1006;
pub const IDM_TOGGLE_SWITCH_EN: usize = 1007;
pub const IDM_RESET_POSITION: usize = 1008;
pub const IDM_OPEN_CONFIG: usize = 1009;
pub const IDM_RELOAD_CONFIG: usize = 1010;
pub const IDM_TOGGLE_AUTOSTART: usize = 1011;
pub const IDM_RESTART_ADMIN: usize = 1012;
pub const IDM_EXIT: usize = 1013;

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn write_wide_slice(dst: &mut [u16], text: &str) {
    let wide: Vec<u16> = text.encode_utf16().collect();
    let max_len = dst.len().saturating_sub(1);
    let copy_len = wide.len().min(max_len);
    dst[..copy_len].copy_from_slice(&wide[..copy_len]);
    dst[copy_len] = 0;
}

/// Generate a crisp 32x32 rounded-square indigo tray icon in memory.
pub fn create_tray_icon() -> Option<HICON> {
    const SIZE: i32 = 32;
    let mut bmi = BITMAPINFO::default();
    bmi.bmiHeader = BITMAPINFOHEADER {
        biSize: size_of::<BITMAPINFOHEADER>() as u32,
        biWidth: SIZE,
        biHeight: -SIZE,
        biPlanes: 1,
        biBitCount: 32,
        biCompression: BI_RGB.0,
        ..Default::default()
    };

    unsafe {
        let mut bits: *mut std::ffi::c_void = std::ptr::null_mut();
        let hbm_color: HBITMAP =
            CreateDIBSection(None, &bmi, DIB_RGB_COLORS, &mut bits, None, 0).ok()?;
        if bits.is_null() {
            let _ = DeleteObject(hbm_color);
            return None;
        }

        let pixels = std::slice::from_raw_parts_mut(bits as *mut u32, (SIZE * SIZE) as usize);
        for y in 0..SIZE {
            for x in 0..SIZE {
                let idx = (y * SIZE + x) as usize;
                let dx = (x - 15).abs().max(0);
                let dy = (y - 15).abs().max(0);
                let in_box = x >= 2 && x < 30 && y >= 2 && y < 30;
                let corner_cut =
                    dx > 10 && dy > 10 && (dx - 10) * (dx - 10) + (dy - 10) * (dy - 10) > 16;

                if in_box && !corner_cut {
                    let is_top_bar = (8..=11).contains(&y) && (9..=22).contains(&x);
                    let is_stem = (11..=23).contains(&y) && (14..=17).contains(&x);
                    if is_top_bar || is_stem {
                        pixels[idx] = 0xFFFFFFFF;
                    } else {
                        let r = (91 - (y * 24 / SIZE)) as u32;
                        let g = (124 - (y * 27 / SIZE)) as u32;
                        let b = (250 - (y * 12 / SIZE)) as u32;
                        pixels[idx] = (0xFF << 24) | (r << 16) | (g << 8) | b;
                    }
                } else {
                    pixels[idx] = 0x00000000;
                }
            }
        }

        let hbm_mask = CreateBitmap(SIZE, SIZE, 1, 1, None);
        let icon_info = ICONINFO {
            fIcon: true.into(),
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: hbm_mask,
            hbmColor: hbm_color,
        };
        let icon = CreateIconIndirect(&icon_info).ok();
        let _ = DeleteObject(hbm_color);
        let _ = DeleteObject(hbm_mask);
        icon
    }
}

fn format_tip(hotkey: &str) -> String {
    if is_elevated() {
        format!("OuterTyping ({hotkey}) [管理员]")
    } else {
        format!("OuterTyping ({hotkey})")
    }
}

pub fn add_tray_icon(hwnd: HWND, icon: HICON, hotkey: &str) {
    let mut nid = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_ICON_ID,
        uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
        uCallbackMessage: WM_TRAYICON,
        hIcon: icon,
        ..Default::default()
    };
    write_wide_slice(&mut nid.szTip, &format_tip(hotkey));
    unsafe {
        let _ = Shell_NotifyIconW(NIM_ADD, &nid);
    }
}

pub fn update_tray_tip(hwnd: HWND, hotkey: &str) {
    let mut nid = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_ICON_ID,
        uFlags: NIF_TIP,
        ..Default::default()
    };
    write_wide_slice(&mut nid.szTip, &format_tip(hotkey));
    unsafe {
        let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
    }
}

pub fn show_tray_balloon(hwnd: HWND, title: &str, message: &str) {
    let mut nid = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_ICON_ID,
        uFlags: NIF_INFO,
        dwInfoFlags: NIIF_INFO,
        ..Default::default()
    };
    write_wide_slice(&mut nid.szInfoTitle, title);
    write_wide_slice(&mut nid.szInfo, message);
    unsafe {
        let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
    }
}

pub fn remove_tray_icon(hwnd: HWND, icon: Option<HICON>) {
    let nid = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_ICON_ID,
        ..Default::default()
    };
    unsafe {
        let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
        if let Some(h) = icon {
            let _ = DestroyIcon(h);
        }
    }
}

pub fn show_context_menu(hwnd: HWND, cfg: &Config) {
    unsafe {
        let Ok(menu) = CreatePopupMenu() else {
            return;
        };

        let elevated = is_elevated();
        let autostart = is_autostart_enabled();

        let show_label = to_wide(&format!("打开输入框 ({})", cfg.hotkey));
        let paste_label = to_wide("模式：自动粘贴 (Ctrl+V · 推荐)");
        let copy_label = to_wide("模式：纯剪贴板安全模式 (零模拟按键)");
        let uni_label = to_wide("模式：逐字输入 (禁用粘贴游戏兜底)");
        let auto_enter_label = to_wide("粘贴后自动按回车发送");
        let switch_zh_label = to_wide("唤出时自动切中文输入法");
        let switch_en_label = to_wide("切回游戏自动切英文输入法");
        let reset_pos_label = to_wide("重置输入框位置（居中）");
        let config_label = to_wide("打开配置文件 (config.toml)");
        let reload_label = to_wide("重新加载配置");
        let autostart_label = to_wide("开机自启动");
        let admin_label = to_wide(if elevated {
            "当前已为管理员权限"
        } else {
            "以管理员权限重启"
        });
        let exit_label = to_wide("退出 OuterTyping");

        let flag = |cond: bool| {
            if cond {
                MF_STRING | MF_CHECKED
            } else {
                MF_STRING | MF_UNCHECKED
            }
        };

        let _ = AppendMenuW(menu, MF_STRING, IDM_SHOW, PCWSTR(show_label.as_ptr()));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());

        let _ = AppendMenuW(
            menu,
            flag(cfg.send_mode == SendMode::Paste),
            IDM_MODE_PASTE,
            PCWSTR(paste_label.as_ptr()),
        );
        let _ = AppendMenuW(
            menu,
            flag(cfg.send_mode == SendMode::CopyOnly),
            IDM_MODE_COPY_ONLY,
            PCWSTR(copy_label.as_ptr()),
        );
        let _ = AppendMenuW(
            menu,
            flag(cfg.send_mode == SendMode::UnicodeType),
            IDM_MODE_UNICODE,
            PCWSTR(uni_label.as_ptr()),
        );
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());

        let _ = AppendMenuW(
            menu,
            flag(cfg.auto_enter),
            IDM_TOGGLE_AUTO_ENTER,
            PCWSTR(auto_enter_label.as_ptr()),
        );
        let _ = AppendMenuW(
            menu,
            flag(cfg.switch_zh_on_open),
            IDM_TOGGLE_SWITCH_ZH,
            PCWSTR(switch_zh_label.as_ptr()),
        );
        let _ = AppendMenuW(
            menu,
            flag(cfg.switch_en_on_close),
            IDM_TOGGLE_SWITCH_EN,
            PCWSTR(switch_en_label.as_ptr()),
        );
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());

        let _ = AppendMenuW(
            menu,
            MF_STRING,
            IDM_RESET_POSITION,
            PCWSTR(reset_pos_label.as_ptr()),
        );
        let _ = AppendMenuW(
            menu,
            MF_STRING,
            IDM_OPEN_CONFIG,
            PCWSTR(config_label.as_ptr()),
        );
        let _ = AppendMenuW(
            menu,
            MF_STRING,
            IDM_RELOAD_CONFIG,
            PCWSTR(reload_label.as_ptr()),
        );
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());

        let _ = AppendMenuW(
            menu,
            flag(autostart),
            IDM_TOGGLE_AUTOSTART,
            PCWSTR(autostart_label.as_ptr()),
        );
        let admin_flags = if elevated {
            MF_STRING | MF_GRAYED
        } else {
            MF_STRING
        };
        let _ = AppendMenuW(menu, admin_flags, IDM_RESTART_ADMIN, PCWSTR(admin_label.as_ptr()));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());

        let _ = AppendMenuW(menu, MF_STRING, IDM_EXIT, PCWSTR(exit_label.as_ptr()));

        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let _ = SetForegroundWindow(hwnd);
        let _ = TrackPopupMenu(menu, TPM_LEFTALIGN | TPM_BOTTOMALIGN, pt.x, pt.y, 0, hwnd, None);
        let _ = DestroyMenu(menu);
    }
}
