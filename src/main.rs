#![windows_subsystem = "windows"]

mod clipboard;
mod config;
mod hotkey;
mod picker;
mod settings;
mod sound;
mod tray;

use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};
use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, GetMessageW, MSG, WM_HOTKEY, WM_TIMER};

fn main() {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);

        config::init();

        let hinstance = GetModuleHandleW(None).unwrap();
        let main_hwnd = tray::create_background_worker_window(hinstance.into());
        tray::create_system_tray(main_hwnd);

        if let Err(e) = hotkey::register_shortcut(main_hwnd) {
            eprintln!("Failed to register hotkey: {e}");
        }

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            if msg.message == WM_HOTKEY {
                picker::activate_picker(main_hwnd);
                continue;
            }
            if msg.message == WM_TIMER && msg.hwnd == main_hwnd {
                picker::on_timer();
                continue;
            }
            let _ = DispatchMessageW(&msg);
        }
    }
}
