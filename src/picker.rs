use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, WPARAM, HINSTANCE};
use windows::Win32::Graphics::Gdi::{
    BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC,
    GetPixel, GetStockObject, PatBlt, ReleaseDC, SelectObject, SetBkMode, SetStretchBltMode,
    SetTextColor, StretchBlt, TextOutW, BACKGROUND_MODE, BLACKNESS, COLORONCOLOR, GET_STOCK_OBJECT_FLAGS,
    PATINVERT, SRCCOPY,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, CreateWindowExW, DefWindowProcW, GetCursorPos, KillTimer,
    LoadCursorW, RegisterClassW, SetTimer, SetWindowPos, ShowWindow, CS_HREDRAW, CS_VREDRAW,
    CW_USEDEFAULT, HHOOK, IDC_CROSS, MSLLHOOKSTRUCT, SW_HIDE, SWP_NOACTIVATE, SWP_NOSIZE,
    SetWindowsHookExW, UnhookWindowsHookEx, WINDOW_EX_STYLE, WH_MOUSE_LL, WM_DESTROY,
    WM_ERASEBKGND, WM_PAINT, WNDCLASSW, WS_POPUP, SW_SHOWNA, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    WS_EX_TOPMOST, HMENU,
};
use windows::core::PCWSTR;
use std::sync::Mutex;

use crate::clipboard;

const LOUPE_WIDTH: i32 = 162;
const LOUPE_HEIGHT: i32 = 188;
const ZOOM_FACTOR: i32 = 10;
const GRID_SIZE: i32 = 15;
const ZOOM_SIZE: i32 = GRID_SIZE * ZOOM_FACTOR;
const MARGIN: i32 = 6;
const TIMER_ID: usize = 100;

struct SendHwnd(HWND);
unsafe impl Send for SendHwnd {}
unsafe impl Sync for SendHwnd {}

struct SendHook(HHOOK);
unsafe impl Send for SendHook {}
unsafe impl Sync for SendHook {}

static MOUSE_HOOK: Mutex<Option<SendHook>> = Mutex::new(None);
static LOUPE_HWND: Mutex<Option<SendHwnd>> = Mutex::new(None);
static IS_ACTIVE: Mutex<bool> = Mutex::new(false);

fn colorref(r: u8, g: u8, b: u8) -> COLORREF {
    COLORREF(b as u32 | ((g as u32) << 8) | ((r as u32) << 16))
}

pub unsafe fn activate_picker(main_hwnd: HWND) {
    let mut active = IS_ACTIVE.lock().unwrap();
    if *active {
        return;
    }

    let hwnd_loupe = {
        let mut loupe = LOUPE_HWND.lock().unwrap();
        if loupe.is_none() {
            *loupe = Some(SendHwnd(create_loupe_window()));
        }
        loupe.as_ref().unwrap().0
    };

    let hook = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook_callback), None, 0);
    if let Ok(hook) = hook {
        *MOUSE_HOOK.lock().unwrap() = Some(SendHook(hook));
    } else {
        return;
    }

    let mut pt = POINT::default();
    let _ = GetCursorPos(&mut pt);
    let _ = SetWindowPos(
        hwnd_loupe,
        HWND::default(),
        pt.x + 15,
        pt.y + 15,
        LOUPE_WIDTH,
        LOUPE_HEIGHT,
        SWP_NOACTIVATE,
    );
    ShowWindow(hwnd_loupe, SW_SHOWNA);
    update_loupe(hwnd_loupe, pt);

    let _ = SetTimer(main_hwnd, TIMER_ID, 16, None);

    *active = true;
}

pub unsafe fn deactivate_picker() {
    let mut active = IS_ACTIVE.lock().unwrap();
    if !*active {
        return;
    }

    if let Some(hook) = MOUSE_HOOK.lock().unwrap().take() {
        let _ = UnhookWindowsHookEx(hook.0);
    }

    if let Some(hwnd) = LOUPE_HWND.lock().unwrap().as_ref() {
        ShowWindow(hwnd.0, SW_HIDE);
    }

    if let Some(main_hwnd) = crate::tray::get_main_hwnd() {
        let _ = KillTimer(main_hwnd, TIMER_ID);
    }

    *active = false;
}

