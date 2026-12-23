use crate::clipboard::set_clipboard_text;
use crate::config::{parse_hotkey, Config, SendMode};
use crate::input::{
    send_ctrl_v, send_enter, send_unicode_text, switch_window_ime_to_chinese,
    switch_window_ime_to_english, wait_modifiers_released,
};
use crate::system::{is_autostart_enabled, relaunch_as_admin, set_autostart};
use crate::tray::{
    add_tray_icon, create_tray_icon, remove_tray_icon, show_context_menu, show_tray_balloon,
    update_tray_tip, IDM_EXIT, IDM_MODE_COPY_ONLY, IDM_MODE_PASTE, IDM_MODE_UNICODE,
    IDM_OPEN_CONFIG, IDM_RELOAD_CONFIG, IDM_RESET_POSITION, IDM_RESTART_ADMIN, IDM_SHOW,
    IDM_TOGGLE_AUTOSTART, IDM_TOGGLE_AUTO_ENTER, IDM_TOGGLE_SWITCH_EN, IDM_TOGGLE_SWITCH_ZH,
    WM_TRAYICON,
};
use std::ffi::c_void;
use std::mem::size_of;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMSBT_TRANSIENTWINDOW, DWMWA_SYSTEMBACKDROP_TYPE,
    DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
    DWM_SYSTEMBACKDROP_TYPE, DWM_WINDOW_CORNER_PREFERENCE,
};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, CreateFontW, CreatePen, CreateSolidBrush, DeleteObject, DrawTextW, EndPaint,
    FillRect, GetMonitorInfoW, InvalidateRect, MonitorFromPoint, MonitorFromWindow, RoundRect,
    ScreenToClient, SelectObject, SetBkColor, SetBkMode, SetTextColor, CLEARTYPE_QUALITY,
    CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DEFAULT_PITCH, DT_CENTER, DT_SINGLELINE, DT_VCENTER,
    FF_SWISS, FW_NORMAL, FW_SEMIBOLD, HBRUSH, HDC, HFONT, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    MONITOR_DEFAULTTONULL, OUT_DEFAULT_PRECIS, PAINTSTRUCT, PS_SOLID, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
use windows::Win32::UI::Controls::{DRAWITEMSTRUCT, EM_SETCUEBANNER, EM_SETSEL};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, RegisterHotKey, ReleaseCapture, SetFocus, TrackMouseEvent, UnregisterHotKey,
    TME_LEAVE, TRACKMOUSEEVENT, VK_CONTROL, VK_DOWN, VK_ESCAPE, VK_RETURN, VK_UP,
};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass, ShellExecuteW};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetClientRect, GetCursorPos,
    GetForegroundWindow, GetMessageW, GetWindowLongPtrW, GetWindowRect, GetWindowTextLengthW,
    GetWindowTextW, GetWindowThreadProcessId, LoadCursorW, PostMessageW, PostQuitMessage,
    RegisterClassExW, SendMessageW, SetCursor, SetForegroundWindow, SetLayeredWindowAttributes,
    SetWindowLongPtrW, SetWindowPos, SetWindowTextW, ShowWindow, TranslateMessage, BS_OWNERDRAW,
    ES_AUTOHSCROLL, GWLP_USERDATA, HICON, HMENU, HTCAPTION, HWND_TOPMOST, IDC_ARROW, IDC_HAND,
    LWA_ALPHA, MSG, SWP_NOZORDER, SWP_SHOWWINDOW, SW_HIDE, SW_SHOW, WA_INACTIVE, WINDOW_STYLE,
    WM_ACTIVATE, WM_APP, WM_CHAR, WM_COMMAND, WM_CTLCOLOREDIT, WM_DESTROY, WM_DRAWITEM,
    WM_EXITSIZEMOVE, WM_HOTKEY, WM_IME_ENDCOMPOSITION, WM_IME_STARTCOMPOSITION, WM_KEYDOWN,
    WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_MOUSEMOVE, WM_NCLBUTTONDOWN, WM_PAINT,
    WM_RBUTTONUP, WM_SETCURSOR, WM_SETFONT, WNDCLASSEXW, WS_CHILD, WS_EX_LAYERED, WS_EX_TOOLWINDOW,
    WS_EX_TOPMOST, WS_POPUP, WS_VISIBLE,
};

const HOTKEY_ID: i32 = 1;
const ID_EDIT: usize = 2001;
const ID_BTN_SEND: usize = 2002;
const EDIT_SUBCLASS_ID: usize = 1;
const BTN_SUBCLASS_ID: usize = 2;

