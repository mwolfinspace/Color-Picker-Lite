use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    AdjustWindowRect, CreateWindowExW, DefWindowProcW, DestroyWindow, GetDlgItem,
    GetSystemMetrics, RegisterClassW, SendMessageW, SetForegroundWindow, SetWindowPos,
    CW_USEDEFAULT, HWND_TOP, HMENU, SM_CXSCREEN, SM_CYSCREEN, SWP_NOACTIVATE, SWP_SHOWWINDOW,
    WINDOW_EX_STYLE, WINDOW_STYLE, WM_CLOSE, WM_COMMAND, WM_CREATE, WNDCLASSW,
    WS_CAPTION, WS_CHILD, WS_GROUP, WS_POPUP, WS_SYSMENU, WS_TABSTOP, WS_VISIBLE,
    BS_AUTORADIOBUTTON, BS_AUTOCHECKBOX, BS_DEFPUSHBUTTON, BS_GROUPBOX,
    BM_GETCHECK, BM_SETCHECK, WM_SETFONT, WM_CTLCOLORSTATIC,
};
use windows::Win32::Graphics::Gdi::{
    CreateFontW, DeleteObject, GetDC, GetDeviceCaps, GetStockObject, LOGPIXELSY,
    SetBkMode, TRANSPARENT, HFONT, HBRUSH, FW_NORMAL, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS,
    CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY, DEFAULT_PITCH, FF_DONTCARE, COLOR_BTNFACE,
    NULL_BRUSH,
};
use windows::Win32::System::WindowsProgramming::MulDiv;
use windows::core::{PCWSTR, w};

use crate::config::ColorFormat;

const ID_FORMAT_HEX: u32 = 2001;
const ID_FORMAT_RGB: u32 = 2002;
const ID_FORMAT_HSL: u32 = 2003;
const ID_FORMAT_CMYK: u32 = 2004;
const ID_HEX_PREFIX: u32 = 2005;
const ID_PLAY_SOUND: u32 = 2006;
const ID_AUTO_START: u32 = 2007;
const ID_OK: u32 = 1;
const ID_CANCEL: u32 = 2;

static mut SETTINGS_HWND: Option<HWND> = None;
static mut SETTINGS_FONT: Option<HFONT> = None;

unsafe fn create_control(
    parent: HWND,
    class: PCWSTR,
    text: PCWSTR,
    style: WINDOW_STYLE,
    id: u32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) -> Option<HWND> {
    let hwnd = CreateWindowExW(
        WINDOW_EX_STYLE(0),
        class,
        text,
        style,
        x,
        y,
        w,
        h,
        parent,
        HMENU(id as usize as *mut core::ffi::c_void),
        GetModuleHandleW(None).unwrap(),
        None,
    )
    .ok();
    
    if let Some(ctl) = hwnd {
        if let Some(font) = SETTINGS_FONT {
            let _ = SendMessageW(ctl, WM_SETFONT, WPARAM(font.0 as usize), LPARAM(1));
        }
    }
    hwnd
}

