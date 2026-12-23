use std::mem::size_of;
use std::thread;
use std::time::Duration;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::Input::Ime::ImmGetDefaultIMEWnd;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    MapVirtualKeyW, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS,
    KEYEVENTF_KEYUP, KEYEVENTF_SCANCODE, KEYEVENTF_UNICODE, MAPVK_VK_TO_VSC, VIRTUAL_KEY,
    VK_CONTROL, VK_RETURN, VK_V,
};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

const WM_IME_CONTROL: u32 = 0x0283;
const IMC_SETCONVERSIONMODE: usize = 0x0002;

fn make_scancode_input(vk: VIRTUAL_KEY, key_up: bool) -> INPUT {
    let scan = unsafe { MapVirtualKeyW(vk.0 as u32, MAPVK_VK_TO_VSC) as u16 };
    let mut flags = KEYEVENTF_SCANCODE;
    if key_up {
        flags |= KEYEVENTF_KEYUP;
    }
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: scan,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

fn send_single(input: INPUT) {
    unsafe {
        let _ = SendInput(&[input], size_of::<INPUT>() as i32);
    }
}

/// Send Ctrl+V using hardware scan codes with clean inter-key spacing.
pub fn send_ctrl_v(interval_ms: u64) {
    let gap = Duration::from_millis(interval_ms.max(5));
    send_single(make_scancode_input(VK_CONTROL, false));
    thread::sleep(gap);
    send_single(make_scancode_input(VK_V, false));
    thread::sleep(gap);
    send_single(make_scancode_input(VK_V, true));
    thread::sleep(gap);
    send_single(make_scancode_input(VK_CONTROL, true));
}

/// Send Enter using hardware scan code.
pub fn send_enter(interval_ms: u64) {
    let gap = Duration::from_millis(interval_ms.max(5));
    send_single(make_scancode_input(VK_RETURN, false));
    thread::sleep(gap);
    send_single(make_scancode_input(VK_RETURN, true));
}

/// Type UTF-16 code units via KEYEVENTF_UNICODE (fallback for games that disable Ctrl+V).
pub fn send_unicode_text(text: &str, char_delay_ms: u64) {
    let gap = Duration::from_millis(char_delay_ms);
    for unit in text.encode_utf16() {
        let down = INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(0),
                    wScan: unit,
                    dwFlags: KEYEVENTF_UNICODE,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };
        let up = INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(0),
                    wScan: unit,
                    dwFlags: KEYBD_EVENT_FLAGS(KEYEVENTF_UNICODE.0 | KEYEVENTF_KEYUP.0),
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };
        unsafe {
            let _ = SendInput(&[down, up], size_of::<INPUT>() as i32);
        }
        if char_delay_ms > 0 {
            thread::sleep(gap);
        }
    }
}

/// Politely ask a window's default IME to switch to alphanumeric (English) mode
/// using standard Windows messaging (no memory access or DLL injection).
pub fn switch_window_ime_to_english(hwnd: HWND) {
    if hwnd.0.is_null() {
        return;
    }
    unsafe {
        let ime_wnd = ImmGetDefaultIMEWnd(hwnd);
        if !ime_wnd.0.is_null() {
            // Conversion mode 0 = IME_CMODE_ALPHANUMERIC (English)
            let _ = PostMessageW(ime_wnd, WM_IME_CONTROL, WPARAM(IMC_SETCONVERSIONMODE), LPARAM(0));
        }
    }
}