const WM_SUBMIT_INPUT: u32 = WM_APP + 10;
const WM_CANCEL_INPUT: u32 = WM_APP + 11;
const WM_HISTORY_PREV: u32 = WM_APP + 12;
const WM_HISTORY_NEXT: u32 = WM_APP + 13;
const WM_MOUSELEAVE: u32 = 0x02A3;

static IME_COMPOSING: AtomicBool = AtomicBool::new(false);
static BTN_HOVERED: AtomicBool = AtomicBool::new(false);

// Theme colors (COLORREF is 0x00BBGGRR)
const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    COLORREF((r as u32) | ((g as u32) << 8) | ((b as u32) << 16))
}

const BG_COLOR: COLORREF = rgb(26, 28, 36);
const BORDER_COLOR: COLORREF = rgb(66, 73, 94);
const TEXT_COLOR: COLORREF = rgb(244, 246, 250);
const ACCENT_COLOR: COLORREF = rgb(91, 124, 250);
const ACCENT_HOVER_COLOR: COLORREF = rgb(112, 141, 255);
const ACCENT_ACTIVE_COLOR: COLORREF = rgb(71, 102, 230);
const PILL_BG_COLOR: COLORREF = rgb(40, 44, 58);
const PILL_TEXT_COLOR: COLORREF = rgb(168, 178, 206);

pub struct AppState {
    pub cfg: Config,
    pub hwnd: HWND,
    pub edit_hwnd: HWND,
    pub btn_hwnd: HWND,
    pub tray_icon: Option<HICON>,
    pub prev_game_hwnd: HWND,
    pub visible: bool,
    pub current_dpi: u32,
    pub bg_brush: HBRUSH,
    pub edit_font: HFONT,
    pub ui_font: HFONT,
    pub pill_rect: RECT,
    pub history: Vec<String>,
    pub history_idx: Option<usize>,
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn scale_dpi(val: i32, dpi: u32) -> i32 {
    (val * dpi as i32 + 48) / 96
}

fn point_in_rect(x: i32, y: i32, r: RECT) -> bool {
    x >= r.left && x <= r.right && y >= r.top && y <= r.bottom
}

fn apply_win11_dwm_style(hwnd: HWND) {
    unsafe {
        let dark_mode: i32 = 1;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark_mode as *const _ as *const c_void,
            size_of::<i32>() as u32,
        );

        let corner = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &corner as *const _ as *const c_void,
            size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
        );

        let backdrop = DWMSBT_TRANSIENTWINDOW;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE,
            &backdrop as *const _ as *const c_void,
            size_of::<DWM_SYSTEMBACKDROP_TYPE>() as u32,
        );

        // Subtle dark-glass translucency (95% opacity) compatible with both Win10 and Win11
        let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), 242, LWA_ALPHA);
    }
}

fn create_font(height: i32, weight: i32) -> HFONT {
    unsafe {
        CreateFontW(
            -height,
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            DEFAULT_CHARSET.0 as u32,
            OUT_DEFAULT_PRECIS.0 as u32,
            CLIP_DEFAULT_PRECIS.0 as u32,
            CLEARTYPE_QUALITY.0 as u32,
            (DEFAULT_PITCH.0 | FF_SWISS.0) as u32,
            w!("Microsoft YaHei UI"),
        )
    }
}

fn ensure_dpi_fonts(state: &mut AppState, dpi: u32) {
    if state.current_dpi == dpi {
        return;
    }
    state.current_dpi = dpi;
    let new_edit_font = create_font(scale_dpi(20, dpi), FW_NORMAL.0 as i32);
    let new_ui_font = create_font(scale_dpi(13, dpi), FW_SEMIBOLD.0 as i32);
    unsafe {
        let _ = SendMessageW(
            state.edit_hwnd,
            WM_SETFONT,
            WPARAM(new_edit_font.0 as usize),
            LPARAM(1),
        );
        let _ = SendMessageW(
            state.btn_hwnd,
            WM_SETFONT,
            WPARAM(new_ui_font.0 as usize),
            LPARAM(1),
        );
        let _ = DeleteObject(state.edit_font);
        let _ = DeleteObject(state.ui_font);
    }
    state.edit_font = new_edit_font;
    state.ui_font = new_ui_font;
}

fn force_foreground(target: HWND) {
    if target.0.is_null() {
        return;
    }
    unsafe {
        let fg = GetForegroundWindow();
        if fg == target {
            return;
        }
        let fg_tid = if !fg.0.is_null() {
            GetWindowThreadProcessId(fg, None)
        } else {
            0
        };
        let cur_tid = GetCurrentThreadId();
        if fg_tid != 0 && fg_tid != cur_tid {
            let _ = AttachThreadInput(cur_tid, fg_tid, true);
            let _ = SetForegroundWindow(target);
            let _ = AttachThreadInput(cur_tid, fg_tid, false);
        } else {
            let _ = SetForegroundWindow(target);
        }
    }
}

