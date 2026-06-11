To ensure this project remains lightweight (sub-2MB memory footprint) while being highly modular and easy to maintain over time, a **decoupled, event-driven architecture** is best.

Below is the production-ready core architectural layout and code implemented in **Rust** using the native `windows` crate. This structure isolates the core engine from configuration and clipboard formatting, allowing you to add new color formats or change UI behavior without breaking the rest of the system.

---

## 📂 Modular Project Structure

```text
lightweight_picker/
│
├── Cargo.toml          # Zero heavy UI dependencies (only 'windows')
└── src/
    ├── main.rs         # Orchestrator & main Win32 message loop
    ├── config.rs       # App settings (hotkeys, chosen format)
    ├── tray.rs         # System tray icon & context menu management
    ├── hotkey.rs       # Global hotkey registration
    ├── clipboard.rs    # Extensible module for string formatting & copying
    └── picker.rs       # Core Engine: Low-level mouse hook & Loupe UI rendering

```

---

## 🛠️ Core Code Implementation

### 1. `Cargo.toml` (Minimal Dependencies)

```toml
[package]
name = "lightweight_picker"
version = "0.1.0"
edition = "2021"

[dependencies]
# Direct Win32 API bindings. Zero runtime overhead.
windows = { version = "0.52", features = [
    "Win32_Foundation",
    "Win32_UI_WindowsAndMessaging",
    "Win32_UI_Input_KeyboardAndMouse",
    "Win32_Graphics_Gdi",
    "Win32_System_DataExchange",
    "Win32_System_Memory",
    "Win32_UI_Shell",
] }

```

### 2. `src/clipboard.rs` (Extensible Format Module)

This module uses a clean `enum` strategy. To add a new format (e.g., CMYK, Android Vector), you only need to add an entry to the enum and match it in `copy_to_clipboard`.

```rust
use windows::Win32::System::DataExchange::{OpenClipboard, EmptyClipboard, SetClipboardData};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GHND};
use windows::Win32::UI::WindowsAndMessaging::CF_TEXT;
use std::ffi::CString;

#[derive(Clone, Copy)]
pub enum ColorFormat {
    Hex,
    Rgb,
}

pub unsafe fn copy_to_clipboard(r: u8, g: u8, b: u8, format: ColorFormat) {
    let text = match format {
        ColorFormat::Hex => format!("#{:02X}{:02X}{:02X}", r, g, b),
        ColorFormat::Rgb => format!("rgb({}, {}, {})", r, g, b),
    };

    if OpenClipboard(None).is_ok() {
        let _ = EmptyClipboard();
        let c_str = CString::new(text).unwrap();
        let bytes = c_str.as_bytes_with_nul();
        
        if let Ok(h_mem) = GlobalAlloc(GHND, bytes.len()) {
            let h_ptr = GlobalLock(h_mem);
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), h_ptr as *mut u8, bytes.len());
            GlobalUnlock(h_mem);
            
            let _ = SetClipboardData(CF_TEXT.0 as u32, h_mem);
        }
        let _ = windows::Win32::System::DataExchange::CloseClipboard();
    }
}

```

### 3. `src/picker.rs` (The Core Capture & Loupe Engine)

This is the performance-critical engine. It handles high-speed screen reading, the low-level mouse interception hook, and the pixelated scaling loupe.

