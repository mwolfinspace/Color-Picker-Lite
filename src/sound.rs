#[link(name = "user32")]
extern "system" {
    fn MessageBeep(uType: u32) -> i32;
}

pub unsafe fn beep() {
    MessageBeep(0u32);
}