fn layout_controls(state: &mut AppState) {
    unsafe {
        let dpi = GetDpiForWindow(state.hwnd);
        let dpi = if dpi == 0 { 96 } else { dpi };
        ensure_dpi_fonts(state, dpi);

        let mut rc = RECT::default();
        let _ = GetClientRect(state.hwnd, &mut rc);
        let w = rc.right - rc.left;
        let h = rc.bottom - rc.top;

        let pad_x = scale_dpi(18, dpi);
        let btn_w = scale_dpi(64, dpi);
        let btn_h = scale_dpi(32, dpi);
        let pill_w = scale_dpi(74, dpi);
        let pill_h = scale_dpi(24, dpi);
        let gap = scale_dpi(10, dpi);

        let btn_x = w - pad_x - btn_w;
        let btn_y = (h - btn_h) / 2;

        let pill_x = btn_x - gap - pill_w;
        let pill_y = (h - pill_h) / 2;
        state.pill_rect = RECT {
            left: pill_x,
            top: pill_y,
            right: pill_x + pill_w,
            bottom: pill_y + pill_h,
        };

        let edit_x = pad_x + scale_dpi(6, dpi);
        let edit_h = scale_dpi(26, dpi);
        let edit_y = (h - edit_h) / 2 + scale_dpi(1, dpi);
        let edit_w = (pill_x - gap - edit_x).max(120);

        let _ = SetWindowPos(
            state.edit_hwnd,
            None,
            edit_x,
            edit_y,
            edit_w,
            edit_h,
            SWP_NOZORDER,
        );
        let _ = SetWindowPos(
            state.btn_hwnd,
            None,
            btn_x,
            btn_y,
            btn_w,
            btn_h,
            SWP_NOZORDER,
        );
    }
}