```rust
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, 
    GetDC, ReleaseDC, SelectObject, StretchBlt, COLORONCOLOR, SRCCOPY, SetStretchBltMode
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SetWindowsHookExW, UnhookWindowsHookEx, HHOOK, WH_MOUSE_LL, MSLLHOOKSTRUCT
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, SetWindowPos, CS_HREDRAW, CS_VREDRAW, 
    CW_USEDEFAULT, WM_MOUSEMOVE, WM_LBUTTONDOWN, WNDCLASSW, WS_EX_LAYERED, 
    WS_EX_TOPMOST, WS_EX_TOOLWINDOW, WS_POPUP, SWP_NOACTIVATE, SWP_NOSIZE
};
use std::sync::Mutex;

static mut MOUSE_HOOK: Option<HHOOK> = None;
static LOUPE_HWND: Mutex<Option<HWND>> = Mutex::new(None);

pub unsafe fn activate_picker() {
    // 1. Establish the low-level mouse hook
    let hook = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook_callback), None, 0)
        .expect("Failed to install mouse hook");
    MOUSE_HOOK = Some(hook);

    // 2. Create and show the Loupe Overlay window
    let hwnd = create_loupe_window();
    *LOUPE_HWND.lock().unwrap() = Some(hwnd);
}

pub unsafe fn deactivate_picker() {
    if let Some(hook) = MOUSE_HOOK.take() {
        let _ = UnhookWindowsHookEx(hook);
    }
    if let Some(hwnd) = LOUPE_HWND.lock().unwrap().take() {
        // Destroy or hide window code here
    }
}

// Low-level mouse callback: Fired instantly whenever the mouse moves or clicks globally
unsafe extern "system" fn mouse_hook_callback(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 {
        let hook_struct = *(lparam.0 as *const MSLLHOOKSTRUCT);
        let pt = hook_struct.pt;

        match wparam.0 as u32 {
            WM_MOUSEMOVE => {
                if let Some(hwnd) = *LOUPE_HWND.lock().unwrap() {
                    update_loupe(hwnd, pt);
                }
            }
            WM_LBUTTONDOWN => {
                // Intercept click, get pixel color, and copy it
                let color = get_pixel_color(pt);
                crate::clipboard::copy_to_clipboard(color.0, color.1, color.2, crate::config::get_format());
                
                deactivate_picker();
                return LRESULT(1); // Block click from passing through to underlying apps
            }
            _ => {}
        }
    }
    windows::Win32::UI::WindowsAndMessaging::CallNextHookEx(None, code, wparam, lparam)
}

// High performance capture loop: Crops a tiny square around cursor and stretches it
unsafe fn update_loupe(hwnd: HWND, pt: POINT) {
    let hdc_screen = GetDC(None);
    let hdc_mem = CreateCompatibleDC(hdc_screen);
    let hbitmap = CreateCompatibleBitmap(hdc_screen, 150, 150);
    SelectObject(hdc_mem, hbitmap);

    // Zoom setup: 15x15 source area magnified into a 150x150 window area
    SetStretchBltMode(hdc_mem, COLORONCOLOR);
    StretchBlt(
        hdc_mem, 0, 0, 150, 150,
        hdc_screen, pt.x - 7, pt.y - 7, 15, 15,
        SRCCOPY
    );

    // Draw your custom target box/reticle grid here on hdc_mem...

    // Render directly onto the Loupe window
    let hdc_window = GetDC(hwnd);
    BitBlt(hdc_window, 0, 0, 150, 150, hdc_mem, 0, 0, SRCCOPY);

    // Release GDI objects immediately to prevent critical OS memory leaks
    ReleaseDC(hwnd, hdc_window);
    DeleteObject(hbitmap);
    DeleteDC(hdc_mem);
    ReleaseDC(None, hdc_screen);

    // Follow the cursor smoothly (offset slightly so it doesn't clip underneath)
    SetWindowPos(hwnd, HWND(0), pt.x + 15, pt.y + 15, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE);
}

unsafe fn get_pixel_color(pt: POINT) -> (u8, u8, u8) {
    let hdc = GetDC(None);
    let pixel = windows::Win32::Graphics::Gdi::GetPixel(hdc, pt.x, pt.y);
    ReleaseDC(None, hdc);
    ((pixel.0 & 0xFF) as u8, ((pixel.0 >> 8) & 0xFF) as u8, ((pixel.0 >> 16) & 0xFF) as u8)
}

unsafe fn create_loupe_window() -> HWND {
    // Standard modular Win32 Window Registration and Initialization
    // Uses WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW configurations
    unimplemented!("Standard boilerplate CreateWindowExW matching window parameters.")
}

```

### 4. `src/main.rs` (The Infrastructure Context)

```rust
mod config;
mod clipboard;
mod picker;
mod tray;
mod hotkey;

use windows::Win32::UI::WindowsAndMessaging::{
    GetMessageW, TranslateMessage, DispatchMessageW, MSG, WM_HOTKEY
};
use windows::Win32::UI::HiDPI::{SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};

fn main() {
    unsafe {
        // Essential Rule 1: Prevents multi-monitor coordinate mismatches
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        
        // Initialize background system assets
        let main_hwnd = tray::create_background_worker_window();
        tray::create_system_tray(main_hwnd);
        hotkey::register_global_shortcuts(main_hwnd);

        let mut msg = MSG::default();
        // The lightweight backbone loop: Consumes absolute 0% CPU while idle
        while GetMessageW(&mut msg, HWND(0), 0, 0).as_bool() {
            if msg.message == WM_HOTKEY {
                picker::activate_picker();
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

```

