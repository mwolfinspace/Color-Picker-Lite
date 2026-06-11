use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_WIN, MOD_SHIFT};

pub const HOTKEY_ID: i32 = 1;

pub unsafe fn register_shortcut(hwnd: HWND) -> Result<(), windows::core::Error> {
    RegisterHotKey(
        hwnd,
        HOTKEY_ID,
        HOT_KEY_MODIFIERS(MOD_WIN.0 | MOD_SHIFT.0),
        0x43,
    )?;
    Ok(())
}

pub unsafe fn unregister_shortcut(hwnd: HWND) {
    let _ = UnregisterHotKey(hwnd, HOTKEY_ID);
}