pub unsafe fn show_settings(owner: HWND) {
    if let Some(hwnd) = SETTINGS_HWND {
        let _ = SetForegroundWindow(hwnd);
        return;
    }

    let hinstance = GetModuleHandleW(None).unwrap();
    let class_name = windows::core::HSTRING::from("ColorPickerLiteSettingsWindow");

    let wc = WNDCLASSW {
        style: Default::default(),
        lpfnWndProc: Some(settings_wndproc),
        hInstance: hinstance.into(),
        lpszClassName: PCWSTR(class_name.as_ptr()),
        hbrBackground: HBRUSH((COLOR_BTNFACE.0 as isize + 1) as *mut core::ffi::c_void),
        ..Default::default()
    };

    RegisterClassW(&wc);

    // Create Font (MS Shell Dlg, 8pt)
    let hdc = GetDC(HWND::default());
    let dpi_y = GetDeviceCaps(hdc, LOGPIXELSY);
    let n_height = -MulDiv(8, dpi_y, 72);
    windows::Win32::Graphics::Gdi::ReleaseDC(HWND::default(), hdc);

    SETTINGS_FONT = Some(CreateFontW(
        n_height, 0, 0, 0, FW_NORMAL.0 as i32, 0, 0, 0, 
        DEFAULT_CHARSET.0 as u32, OUT_DEFAULT_PRECIS.0 as u32, 
        CLIP_DEFAULT_PRECIS.0 as u32, CLEARTYPE_QUALITY.0 as u32, 
        DEFAULT_PITCH.0 as u32 | FF_DONTCARE.0 as u32, 
        w!("MS Shell Dlg")
    ));

    let window_name = windows::core::HSTRING::from("Settings");
    let hwnd = CreateWindowExW(
        WINDOW_EX_STYLE(0),
        PCWSTR(class_name.as_ptr()),
        &window_name,
        WINDOW_STYLE(WS_POPUP.0 | WS_CAPTION.0 | WS_SYSMENU.0),
        CW_USEDEFAULT,
        CW_USEDEFAULT,
        280,
        320, // Increased height for more settings
        owner,
        HMENU::default(),
        hinstance,
        None,
    )
    .expect("Failed to create settings window");

    let mut rect = RECT {
        left: 0,
        top: 0,
        right: 280,
        bottom: 320,
    };
    let _ = AdjustWindowRect(
        &mut rect,
        WINDOW_STYLE(WS_POPUP.0 | WS_CAPTION.0 | WS_SYSMENU.0),
        false,
    );
    let w = rect.right - rect.left;
    let h = rect.bottom - rect.top;
    let cx = GetSystemMetrics(SM_CXSCREEN);
    let cy = GetSystemMetrics(SM_CYSCREEN);
    let _ = SetWindowPos(
        hwnd,
        HWND_TOP,
        (cx - w) / 2,
        (cy - h) / 2,
        w,
        h,
        SWP_NOACTIVATE | SWP_SHOWWINDOW,
    );

    SETTINGS_HWND = Some(hwnd);
}

