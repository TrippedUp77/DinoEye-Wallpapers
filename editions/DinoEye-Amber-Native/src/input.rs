// Lively forwards mouse messages to native wallpaper windows. Winit's default
// button handler calls SetCapture, stealing Explorer's physical mouse drag.
// Intercept only buttons on our own embedded window, never hook system input.
use std::sync::atomic::{AtomicBool, Ordering};
use winit::{
    raw_window_handle::{HasWindowHandle, RawWindowHandle},
    window::Window,
};

type Hwnd = isize;
type SubclassProc = unsafe extern "system" fn(Hwnd, u32, usize, isize, usize, usize) -> isize;
const ID: usize = 1;
static CLICK: AtomicBool = AtomicBool::new(false);

#[link(name = "user32")]
extern "system" {
    fn GetParent(hwnd: Hwnd) -> Hwnd;
}
#[link(name = "comctl32")]
extern "system" {
    fn SetWindowSubclass(hwnd: Hwnd, callback: SubclassProc, id: usize, data: usize) -> i32;
    fn RemoveWindowSubclass(hwnd: Hwnd, callback: SubclassProc, id: usize) -> i32;
    fn DefSubclassProc(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> isize;
}

unsafe extern "system" fn procedure(
    hwnd: Hwnd,
    msg: u32,
    wparam: usize,
    lparam: isize,
    id: usize,
    _data: usize,
) -> isize {
    if msg == 0x0082 {
        // WM_NCDESTROY
        RemoveWindowSubclass(hwnd, procedure, id);
    } else if GetParent(hwnd) != 0 {
        match msg {
            0x0021 => return 3, // WM_MOUSEACTIVATE -> MA_NOACTIVATE
            0x0201 | 0x0203 => {
                // left button press/double-click
                CLICK.store(true, Ordering::Relaxed);
                return 0;
            }
            0x0202 | 0x0204..=0x0209 => return 0, // release, right/middle buttons
            0x020B..=0x020D => return 1,          // X-button press/release
            _ => {}
        }
    }
    // Mouse movement and all unrelated messages go through Winit normally.
    DefSubclassProc(hwnd, msg, wparam, lparam)
}

pub fn install(window: &Window) -> bool {
    let Ok(handle) = window.window_handle() else {
        return false;
    };
    let RawWindowHandle::Win32(raw) = handle.as_raw() else {
        return false;
    };
    // SAFETY: Called on the owning event-loop thread for our own HWND;
    // the callback only uses scalar data and is removed at window destruction.
    unsafe { SetWindowSubclass(raw.hwnd.get(), procedure, ID, 0) != 0 }
}
pub fn take_click() -> bool {
    CLICK.swap(false, Ordering::Relaxed)
}