fn resolve_window_position(state: &AppState, bar_w: i32, bar_h: i32) -> (i32, i32) {
    unsafe {
        // Use saved dragged position if it still lands on an active monitor
        if let (Some(px), Some(py)) = (state.cfg.pos_x, state.cfg.pos_y) {
            let center = POINT {
                x: px + bar_w / 2,
                y: py + bar_h / 2,
            };
            if !MonitorFromPoint(center, MONITOR_DEFAULTTONULL).is_invalid() {
                return (px, py);
            }
        }

        // Default: centered horizontally, lower-middle vertically on the game's monitor
        let monitor = MonitorFromWindow(state.prev_game_hwnd, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let _ = GetMonitorInfoW(monitor, &mut mi);
        let work = mi.rcWork;

        let x = work.left + ((work.right - work.left) - bar_w) / 2;
        let y = work.top + ((work.bottom - work.top) * 62) / 100 - bar_h / 2;
        (x, y)
    }
}

fn show_overlay(state: &mut AppState) {
    unsafe {
        if !state.visible {
            let fg = GetForegroundWindow();
            if !fg.0.is_null() && fg != state.hwnd {
                state.prev_game_hwnd = fg;
            }
        }

        let dpi = GetDpiForWindow(state.hwnd);
        let dpi = if dpi == 0 { 96 } else { dpi };
        let bar_w = scale_dpi(state.cfg.width, dpi);
        let bar_h = scale_dpi(state.cfg.height, dpi);
        let (x, y) = resolve_window_position(state, bar_w, bar_h);

        let _ = SetWindowPos(state.hwnd, HWND_TOPMOST, x, y, bar_w, bar_h, SWP_SHOWWINDOW);
        layout_controls(state);

        let empty = to_wide("");
        let _ = SetWindowTextW(state.edit_hwnd, PCWSTR(empty.as_ptr()));
        state.history_idx = None;
        IME_COMPOSING.store(false, Ordering::SeqCst);
        state.visible = true;

        let _ = ShowWindow(state.hwnd, SW_SHOW);
        force_foreground(state.hwnd);
        let _ = SetFocus(state.edit_hwnd);

        if state.cfg.switch_zh_on_open {
            switch_window_ime_to_chinese(state.edit_hwnd);
        }

        let _ = InvalidateRect(state.hwnd, None, true);
    }
}

fn hide_overlay(state: &mut AppState, restore_game_focus: bool) {
    if !state.visible {
        return;
    }
    state.visible = false;
    IME_COMPOSING.store(false, Ordering::SeqCst);
    BTN_HOVERED.store(false, Ordering::SeqCst);
    unsafe {
        let _ = ShowWindow(state.hwnd, SW_HIDE);
        if restore_game_focus && !state.prev_game_hwnd.0.is_null() {
            force_foreground(state.prev_game_hwnd);
        }
    }
}

fn read_edit_text(edit_hwnd: HWND) -> String {
    unsafe {
        let len = GetWindowTextLengthW(edit_hwnd);
        if len <= 0 {
            return String::new();
        }
        let mut buf = vec![0u16; (len + 1) as usize];
        let copied = GetWindowTextW(edit_hwnd, &mut buf);
        String::from_utf16_lossy(&buf[..copied as usize])
    }
}

fn set_edit_text(edit_hwnd: HWND, text: &str) {
    let wide = to_wide(text);
    unsafe {
        let _ = SetWindowTextW(edit_hwnd, PCWSTR(wide.as_ptr()));
        let len = wide.len().saturating_sub(1);
        let _ = SendMessageW(edit_hwnd, EM_SETSEL, WPARAM(len), LPARAM(len as isize));
    }
}

fn submit_input(state: &mut AppState) {
    let text = read_edit_text(state.edit_hwnd);
    if text.trim().is_empty() {
        hide_overlay(state, true);
        return;
    }

    if state.history.last().map(String::as_str) != Some(text.as_str()) {
        state.history.push(text.clone());
        if state.history.len() > 30 {
            state.history.remove(0);
        }
    }
    state.history_idx = None;

    // 1. Always copy to clipboard first and preserve it as a fallback
    let _ = set_clipboard_text(state.hwnd, &text);

    // 2. Hide overlay and restore focus to the game
    let game_hwnd = state.prev_game_hwnd;
    hide_overlay(state, true);

    // 3. Optionally switch game window IME back to English (prevents WASD key-eating)
    if state.cfg.switch_en_on_close {
        switch_window_ime_to_english(game_hwnd);
    }

    // 4. Execute selected delivery strategy after focus-settle & modifier-release wait
    let mode = state.cfg.send_mode;
    let paste_delay = state.cfg.paste_delay_ms;
    let key_interval = state.cfg.key_interval_ms;
    let auto_enter = state.cfg.auto_enter;
    let enter_delay = state.cfg.enter_delay_ms;
    let uni_delay = state.cfg.unicode_char_delay_ms;

    if mode == SendMode::CopyOnly {
        return;
    }

    thread::spawn(move || {
        thread::sleep(Duration::from_millis(paste_delay));
        wait_modifiers_released(150);
        match mode {
            SendMode::Paste => send_ctrl_v(key_interval),
            SendMode::UnicodeType => send_unicode_text(&text, uni_delay),
            SendMode::CopyOnly => return,
        }
        if auto_enter {
            thread::sleep(Duration::from_millis(enter_delay));
            send_enter(key_interval);
        }
    });
}

fn cycle_send_mode(state: &mut AppState) {
    state.cfg.send_mode = match state.cfg.send_mode {
        SendMode::Paste => SendMode::CopyOnly,
        SendMode::CopyOnly => SendMode::UnicodeType,
        SendMode::UnicodeType => SendMode::Paste,
    };
    let _ = state.cfg.save();
    unsafe {
        let _ = InvalidateRect(state.hwnd, None, true);
    }
}

fn register_configured_hotkey(hwnd: HWND, hotkey: &str) -> bool {
    unsafe {
        let _ = UnregisterHotKey(hwnd, HOTKEY_ID);
        let (mods, vk) = parse_hotkey(hotkey);
        RegisterHotKey(hwnd, HOTKEY_ID, mods, vk).is_ok()
    }
}

fn reload_config(state: &mut AppState) {
    let new_cfg = Config::load_or_create();
    let ok = register_configured_hotkey(state.hwnd, &new_cfg.hotkey);
    update_tray_tip(state.hwnd, &new_cfg.hotkey);
    state.cfg = new_cfg;
    unsafe {
        let _ = InvalidateRect(state.hwnd, None, true);
    }
    if ok {
        show_tray_balloon(
            state.hwnd,
            "OuterTyping 配置已重载",
            &format!("当前热键：{} · 模式：{}", state.cfg.hotkey, state.cfg.send_mode.badge_label()),
        );
    } else {
        show_tray_balloon(
            state.hwnd,
            "热键注册冲突",
            &format!("热键 {} 已被其他程序占用，请在 config.toml 中更换。", state.cfg.hotkey),
        );
    }
}

fn navigate_history(state: &mut AppState, prev: bool) {
    if state.history.is_empty() {
        return;
    }
    let next_idx = match (state.history_idx, prev) {
        (None, true) => Some(state.history.len() - 1),
        (None, false) => None,
        (Some(0), true) => Some(0),
        (Some(i), true) => Some(i - 1),
        (Some(i), false) if i + 1 < state.history.len() => Some(i + 1),
        (Some(_), false) => None,
    };
    state.history_idx = next_idx;
    match next_idx {
        Some(i) => set_edit_text(state.edit_hwnd, &state.history[i]),
        None => set_edit_text(state.edit_hwnd, ""),
    }
}

fn open_config_file() {
    let path = Config::config_path();
    let wide_path = to_wide(&path.to_string_lossy());
    unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            PCWSTR(wide_path.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOW,
        );
    }
}