pub fn is_active() -> bool {
    *IS_ACTIVE.lock().unwrap()
}

pub unsafe fn on_timer() {
    if !is_active() {
        return;
    }

    let mut pt = POINT::default();
    let _ = GetCursorPos(&mut pt);

    if GetAsyncKeyState(27) as u16 & 0x8001 != 0 {
        deactivate_picker();
        return;
    }

    if let Some(hwnd_loupe) = LOUPE_HWND.lock().unwrap().as_ref() {
        update_loupe(hwnd_loupe.0, pt);
    }
}

unsafe fn update_loupe(hwnd: HWND, pt: POINT) {
    let hdc_screen = GetDC(HWND::default());
    if hdc_screen.is_invalid() {
        return;
    }

    let hdc_mem = CreateCompatibleDC(hdc_screen);

    let hbitmap = CreateCompatibleBitmap(hdc_screen, LOUPE_WIDTH, LOUPE_HEIGHT);
    SelectObject(hdc_mem, hbitmap);

    PatBlt(hdc_mem, 0, 0, LOUPE_WIDTH, LOUPE_HEIGHT, BLACKNESS);

    SetStretchBltMode(hdc_mem, COLORONCOLOR);
    let _ = StretchBlt(
        hdc_mem,
        MARGIN,
        MARGIN,
        ZOOM_SIZE,
        ZOOM_SIZE,
        hdc_screen,
        pt.x - GRID_SIZE / 2,
        pt.y - GRID_SIZE / 2,
        GRID_SIZE,
        GRID_SIZE,
        SRCCOPY,
    );

    let pixel = GetPixel(hdc_screen, pt.x, pt.y).0;
    let r = (pixel & 0xFF) as u8;
    let g = ((pixel >> 8) & 0xFF) as u8;
    let b = ((pixel >> 16) & 0xFF) as u8;

    ReleaseDC(HWND::default(), hdc_screen);

    let cx = MARGIN + ZOOM_SIZE / 2;
    let cy = MARGIN + ZOOM_SIZE / 2;

    let crosshair_size = 15;
    let _ = PatBlt(hdc_mem, cx - 1, cy - crosshair_size, 3, crosshair_size * 2 + 1, PATINVERT);
    let _ = PatBlt(hdc_mem, cx - crosshair_size, cy - 1, crosshair_size * 2 + 1, 3, PATINVERT);

    let box_size = ZOOM_FACTOR;
    let bx = cx - box_size / 2;
    let by = cy - box_size / 2;
    let _ = PatBlt(hdc_mem, bx, by, box_size, 1, PATINVERT);
    let _ = PatBlt(hdc_mem, bx, by + box_size - 1, box_size, 1, PATINVERT);
    let _ = PatBlt(hdc_mem, bx, by, 1, box_size, PATINVERT);
    let _ = PatBlt(hdc_mem, bx + box_size - 1, by, 1, box_size, PATINVERT);

    let text = format!("#{:02X}{:02X}{:02X}  RGB({},{},{})", r, g, b, r, g, b);
    let text_wide: Vec<u16> = text.encode_utf16().collect();

    SetBkMode(hdc_mem, BACKGROUND_MODE(1));
    SetTextColor(hdc_mem, colorref(255, 255, 255));

    let hfont = GetStockObject(GET_STOCK_OBJECT_FLAGS(17));
    SelectObject(hdc_mem, hfont);
    let _ = TextOutW(hdc_mem, MARGIN, MARGIN + ZOOM_SIZE + 4, &text_wide);

    let border = 2;
    let _ = PatBlt(hdc_mem, 0, 0, LOUPE_WIDTH, border, BLACKNESS);
    let _ = PatBlt(hdc_mem, 0, LOUPE_HEIGHT - border, LOUPE_WIDTH, border, BLACKNESS);
    let _ = PatBlt(hdc_mem, 0, 0, border, LOUPE_HEIGHT, BLACKNESS);
    let _ = PatBlt(hdc_mem, LOUPE_WIDTH - border, 0, border, LOUPE_HEIGHT, BLACKNESS);

    let hdc_wnd = GetDC(hwnd);
    let _ = BitBlt(hdc_wnd, 0, 0, LOUPE_WIDTH, LOUPE_HEIGHT, hdc_mem, 0, 0, SRCCOPY);
    ReleaseDC(hwnd, hdc_wnd);

    let _ = DeleteObject(hbitmap);
    let _ = DeleteDC(hdc_mem);

    let _ = SetWindowPos(
        hwnd,
        HWND::default(),
        pt.x + 16,
        pt.y + 16,
        0,
        0,
        SWP_NOSIZE | SWP_NOACTIVATE,
    );
}

