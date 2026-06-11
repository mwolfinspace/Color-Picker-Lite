use std::sync::Mutex;
use windows::core::w;
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegOpenKeyExW, HKEY_CURRENT_USER, KEY_SET_VALUE,
    KEY_WRITE, REG_OPTION_NON_VOLATILE, REG_SZ, RegSetValueExW, HKEY,
};
use std::os::windows::ffi::OsStrExt;
use std::ffi::OsStr;

#[derive(Clone, Copy, PartialEq)]
pub enum ColorFormat {
    Hex,
    Rgb,
    Hsl,
    Cmyk,
}

impl ColorFormat {
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "rgb" => ColorFormat::Rgb,
            "hsl" => ColorFormat::Hsl,
            "cmyk" => ColorFormat::Cmyk,
            _ => ColorFormat::Hex,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            ColorFormat::Hex => "hex",
            ColorFormat::Rgb => "rgb",
            ColorFormat::Hsl => "hsl",
            ColorFormat::Cmyk => "cmyk",
        }
    }

    pub fn variants() -> &'static [ColorFormat] {
        &[ColorFormat::Hex, ColorFormat::Rgb, ColorFormat::Hsl, ColorFormat::Cmyk]
    }
}

pub struct Config {
    pub color_format: ColorFormat,
    pub play_sound: bool,
    pub hex_prefix: bool,
    pub auto_start: bool,
}

impl Config {
    const fn new() -> Self {
        Config {
            color_format: ColorFormat::Hex,
            play_sound: true,
            hex_prefix: true,
            auto_start: false,
        }
    }
}

static CONFIG: Mutex<Config> = Mutex::new(Config::new());

pub fn init() {
    // Check registry to see if auto-start is actually enabled
    unsafe {
        let mut hkey = HKEY::default();
        let sub_key = w!(r#"Software\Microsoft\Windows\CurrentVersion\Run"#);
        let status = RegOpenKeyExW(
            HKEY_CURRENT_USER,
            sub_key,
            0,
            windows::Win32::System::Registry::KEY_READ,
            &mut hkey,
        );
        if status.is_ok() {
            let value_name = w!("ColorPickerLite");
            let mut cb_data: u32 = 0;
            let query_status = windows::Win32::System::Registry::RegQueryValueExW(
                hkey,
                value_name,
                None,
                None,
                None,
                Some(&mut cb_data),
            );
            if query_status.is_ok() {
                CONFIG.lock().unwrap().auto_start = true;
            }
            let _ = RegCloseKey(hkey);
        }
    }
}

pub fn get_format() -> ColorFormat {
    CONFIG.lock().unwrap().color_format
}

pub fn set_format(fmt: ColorFormat) {
    CONFIG.lock().unwrap().color_format = fmt;
}

pub fn get_play_sound() -> bool {
    CONFIG.lock().unwrap().play_sound
}

pub fn set_play_sound(enabled: bool) {
    CONFIG.lock().unwrap().play_sound = enabled;
}

pub fn get_hex_prefix() -> bool {
    CONFIG.lock().unwrap().hex_prefix
}

pub fn set_hex_prefix(enabled: bool) {
    CONFIG.lock().unwrap().hex_prefix = enabled;
}

pub fn get_auto_start() -> bool {
    CONFIG.lock().unwrap().auto_start
}

pub fn set_auto_start(enabled: bool) {
    let mut config = CONFIG.lock().unwrap();
    if config.auto_start == enabled {
        return;
    }
    
    config.auto_start = enabled;
    
    unsafe {
        let sub_key = w!(r#"Software\Microsoft\Windows\CurrentVersion\Run"#);
        let value_name = w!("ColorPickerLite");
        
        if enabled {
            if let Ok(exe_path) = std::env::current_exe() {
                if let Some(exe_str) = exe_path.to_str() {
                    // Wrap in quotes for paths with spaces
                    let quoted_path = format!("\"{}\"", exe_str);
                    let wide_data: Vec<u16> = OsStr::new(&quoted_path)
                        .encode_wide()
                        .chain(std::iter::once(0))
                        .collect();
                        
                    let mut hkey = HKEY::default();
                    let status = RegCreateKeyExW(
                        HKEY_CURRENT_USER,
                        sub_key,
                        0,
                        None,
                        REG_OPTION_NON_VOLATILE,
                        KEY_WRITE,
                        None,
                        &mut hkey,
                        None,
                    );
                    
                    if status.is_ok() {
                        let data_bytes = std::slice::from_raw_parts(
                            wide_data.as_ptr() as *const u8,
                            wide_data.len() * 2
                        );
                        let _ = RegSetValueExW(
                            hkey,
                            value_name,
                            0,
                            REG_SZ,
                            Some(data_bytes),
                        );
                        let _ = RegCloseKey(hkey);
                    }
                }
            }
        } else {
            let mut hkey = HKEY::default();
            let status = RegOpenKeyExW(
                HKEY_CURRENT_USER,
                sub_key,
                0,
                KEY_SET_VALUE,
                &mut hkey,
            );
            if status.is_ok() {
                let _ = RegDeleteValueW(hkey, value_name);
                let _ = RegCloseKey(hkey);
            }
        }
    }
}