unsafe extern "system" fn edit_subclass_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _uid: usize,
    ref_data: usize,
) -> LRESULT {
    let parent = HWND(ref_data as *mut c_void);
    match msg {
        WM_IME_STARTCOMPOSITION => {
            IME_COMPOSING.store(true, Ordering::SeqCst);
        }
        WM_IME_ENDCOMPOSITION => {
            IME_COMPOSING.store(false, Ordering::SeqCst);
        }
        WM_KEYDOWN => {
            // Do not hijack Enter/Esc/Up/Down while the Chinese IME candidate box is active
            let composing = IME_COMPOSING.load(Ordering::SeqCst);
            let vk = wparam.0 as u16;
            if !composing {
                if vk == VK_RETURN.0 {
                    let _ = PostMessageW(parent, WM_SUBMIT_INPUT, WPARAM(0), LPARAM(0));
                    return LRESULT(0);
                }
                if vk == VK_ESCAPE.0 {
                    let _ = PostMessageW(parent, WM_CANCEL_INPUT, WPARAM(0), LPARAM(0));
                    return LRESULT(0);
                }
                if vk == VK_UP.0 {
                    let _ = PostMessageW(parent, WM_HISTORY_PREV, WPARAM(0), LPARAM(0));
                    return LRESULT(0);
                }
                if vk == VK_DOWN.0 {
                    let _ = PostMessageW(parent, WM_HISTORY_NEXT, WPARAM(0), LPARAM(0));
                    return LRESULT(0);
                }
            }
            if vk == b'A' as u16 && (GetKeyState(VK_CONTROL.0 as i32) as u16 & 0x8000) != 0 {
                let _ = SendMessageW(hwnd, EM_SETSEL, WPARAM(0), LPARAM(-1));
                return LRESULT(0);
            }
        }
        WM_CHAR => {
            if !IME_COMPOSING.load(Ordering::SeqCst)
                && (wparam.0 == 0x0D || wparam.0 == 0x1B || wparam.0 == 0x01)
            {
                return LRESULT(0);
            }
        }
        _ => {}
    }
    DefSubclassProc(hwnd, msg, wparam, lparam)
}

unsafe extern "system" fn btn_subclass_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _uid: usize,
    _ref_data: usize,
) -> LRESULT {
    match msg {
        WM_MOUSEMOVE => {
            if !BTN_HOVERED.swap(true, Ordering::SeqCst) {
                let mut tme = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                let _ = TrackMouseEvent(&mut tme);
                let _ = InvalidateRect(hwnd, None, false);
            }
        }
        WM_MOUSELEAVE => {
            BTN_HOVERED.store(false, Ordering::SeqCst);
            let _ = InvalidateRect(hwnd, None, false);
        }
        WM_SETCURSOR => {
            if let Ok(hand) = LoadCursorW(None, IDC_HAND) {
                SetCursor(hand);
                return LRESULT(1);
            }
        }
        _ => {}
    }
    DefSubclassProc(hwnd, msg, wparam, lparam)
}

unsafe fn get_state<'a>(hwnd: HWND) -> Option<&'a mut AppState> {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppState;
    if ptr.is_null() {
        None
    } else {
        Some(&mut *ptr)
    }
}

