To build a tool that matches the functionality of the PowerToys Color Picker while remaining absolutely minimal, we have to bypass heavy UI frameworks (like Qt, React Native, or Tauri) and interact directly with the OS.

Since you mentioned both **Rust** and **pure C/C++**, here is a clarification: For the absolute lightest possible footprint (often under 2MB of RAM and a sub-1MB executable), **raw C++ with the native Windows (Win32) API** is the historical gold standard. However, you can achieve the *exact* same ultra-lightweight footprint in **Rust using the `windows-rs` crate**, which calls those identical C APIs directly safely.

This master plan is designed to be fed directly to an AI coding agent. It focuses on the **Win32 API** architecture, which applies perfectly whether the agent writes it in C++ or Rust.

---

## 🏗️ Architecture & Tech Stack Plan

**Target OS:** Windows 10/11
**Language:** C++ (compiled with MSVC/MinGW) OR Rust (using `windows` crate).
**UI Framework:** Pure Win32 API (No external dependencies).
**Settings Storage:** A simple, lightweight `.ini` or `.json` file located in `AppData`.

### Core Win32 API Mapping for the Agent:

* **Tray Icon:** `Shell_NotifyIconW`
* **Global Shortcut:** `RegisterHotKey`
* **Screen Capture (Fast):** `GetDC(NULL)`, `CreateDIBSection`, `BitBlt`
* **Loupe UI (The floating preview):** `CreateWindowEx` with `WS_EX_LAYERED` and `WS_EX_TOPMOST`
* **Clipboard Management:** `OpenClipboard`, `SetClipboardData`
* **Input Hook (During picking):** `SetWindowsHookEx` (WH_MOUSE_LL) to intercept the left-click anywhere on the screen.

---

## 📝 Step-by-Step Execution Plan for the AI

Feed this exact phase-by-phase breakdown to your coding agent.

### Phase 1: Foundation & Background Process

1. **Application Entry:** Create a hidden main window (Message-Only Window) to act as the message pump receiver.
2. **System Tray:** Implement a system tray icon using `Shell_NotifyIcon`. Right-clicking should open a simple context menu: [Settings, Exit]. Left-clicking should trigger the "Activate Picker" state.
3. **Global Hotkey:** Register a global system hotkey (e.g., `Win + Shift + C`) using `RegisterHotKey`. When triggered, transition the app to the "Active" state.
4. **Configuration Manager:** Write a lightweight parser to read/write settings. It needs to store:
* `hotkey_modifiers` and `hotkey_key`.
* `default_copy_format` (Options: `HEX`, `RGB`, `HSL`, `CMYK`).



### Phase 2: The Screen Capture & Loupe System (The Hard Part)

*DO NOT use `GetPixel` as it is too slow for real-time cursor tracking.*

1. **The Loupe Window:** Create a borderless, top-most, layered window (`WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW`).
2. **Real-time Rendering (The Loop):** When the picker is active, start a high-resolution timer (e.g., 60fps / ~16ms).
3. **Screen Grabbing:** On every timer tick:
* Get cursor position via `GetCursorPos`.
* Use `BitBlt` to copy a small grid around the cursor (e.g., 15x15 pixels) from the screen device context (`GetDC(NULL)`) into a memory device context.
* Use `StretchBlt` to scale those 15x15 pixels up by a factor of 10 (150x150 pixels) to create the "zoomed-in" look. *Crucial:* Set `SetStretchBltMode` to `COLORONCOLOR` to prevent anti-aliasing; we want sharp, hard pixel edges.
* Draw a reticle/box in the center to highlight the target pixel.
* Extract the `COLORREF` (RGB) value of the exact center pixel.
* Draw the Hex/RGB text of that center pixel dynamically below the loupe.
* Move the Loupe window to follow the cursor using `SetWindowPos`.



### Phase 3: Intercepting the Click

1. **Low-Level Mouse Hook:** When the picker is active, establish a global mouse hook (`SetWindowsHookEx(WH_MOUSE_LL)`).
2. **The Trigger:** If the user presses `VK_LBUTTON` (Left Click):
* Block the click from passing through to the underlying application (`return 1` in the hook).
* Capture the current center pixel's color.
* Unhook the mouse and hide the loupe window.
* Trigger the format-and-copy function.


3. **Cancellation:** If the user presses `ESC` or Right-Clicks, unhook the mouse, hide the loupe, and return to idle without copying.

### Phase 4: Formatting & Clipboard

1. **Color Conversion:** Take the captured `COLORREF` and convert it based on the settings format:
* `HEX`: `#RRGGBB` (simple `sprintf` or formatting macro).
* `RGB`: `rgb(R, G, B)`.
* `HSL`: Requires an algorithm to convert RGB to Hue, Saturation, Lightness.


2. **Clipboard Writing:** Open the clipboard, empty it, allocate global memory (`GlobalAlloc`), copy the formatted string into it, and set it via `SetClipboardData(CF_TEXT)`. Close the clipboard.

---

## 🚨 Critical Constraints & "Gotchas" to give the AI

When prompting the AI, strictly enforce these three rules, or the program will fail or bloat:

1. **High-DPI Awareness (CRITICAL):** The AI **must** include an application manifest or call `SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)` at the very start of `WinMain`. If it fails to do this, Windows will lie to the app about the cursor coordinates on scaled monitors (e.g., 150% scaling on laptops), and the loupe will pick colors from the wrong part of the screen.
2. **Memory Leaks in GDI:** Win32 GDI functions (`GetDC`, `CreateCompatibleDC`, `CreateCompatibleBitmap`, `SelectObject`) leak memory instantly if handles are not released. Instruct the AI to meticulously ensure every created GDI object has a corresponding `DeleteObject` or `ReleaseDC` in the render loop.
3. **CPU Optimization:** The agent should not run an infinite `while(true)` loop for the loupe. It must use a standard `GetMessage` message pump combined with `SetTimer` to update the loupe smoothly without pegging the CPU to 100%.
