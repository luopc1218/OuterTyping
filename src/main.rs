#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(windows)]
mod clipboard;
#[cfg(windows)]
mod config;
#[cfg(windows)]
mod input;
#[cfg(windows)]
mod system;
#[cfg(windows)]
mod tray;
#[cfg(windows)]
mod ui;

#[cfg(windows)]
fn main() {
    use windows::core::w;
    use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
    use windows::Win32::System::Threading::CreateMutexW;
    use windows::Win32::UI::HiDpi::{
        SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
    };

    unsafe {
        // Ensure only one instance runs at a time
        let _mutex = CreateMutexW(None, true, w!("Local\\OuterTypingSingleInstanceMutex"));
        if GetLastError() == ERROR_ALREADY_EXISTS {
            return;
        }
        // Per-monitor DPI awareness for crisp text on 2K/4K displays
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }

    let cfg = config::Config::load_or_create();
    ui::run_app(cfg);
}

#[cfg(not(windows))]
fn main() {
    eprintln!("OuterTyping is a Windows-only application. Build with --target x86_64-pc-windows-msvc.");
}