unsafe fn paint_window(hwnd: HWND, state: &AppState) {
    let mut ps = PAINTSTRUCT::default();
    let hdc: HDC = BeginPaint(hwnd, &mut ps);
    let mut rc = RECT::default();
    let _ = GetClientRect(hwnd, &mut rc);

    let dpi = GetDpiForWindow(hwnd);
    let dpi = if dpi == 0 { 96 } else { dpi };

    FillRect(hdc, &rc, state.bg_brush);

    // Subtle 1px rounded border
    let border_pen = CreatePen(PS_SOLID, 1, BORDER_COLOR);
    let old_pen = SelectObject(hdc, border_pen);
    let old_brush = SelectObject(hdc, state.bg_brush);
    let _ = RoundRect(
        hdc,
        rc.left,
        rc.top,
        rc.right,
        rc.bottom,
        scale_dpi(12, dpi),
        scale_dpi(12, dpi),
    );
    SelectObject(hdc, old_pen);
    SelectObject(hdc, old_brush);
    let _ = DeleteObject(border_pen);

    // Left accent bar (also acts as visual drag handle)
    let accent_brush = CreateSolidBrush(ACCENT_COLOR);
    let accent_pen = CreatePen(PS_SOLID, 1, ACCENT_COLOR);
    let old_p = SelectObject(hdc, accent_pen);
    let old_b = SelectObject(hdc, accent_brush);
    let bar_x = scale_dpi(12, dpi);
    let bar_w = scale_dpi(3, dpi);
    let bar_y = scale_dpi(15, dpi);
    let _ = RoundRect(
        hdc,
        bar_x,
        bar_y,
        bar_x + bar_w,
        rc.bottom - bar_y,
        bar_w,
        bar_w,
    );
    SelectObject(hdc, old_p);
    SelectObject(hdc, old_b);
    let _ = DeleteObject(accent_brush);
    let _ = DeleteObject(accent_pen);

    // Mode pill badge
    let pill_brush = CreateSolidBrush(PILL_BG_COLOR);
    let pill_pen = CreatePen(PS_SOLID, 1, BORDER_COLOR);
    let old_p2 = SelectObject(hdc, pill_pen);
    let old_b2 = SelectObject(hdc, pill_brush);
    let _ = RoundRect(
        hdc,
        state.pill_rect.left,
        state.pill_rect.top,
        state.pill_rect.right,
        state.pill_rect.bottom,
        scale_dpi(8, dpi),
        scale_dpi(8, dpi),
    );
    SelectObject(hdc, old_p2);
    SelectObject(hdc, old_b2);
    let _ = DeleteObject(pill_brush);
    let _ = DeleteObject(pill_pen);

    let old_font = SelectObject(hdc, state.ui_font);
    SetBkMode(hdc, TRANSPARENT);
    SetTextColor(hdc, PILL_TEXT_COLOR);
    let mut label = to_wide(state.cfg.send_mode.badge_label());
    let label_len = label.len() - 1;
    let mut pill_rc = state.pill_rect;
    DrawTextW(
        hdc,
        &mut label[..label_len],
        &mut pill_rc,
        DT_CENTER | DT_VCENTER | DT_SINGLELINE,
    );
    SelectObject(hdc, old_font);

    let _ = EndPaint(hwnd, &ps);
}