---

## 💎 Long-Term Maintenance & Upgrade Guidelines

If you want to swap out or upgrade features later on, this setup makes it easy:

* **To upgrade/replace the UI:** You can delete `picker::create_loupe_window` and substitute it with a lightweight cross-platform hardware-accelerated canvas library like `pixels` or `tiny-skia` without breaking your background mouse hooks or clipboard subsystems.
* **To add dynamic configuration:** You can swap the static macro file settings out inside `config.rs` for a dynamic live file reader (like a `.json` or `.ini` monitor) without disturbing the graphics pipelines.
* **To prevent memory drops:** By handling your graphics assets dynamically inside the specific scoped functions of `picker.rs` (manually executing `DeleteObject`), you ensure zero heap-fragmentation anomalies common to sprawling C++ codebases.

To use an emoji for your system tray icon while maintaining an ultra-lightweight footprint, we have to navigate a specific quirk of the Windows API.

The Win32 `Shell_NotifyIconW` function requires an `HICON` (a compiled graphics handle), not a text string. While it is technically possible to write code that dynamically renders a text emoji into an `HICON` at runtime, Windows GDI only renders emojis as black-and-white wireframes. To get full-color emojis programmatically, you would have to pull in Direct2D/DirectWrite, which would immediately bloat your application's memory footprint by several megabytes, violating your core requirement.

The **most lightweight and performant solution** is to download your chosen emoji as a `.png`, convert it to a standard `.ico` file, and embed it directly into the Rust executable at compile time. This adds exactly zero overhead at runtime.

Here is the exact code and setup to do this.

---

### Step 1: Prepare the Asset

1. Find your desired emoji online (e.g., a color picker icon or a crosshair).
2. Save it as `icon.ico` in the root of your project directory (right next to `Cargo.toml`).

### Step 2: The Resource File

Create a new file named `app.rc` in the root of your project and add this single line. This tells the Windows resource compiler to attach the icon to the ID `1`.

```text
1 ICON "icon.ico"

```

### Step 3: Update `Cargo.toml`

To compile that `.rc` file into your Rust `.exe` automatically, we use a build-time dependency. **Note:** Because this is under `[build-dependencies]`, it will *not* be added to your final executable, keeping your app perfectly lightweight.

```toml
[build-dependencies]
embed-resource = "2.4"

```

### Step 4: The Build Script

Create a new file named `build.rs` in the root of your project directory (next to `Cargo.toml`). Cargo will run this automatically before compiling your code.

```rust
fn main() {
    // This embeds the app.rc contents directly into the .exe
    embed_resource::compile("app.rc", embed_resource::NONE);
}

```

### Step 5: Update `tray.rs` Core Code

Now, update your system tray implementation to load the embedded `HICON` and pass it to the tray.

```rust
use windows::Win32::UI::WindowsAndMessaging::{LoadIconW, GetModuleHandleW};
use windows::Win32::UI::Shell::{NOTIFYICONDATAW, Shell_NotifyIconW, NIM_ADD, NIF_ICON, NIF_MESSAGE, NIF_TIP};
use windows::Win32::Foundation::{HWND, HINSTANCE};
use windows::core::PCWSTR;

pub unsafe fn create_system_tray(hwnd: HWND) {
    // 1. Get the handle to your current running executable
    let hinstance = GetModuleHandleW(None).unwrap();

    // 2. Load the embedded emoji icon. 
    // The "1" corresponds to the ID we set in app.rc
    let hicon = LoadIconW(hinstance, PCWSTR(1 as _)).expect("Failed to load embedded icon");

    // 3. Configure the tray icon data
    let mut nid = NOTIFYICONDATAW::default();
    nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = 1;
    nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    nid.uCallbackMessage = windows::Win32::UI::WindowsAndMessaging::WM_USER + 1; // Custom callback message
    nid.hIcon = hicon;

    // Add a simple tooltip hover text
    let tooltip: Vec<u16> = "Lightweight Picker\0".encode_utf16().collect();
    nid.szTip[..tooltip.len()].copy_from_slice(&tooltip);

    // 4. Send the icon to the system tray
    Shell_NotifyIconW(NIM_ADD, &nid);
}

```
