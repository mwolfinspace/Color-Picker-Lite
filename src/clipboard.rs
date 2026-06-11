use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GHND};
use std::ffi::CString;

use crate::config::ColorFormat;

const CF_TEXT: u32 = 1;

pub unsafe fn copy_to_clipboard(r: u8, g: u8, b: u8, format: ColorFormat) {
    let text = match format {
        ColorFormat::Hex => {
            if crate::config::get_hex_prefix() {
                format!("#{:02X}{:02X}{:02X}", r, g, b)
            } else {
                format!("{:02X}{:02X}{:02X}", r, g, b)
            }
        }
        ColorFormat::Rgb => format!("rgb({}, {}, {})", r, g, b),
        ColorFormat::Hsl => {
            let (h, s, l) = rgb_to_hsl(r, g, b);
            format!("hsl({:.0}, {:.0}%, {:.0}%)", h, s * 100.0, l * 100.0)
        }
        ColorFormat::Cmyk => {
            let (c, m, y, k) = rgb_to_cmyk(r, g, b);
            format!("cmyk({:.0}%, {:.0}%, {:.0}%, {:.0}%)", c * 100.0, m * 100.0, y * 100.0, k * 100.0)
        }
    };

    if OpenClipboard(None).is_ok() {
        let _ = EmptyClipboard();
        if let Ok(c_str) = CString::new(text) {
            let bytes = c_str.as_bytes_with_nul();
            if let Ok(h_mem) = GlobalAlloc(GHND, bytes.len()) {
                let h_ptr = GlobalLock(h_mem);
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), h_ptr as *mut u8, bytes.len());
                GlobalUnlock(h_mem).ok();
                let _ = SetClipboardData(CF_TEXT, HANDLE(h_mem.0));
            }
        }
        let _ = CloseClipboard();
    }
}

fn rgb_to_hsl(r: u8, g: u8, b: u8) -> (f64, f64, f64) {
    let rn = r as f64 / 255.0;
    let gn = g as f64 / 255.0;
    let bn = b as f64 / 255.0;
    let max = rn.max(gn).max(bn);
    let min = rn.min(gn).min(bn);
    let l = (max + min) / 2.0;
    if max == min {
        return (0.0, 0.0, l);
    }
    let d = max - min;
    let s = if l > 0.5 { d / (2.0 - max - min) } else { d / (max + min) };
    let h = if max == rn {
        ((gn - bn) / d + if gn < bn { 6.0 } else { 0.0 }) * 60.0
    } else if max == gn {
        ((bn - rn) / d + 2.0) * 60.0
    } else {
        ((rn - gn) / d + 4.0) * 60.0
    };
    (h, s, l)
}

fn rgb_to_cmyk(r: u8, g: u8, b: u8) -> (f64, f64, f64, f64) {
    let rf = r as f64 / 255.0;
    let gf = g as f64 / 255.0;
    let bf = b as f64 / 255.0;
    let k = 1.0 - rf.max(gf).max(bf);
    if k >= 1.0 {
        return (0.0, 0.0, 0.0, 1.0);
    }
    let c = (1.0 - rf - k) / (1.0 - k);
    let m = (1.0 - gf - k) / (1.0 - k);
    let y = (1.0 - bf - k) / (1.0 - k);
    (c, m, y, k)
}
