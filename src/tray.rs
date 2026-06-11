use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM, HINSTANCE};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::{
    NOTIFYICONDATAW, NIM_ADD, NIM_DELETE, NIM_MODIFY, NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP,
    NIIF_INFO, Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, GetCursorPos, LoadIconW,
    PostMessageW, PostQuitMessage, RegisterClassW, SetForegroundWindow, TrackPopupMenu,
    CW_USEDEFAULT, MF_SEPARATOR, MF_STRING, TPM_BOTTOMALIGN, TPM_LEFTALIGN,
    TRACK_POPUP_MENU_FLAGS, WINDOW_EX_STYLE, WINDOW_STYLE, WM_COMMAND, WM_DESTROY, WM_LBUTTONUP,
    WM_RBUTTONUP, WM_USER, WNDCLASSW, HMENU,
};
use windows::core::PCWSTR;

const WM_TRAY_ICON: u32 = WM_USER + 1;
const ID_TRAY_ACTIVATE: u32 = 1001;
const ID_TRAY_SETTINGS: u32 = 1003;
const ID_TRAY_EXIT: u32 = 1002;

static mut MAIN_HWND: Option<HWND> = None;

pub fn get_main_hwnd() -> Option<HWND> {
    unsafe { MAIN_HWND }
}

pub unsafe fn create_background_worker_window(hinstance: HINSTANCE) -> HWND {
    let class_name = windows::core::HSTRING::from("ColorPickerLiteHiddenWindow");

    let wc = WNDCLASSW {
        style: Default::default(),
        lpfnWndProc: Some(hidden_wndproc),
        hInstance: hinstance,
        lpszClassName: PCWSTR(class_name.as_ptr()),
        ..Default::default()
    };

    RegisterClassW(&wc);

    let window_name = windows::core::HSTRING::new();
    let hwnd = CreateWindowExW(
        WINDOW_EX_STYLE(0),
        PCWSTR(class_name.as_ptr()),
        &window_name,
        WINDOW_STYLE(0),
        CW_USEDEFAULT,
        CW_USEDEFAULT,
        CW_USEDEFAULT,
        CW_USEDEFAULT,
        HWND::default(),
        HMENU::default(),
        hinstance,
        None,
    )
    .expect("Failed to create background window");

    MAIN_HWND = Some(hwnd);
    hwnd
}

pub unsafe fn create_system_tray(hwnd: HWND) {
    let hinstance = GetModuleHandleW(None).unwrap();
    let hicon = LoadIconW(hinstance, PCWSTR(1 as _));

    let mut nid = NOTIFYICONDATAW::default();
    nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = 1;
    nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    nid.uCallbackMessage = WM_TRAY_ICON;
    if let Ok(icon) = hicon {
        nid.hIcon = icon;
    }

    let tooltip: Vec<u16> = "Color Picker Lite\0".encode_utf16().collect();
    let len = tooltip.len().min(128);
    nid.szTip[..len].copy_from_slice(&tooltip[..len]);

    let _ = Shell_NotifyIconW(NIM_ADD, &nid);
}

pub unsafe fn show_balloon(hwnd: HWND, title: &str, text: &str) {
    let mut nid = NOTIFYICONDATAW::default();
    nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = 1;
    nid.uFlags = NIF_INFO;

    let title_wide: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
    let len = title_wide.len().min(64);
    nid.szInfoTitle[..len].copy_from_slice(&title_wide[..len]);

    let text_wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let len = text_wide.len().min(256);
    nid.szInfo[..len].copy_from_slice(&text_wide[..len]);

    nid.dwInfoFlags = NIIF_INFO;

    let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
}

pub unsafe fn remove_system_tray(hwnd: HWND) {
    let mut nid = NOTIFYICONDATAW::default();
    nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = 1;
    let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
}

unsafe extern "system" fn hidden_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_TRAY_ICON => {
            match lparam.0 as u32 {
                WM_LBUTTONUP => {
                    crate::picker::activate_picker(hwnd);
                }
                WM_RBUTTONUP => {
                    show_context_menu(hwnd);
                }
                _ => {}
            }
            LRESULT(0)
        }
        WM_COMMAND => {
            let id = (wparam.0 & 0xFFFF) as u32;
            match id {
                ID_TRAY_ACTIVATE => {
                    crate::picker::activate_picker(hwnd);
                }
                ID_TRAY_SETTINGS => {
                    crate::settings::show_settings(hwnd);
                }
                ID_TRAY_EXIT => {
                    remove_system_tray(hwnd);
                    PostQuitMessage(0);
                }
                _ => {}
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            remove_system_tray(hwnd);
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe fn show_context_menu(hwnd: HWND) {
    let hmenu = CreatePopupMenu().expect("Failed to create popup menu");

    let activate_str: Vec<u16> = "Activate Picker\0".encode_utf16().collect();
    AppendMenuW(
        hmenu,
        MF_STRING,
        ID_TRAY_ACTIVATE as usize,
        PCWSTR(activate_str.as_ptr()),
    )
    .ok();

    AppendMenuW(hmenu, MF_SEPARATOR, 0, PCWSTR(std::ptr::null())).ok();

    let settings_str: Vec<u16> = "Settings\0".encode_utf16().collect();
    AppendMenuW(
        hmenu,
        MF_STRING,
        ID_TRAY_SETTINGS as usize,
        PCWSTR(settings_str.as_ptr()),
    )
    .ok();

    AppendMenuW(hmenu, MF_SEPARATOR, 0, PCWSTR(std::ptr::null())).ok();

    let exit_str: Vec<u16> = "Exit\0".encode_utf16().collect();
    AppendMenuW(
        hmenu,
        MF_STRING,
        ID_TRAY_EXIT as usize,
        PCWSTR(exit_str.as_ptr()),
    )
    .ok();

    let mut pt = POINT::default();
    GetCursorPos(&mut pt);

    let _ = SetForegroundWindow(hwnd);
    let _ = TrackPopupMenu(
        hmenu,
        TRACK_POPUP_MENU_FLAGS(TPM_LEFTALIGN.0 | TPM_BOTTOMALIGN.0),
        pt.x,
        pt.y,
        0,
        hwnd,
        None,
    );
    let _ = PostMessageW(hwnd, WM_USER + 2, WPARAM(0), LPARAM(0));
}