unsafe extern "system" fn settings_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_CREATE => {
            let btn_class = w!("BUTTON");
            
            // --- Color Format Group ---
            create_control(
                hwnd, btn_class, w!("Color Format"),
                WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | BS_GROUPBOX as u32),
                0, 10, 10, 260, 100
            );

            let formats = ColorFormat::variants();
            let radio_ids = [ID_FORMAT_HEX, ID_FORMAT_RGB, ID_FORMAT_HSL, ID_FORMAT_CMYK];
            let radio_labels = [w!("Hex"), w!("RGB"), w!("HSL"), w!("CMYK")];
            let current_format = crate::config::get_format();

            for (i, fmt) in formats.iter().enumerate() {
                let mut style = WS_CHILD.0 | WS_VISIBLE.0 | BS_AUTORADIOBUTTON as u32;
                if i == 0 { style |= WS_GROUP.0 | WS_TABSTOP.0; }
                
                if let Some(ctl) = create_control(
                    hwnd, btn_class, radio_labels[i],
                    WINDOW_STYLE(style), radio_ids[i],
                    25, 30 + i as i32 * 20, 100, 20
                ) {
                    if *fmt == current_format {
                        SendMessageW(ctl, BM_SETCHECK, WPARAM(1), LPARAM(0));
                    }
                }
            }

            // HEX Prefix (Nested within Format group or separate?)
            // Putting it near HEX radio for clarity
            if let Some(ctl) = create_control(
                hwnd, btn_class, w!("Include '#' in HEX"),
                WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | WS_TABSTOP.0 | BS_AUTOCHECKBOX as u32),
                ID_HEX_PREFIX, 130, 30, 130, 20
            ) {
                if crate::config::get_hex_prefix() {
                    SendMessageW(ctl, BM_SETCHECK, WPARAM(1), LPARAM(0));
                }
            }

            // --- General Settings Group ---
            create_control(
                hwnd, btn_class, w!("General Settings"),
                WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | BS_GROUPBOX as u32),
                0, 10, 120, 260, 100
            );

            if let Some(ctl) = create_control(
                hwnd, btn_class, w!("Play sound on color pick"),
                WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | WS_TABSTOP.0 | BS_AUTOCHECKBOX as u32),
                ID_PLAY_SOUND, 25, 140, 200, 20
            ) {
                if crate::config::get_play_sound() {
                    SendMessageW(ctl, BM_SETCHECK, WPARAM(1), LPARAM(0));
                }
            }

            if let Some(ctl) = create_control(
                hwnd, btn_class, w!("Auto-start with Windows"),
                WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | WS_TABSTOP.0 | BS_AUTOCHECKBOX as u32),
                ID_AUTO_START, 25, 165, 200, 20
            ) {
                if crate::config::get_auto_start() {
                    SendMessageW(ctl, BM_SETCHECK, WPARAM(1), LPARAM(0));
                }
            }

            // --- Buttons ---
            create_control(
                hwnd, btn_class, w!("OK"),
                WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | WS_TABSTOP.0 | BS_DEFPUSHBUTTON as u32),
                ID_OK, 140, 240, 60, 24
            );

            create_control(
                hwnd, btn_class, w!("Cancel"),
                WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | WS_TABSTOP.0),
                ID_CANCEL, 210, 240, 60, 24
            );

            LRESULT(0)
        }
        WM_CTLCOLORSTATIC => {
            let hdc = windows::Win32::Graphics::Gdi::HDC(wparam.0 as *mut core::ffi::c_void);
            SetBkMode(hdc, TRANSPARENT);
            LRESULT(GetStockObject(NULL_BRUSH).0 as isize)
        }
        WM_COMMAND => {
            let id = (wparam.0 & 0xFFFF) as u32;
            match id {
                ID_OK => {
                    let formats = ColorFormat::variants();
                    let radio_ids = [ID_FORMAT_HEX, ID_FORMAT_RGB, ID_FORMAT_HSL, ID_FORMAT_CMYK];
                    for (i, fmt) in formats.iter().enumerate() {
                        if let Ok(ctl) = GetDlgItem(hwnd, radio_ids[i] as _) {
                            let check = SendMessageW(ctl, BM_GETCHECK, WPARAM(0), LPARAM(0));
                            if check.0 == 1 {
                                crate::config::set_format(*fmt);
                                break;
                            }
                        }
                    }
                    if let Ok(ctl) = GetDlgItem(hwnd, ID_HEX_PREFIX as _) {
                        let check = SendMessageW(ctl, BM_GETCHECK, WPARAM(0), LPARAM(0));
                        crate::config::set_hex_prefix(check.0 == 1);
                    }
                    if let Ok(ctl) = GetDlgItem(hwnd, ID_PLAY_SOUND as _) {
                        let check = SendMessageW(ctl, BM_GETCHECK, WPARAM(0), LPARAM(0));
                        crate::config::set_play_sound(check.0 == 1);
                    }
                    if let Ok(ctl) = GetDlgItem(hwnd, ID_AUTO_START as _) {
                        let check = SendMessageW(ctl, BM_GETCHECK, WPARAM(0), LPARAM(0));
                        crate::config::set_auto_start(check.0 == 1);
                    }
                    
                    cleanup_settings();
                    let _ = DestroyWindow(hwnd);
                }
                ID_CANCEL => {
                    cleanup_settings();
                    let _ = DestroyWindow(hwnd);
                }
                _ => {}
            }
            LRESULT(0)
        }
        WM_CLOSE => {
            cleanup_settings();
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe fn cleanup_settings() {
    SETTINGS_HWND = None;
    if let Some(font) = SETTINGS_FONT.take() {
        let _ = DeleteObject(font);
    }
}
