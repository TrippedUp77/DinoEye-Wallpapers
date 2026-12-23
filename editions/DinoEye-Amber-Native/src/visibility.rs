use winit::{
    raw_window_handle::{HasWindowHandle, RawWindowHandle},
    window::Window,
};
type Hwnd = isize;
#[derive(Default)]
#[repr(C)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}
#[link(name = "user32")]
extern "system" {
    fn GetForegroundWindow() -> Hwnd;
    fn GetShellWindow() -> Hwnd;
    fn GetAncestor(h: Hwnd, flag: u32) -> Hwnd;
    fn GetWindowRect(h: Hwnd, r: *mut Rect) -> i32;
    fn IsWindowVisible(h: Hwnd) -> i32;
    fn IsIconic(h: Hwnd) -> i32;
    fn GetClassNameW(h: Hwnd, s: *mut u16, n: i32) -> i32;
    fn GetWindowLongW(h: Hwnd, n: i32) -> i32;
}
// Lively 2.2.1.0 does not send a pause event to Type 0 apps.
// Only sleep on positive evidence of coverage. Never inspect window contents.
pub fn covered(win: &Window) -> bool {
    let Ok(handle) = win.window_handle() else {
        return false;
    };
    let RawWindowHandle::Win32(raw) = handle.as_raw() else {
        return false;
    };
    let h = raw.hwnd.get();
    // SAFETY: all handles are borrowed, outputs point to stack values and buffer lengths are bounded.
    unsafe {
        if IsWindowVisible(h) == 0 || IsIconic(h) != 0 {
            return true;
        }
        let f = GetForegroundWindow();
        if f == 0
            || f == h
            || f == GetShellWindow()
            || f == GetAncestor(h, 2)
            || IsIconic(f) != 0
            || IsWindowVisible(f) == 0
        {
            return false;
        }
        let mut class = [0u16; 64];
        let n = GetClassNameW(f, class.as_mut_ptr(), 64).max(0) as usize;
        if [
            "WorkerW",
            "Progman",
            "Shell_TrayWnd",
            "Shell_SecondaryTrayWnd",
        ]
        .iter()
        .any(|s| s.encode_utf16().eq(class[..n].iter().copied()))
        {
            return false;
        }
        if GetWindowLongW(f, -20) & 0x20 != 0 {
            return false;
        }
        let mut app = Rect::default();
        let mut screen = Rect::default();
        GetWindowRect(f, &mut app) != 0
            && GetWindowRect(h, &mut screen) != 0
            && app.left <= screen.left
            && app.top <= screen.top
            && app.right >= screen.right
            && app.bottom >= screen.bottom
    }
}