unsafe extern "system" fn mouse_hook_callback(
    code: i32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if code >= 0 {
        let msg = wparam.0 as u32;
        let hook_struct = &*(lparam.0 as *const MSLLHOOKSTRUCT);
        let pt = hook_struct.pt;

        if msg == 0x0201 { // WM_LBUTTONDOWN
            let hdc = GetDC(HWND::default());
            let pixel = GetPixel(hdc, pt.x, pt.y).0;
            ReleaseDC(HWND::default(), hdc);

            let r = (pixel & 0xFF) as u8;
            let g = ((pixel >> 8) & 0xFF) as u8;
            let b = ((pixel >> 16) & 0xFF) as u8;

            let fmt = crate::config::get_format();
            clipboard::copy_to_clipboard(r, g, b, fmt);

            if crate::config::get_play_sound() {
                crate::sound::beep();
            }

            let color_text = format!("#{:02X}{:02X}{:02X} copied", r, g, b);
            if let Some(hwnd) = crate::tray::get_main_hwnd() {
                crate::tray::show_balloon(hwnd, "Color Picker Lite", &color_text);
            }

            deactivate_picker();
            return LRESULT(1);
        } else if msg == 0x0204 { // WM_RBUTTONDOWN
            deactivate_picker();
            return LRESULT(1);
        } else if msg == 0x0200 { // WM_MOUSEMOVE
            if is_active() {
                if let Some(hwnd_loupe) = LOUPE_HWND.lock().unwrap().as_ref() {
                    update_loupe(hwnd_loupe.0, pt);
                }
            }
        }
    }
    CallNextHookEx(HHOOK::default(), code, wparam, lparam)
}

unsafe fn create_loupe_window() -> HWND {
    let hinstance = GetModuleHandleW(None).unwrap();
    let class_name = windows::core::HSTRING::from("ColorPickerLiteLoupeWindow");

    let wc = WNDCLASSW {
        style: CS_HREDRAW | CS_VREDRAW,
        lpfnWndProc: Some(loupe_wndproc),
        hInstance: hinstance.into(),
        hCursor: LoadCursorW(HINSTANCE::default(), IDC_CROSS).unwrap_or_default(),
        lpszClassName: PCWSTR(class_name.as_ptr()),
        ..Default::default()
    };

    RegisterClassW(&wc);

    let window_name = windows::core::HSTRING::new();
    let hwnd = CreateWindowExW(
        WINDOW_EX_STYLE(WS_EX_TOPMOST.0 | WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0),
        PCWSTR(class_name.as_ptr()),
        &window_name,
        WS_POPUP,
        CW_USEDEFAULT,
        CW_USEDEFAULT,
        LOUPE_WIDTH,
        LOUPE_HEIGHT,
        HWND::default(),
        HMENU::default(),
        hinstance,
        None,
    )
    .expect("Failed to create loupe window");
    hwnd
}

unsafe extern "system" fn loupe_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_PAINT | WM_ERASEBKGND => LRESULT(1),
        WM_DESTROY => {
            let _ = LOUPE_HWND.lock().map(|mut h| *h = None);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