unsafe fn draw_send_button(dis: &DRAWITEMSTRUCT, state: &AppState) {
    let hdc = dis.hDC;
    let rc = dis.rcItem;
    let dpi = GetDpiForWindow(state.hwnd);
    let dpi = if dpi == 0 { 96 } else { dpi };

    FillRect(hdc, &rc, state.bg_brush);

    let is_pressed = (dis.itemState.0 & 0x0001) != 0;
    let is_hovered = BTN_HOVERED.load(Ordering::SeqCst);
    let color = if is_pressed {
        ACCENT_ACTIVE_COLOR
    } else if is_hovered {
        ACCENT_HOVER_COLOR
    } else {
        ACCENT_COLOR
    };

    let brush = CreateSolidBrush(color);
    let pen = CreatePen(PS_SOLID, 1, color);
    let old_b = SelectObject(hdc, brush);
    let old_p = SelectObject(hdc, pen);
    let radius = scale_dpi(8, dpi);
    let _ = RoundRect(hdc, rc.left, rc.top, rc.right, rc.bottom, radius, radius);
    SelectObject(hdc, old_b);
    SelectObject(hdc, old_p);
    let _ = DeleteObject(brush);
    let _ = DeleteObject(pen);

    let old_font = SelectObject(hdc, state.ui_font);
    SetBkMode(hdc, TRANSPARENT);
    SetTextColor(hdc, TEXT_COLOR);
    let mut text = to_wide("发送");
    let text_len = text.len() - 1;
    let mut text_rc = rc;
    DrawTextW(
        hdc,
        &mut text[..text_len],
        &mut text_rc,
        DT_CENTER | DT_VCENTER | DT_SINGLELINE,
    );
    SelectObject(hdc, old_font);
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_HOTKEY => {
            if wparam.0 as i32 == HOTKEY_ID {
                if let Some(state) = get_state(hwnd) {
                    if state.visible {
                        hide_overlay(state, true);
                    } else {
                        show_overlay(state);
                    }
                }
            }
            LRESULT(0)
        }
        WM_SUBMIT_INPUT => {
            if let Some(state) = get_state(hwnd) {
                submit_input(state);
            }
            LRESULT(0)
        }
        WM_CANCEL_INPUT => {
            if let Some(state) = get_state(hwnd) {
                hide_overlay(state, true);
            }
            LRESULT(0)
        }
        WM_HISTORY_PREV => {
            if let Some(state) = get_state(hwnd) {
                navigate_history(state, true);
            }
            LRESULT(0)
        }
        WM_HISTORY_NEXT => {
            if let Some(state) = get_state(hwnd) {
                navigate_history(state, false);
            }
            LRESULT(0)
        }
        WM_ACTIVATE => {
            if (wparam.0 & 0xFFFF) as u32 == WA_INACTIVE {
                if let Some(state) = get_state(hwnd) {
                    hide_overlay(state, false);
                }
            }
            LRESULT(0)
        }
        WM_SETCURSOR => {
            if let Some(state) = get_state(hwnd) {
                let mut pt = POINT::default();
                if GetCursorPos(&mut pt).is_ok() && ScreenToClient(hwnd, &mut pt).as_bool() {
                    if point_in_rect(pt.x, pt.y, state.pill_rect) {
                        if let Ok(hand) = LoadCursorW(None, IDC_HAND) {
                            SetCursor(hand);
                            return LRESULT(1);
                        }
                    }
                }
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_LBUTTONDOWN => {
            if let Some(state) = get_state(hwnd) {
                let x = (lparam.0 & 0xFFFF) as i16 as i32;
                let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
                if point_in_rect(x, y, state.pill_rect) {
                    cycle_send_mode(state);
                } else {
                    // Drag bar to reposition anywhere on screen
                    let _ = ReleaseCapture();
                    let _ = SendMessageW(hwnd, WM_NCLBUTTONDOWN, WPARAM(HTCAPTION as usize), LPARAM(0));
                }
            }
            LRESULT(0)
        }
        WM_EXITSIZEMOVE => {
            if let Some(state) = get_state(hwnd) {
                let mut rc = RECT::default();
                if GetWindowRect(hwnd, &mut rc).is_ok() {
                    state.cfg.pos_x = Some(rc.left);
                    state.cfg.pos_y = Some(rc.top);
                    let _ = state.cfg.save();
                }
            }
            LRESULT(0)
        }
        WM_CTLCOLOREDIT => {
            if let Some(state) = get_state(hwnd) {
                let hdc = HDC(wparam.0 as *mut c_void);
                SetTextColor(hdc, TEXT_COLOR);
                SetBkColor(hdc, BG_COLOR);
                return LRESULT(state.bg_brush.0 as isize);
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_DRAWITEM => {
            if let Some(state) = get_state(hwnd) {
                let dis = &*(lparam.0 as *const DRAWITEMSTRUCT);
                if dis.CtlID as usize == ID_BTN_SEND {
                    draw_send_button(dis, state);
                    return LRESULT(1);
                }
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_PAINT => {
            if let Some(state) = get_state(hwnd) {
                paint_window(hwnd, state);
                return LRESULT(0);
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_TRAYICON => {
            let event = (lparam.0 & 0xFFFF) as u32;
            if let Some(state) = get_state(hwnd) {
                match event {
                    WM_RBUTTONUP => show_context_menu(hwnd, &state.cfg),
                    WM_LBUTTONDBLCLK => show_overlay(state),
                    _ => {}
                }
            }
            LRESULT(0)
        }
        WM_COMMAND => {
            let cmd = wparam.0 & 0xFFFF;
            if let Some(state) = get_state(hwnd) {
                match cmd {
                    ID_BTN_SEND => submit_input(state),
                    IDM_SHOW => show_overlay(state),
                    IDM_MODE_PASTE => {
                        state.cfg.send_mode = SendMode::Paste;
                        let _ = state.cfg.save();
                        let _ = InvalidateRect(hwnd, None, true);
                    }
                    IDM_MODE_COPY_ONLY => {
                        state.cfg.send_mode = SendMode::CopyOnly;
                        let _ = state.cfg.save();
                        let _ = InvalidateRect(hwnd, None, true);
                    }
                    IDM_MODE_UNICODE => {
                        state.cfg.send_mode = SendMode::UnicodeType;
                        let _ = state.cfg.save();
                        let _ = InvalidateRect(hwnd, None, true);
                    }
                    IDM_TOGGLE_AUTO_ENTER => {
                        state.cfg.auto_enter = !state.cfg.auto_enter;
                        let _ = state.cfg.save();
                    }
                    IDM_TOGGLE_SWITCH_ZH => {
                        state.cfg.switch_zh_on_open = !state.cfg.switch_zh_on_open;
                        let _ = state.cfg.save();
                    }
                    IDM_TOGGLE_SWITCH_EN => {
                        state.cfg.switch_en_on_close = !state.cfg.switch_en_on_close;
                        let _ = state.cfg.save();
                    }
                    IDM_RESET_POSITION => {
                        state.cfg.pos_x = None;
                        state.cfg.pos_y = None;
                        let _ = state.cfg.save();
                        show_tray_balloon(hwnd, "OuterTyping", "输入框位置已重置为默认居中。");
                    }
                    IDM_OPEN_CONFIG => open_config_file(),
                    IDM_RELOAD_CONFIG => reload_config(state),
                    IDM_TOGGLE_AUTOSTART => {
                        let next = !is_autostart_enabled();
                        let _ = set_autostart(next);
                    }
                    IDM_RESTART_ADMIN => {
                        if relaunch_as_admin() {
                            let _ = DestroyWindow(hwnd);
                        }
                    }
                    IDM_EXIT => {
                        let _ = DestroyWindow(hwnd);
                    }
                    _ => {}
                }
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            let _ = UnregisterHotKey(hwnd, HOTKEY_ID);
            if let Some(state) = get_state(hwnd) {
                remove_tray_icon(hwnd, state.tray_icon);
                let _ = DeleteObject(state.bg_brush);
                let _ = DeleteObject(state.edit_font);
                let _ = DeleteObject(state.ui_font);
            }
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

pub fn run_app(cfg: Config) {
    unsafe {
        let hinstance: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
        let class_name = w!("OuterTypingOverlayClass");

        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(wnd_proc),
            hInstance: hinstance,
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            lpszClassName: class_name,
            ..Default::default()
        };
        RegisterClassExW(&wc);

        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED,
            class_name,
            w!("OuterTyping"),
            WS_POPUP,
            0,
            0,
            cfg.width,
            cfg.height,
            None,
            None,
            hinstance,
            None,
        )
        .expect("Failed to create overlay window");

        apply_win11_dwm_style(hwnd);

        let dpi = GetDpiForWindow(hwnd);
        let dpi = if dpi == 0 { 96 } else { dpi };

        let edit_font = create_font(scale_dpi(20, dpi), FW_NORMAL.0 as i32);
        let ui_font = create_font(scale_dpi(13, dpi), FW_SEMIBOLD.0 as i32);
        let bg_brush = CreateSolidBrush(BG_COLOR);

        let edit_hwnd = CreateWindowExW(
            Default::default(),
            w!("EDIT"),
            w!(""),
            WS_CHILD | WS_VISIBLE | WINDOW_STYLE(ES_AUTOHSCROLL as u32),
            0,
            0,
            300,
            26,
            hwnd,
            HMENU(ID_EDIT as *mut c_void),
            hinstance,
            None,
        )
        .expect("Failed to create EDIT control");

        let _ = SendMessageW(edit_hwnd, WM_SETFONT, WPARAM(edit_font.0 as usize), LPARAM(1));
        let placeholder = to_wide("输入中文，Enter 发送 · Esc 取消 · ↑↓ 历史");
        let _ = SendMessageW(
            edit_hwnd,
            EM_SETCUEBANNER,
            WPARAM(1),
            LPARAM(placeholder.as_ptr() as isize),
        );
        let _ = SetWindowSubclass(
            edit_hwnd,
            Some(edit_subclass_proc),
            EDIT_SUBCLASS_ID,
            hwnd.0 as usize,
        );

        let btn_hwnd = CreateWindowExW(
            Default::default(),
            w!("BUTTON"),
            w!("发送"),
            WS_CHILD | WS_VISIBLE | WINDOW_STYLE(BS_OWNERDRAW as u32),
            0,
            0,
            64,
            32,
            hwnd,
            HMENU(ID_BTN_SEND as *mut c_void),
            hinstance,
            None,
        )
        .expect("Failed to create Send button");
        let _ = SendMessageW(btn_hwnd, WM_SETFONT, WPARAM(ui_font.0 as usize), LPARAM(1));
        let _ = SetWindowSubclass(btn_hwnd, Some(btn_subclass_proc), BTN_SUBCLASS_ID, 0);

        let tray_icon = create_tray_icon();
        if let Some(icon) = tray_icon {
            add_tray_icon(hwnd, icon, &cfg.hotkey);
        }

        if !register_configured_hotkey(hwnd, &cfg.hotkey) {
            show_tray_balloon(
                hwnd,
                "OuterTyping 热键冲突",
                &format!("默认热键 {} 已被占用，请右键托盘打开 config.toml 修改。", cfg.hotkey),
            );
        }

        let state = Box::new(AppState {
            cfg,
            hwnd,
            edit_hwnd,
            btn_hwnd,
            tray_icon,
            prev_game_hwnd: HWND(std::ptr::null_mut()),
            visible: false,
            current_dpi: dpi,
            bg_brush,
            edit_font,
            ui_font,
            pill_rect: RECT::default(),
            history: Vec::with_capacity(30),
            history_idx: None,
        });
        let state_ptr = Box::into_raw(state);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);

        // Zero-CPU blocking message loop
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        let _ = Box::from_raw(state_ptr);
    }
}
