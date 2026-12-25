// Xlib on Linux x86_64. XIDs and format-32 properties occupy C longs.
use std::{
    ffi::{c_void, CString},
    ptr,
    sync::atomic::{AtomicBool, Ordering},
    thread::sleep,
    time::Duration,
};
type D = *mut c_void;
type W = u64;
static FAILED: AtomicBool = AtomicBool::new(false);
#[repr(C)]
struct ErrorEvent {
    kind: i32,
    display: D,
    resource: W,
    serial: W,
    code: u8,
    request: u8,
}
unsafe extern "C" fn on_error(_: D, event: D) -> i32 {
    let err = &*event.cast::<ErrorEvent>();
    if err.code == 3 && err.request == 20 {
        return 0;
    } // BadWindow on GetProperty
    FAILED.store(true, Ordering::Relaxed);
    0
}
#[link(name = "libX11.so.6", kind = "dylib", modifiers = "+verbatim")]
extern "C" {
    fn XOpenDisplay(s: *const i8) -> D;
    fn XDefaultRootWindow(d: D) -> W;
    fn XDefaultScreen(d: D) -> i32;
    fn XDisplayWidth(d: D, s: i32) -> i32;
    fn XDisplayHeight(d: D, s: i32) -> i32;
    fn XCreateSimpleWindow(d: D, r: W, x: i32, y: i32, w: u32, h: u32, b: u32, bg: W, c: W) -> W;
    fn XMoveResizeWindow(d: D, w: W, x: i32, y: i32, width: u32, height: u32) -> i32;
    fn XMapWindow(d: D, w: W) -> i32;
    fn XLowerWindow(d: D, w: W) -> i32;
    fn XSync(d: D, b: i32) -> i32;
    fn XInternAtom(d: D, name: *const i8, only: i32) -> W;
    fn XChangeProperty(d: D, w: W, p: W, t: W, f: i32, m: i32, data: *const W, n: i32) -> i32;
    fn XGetWindowProperty(
        d: D,
        w: W,
        p: W,
        off: i64,
        len: i64,
        del: i32,
        t: W,
        actual: *mut W,
        fmt: *mut i32,
        count: *mut W,
        left: *mut W,
        data: *mut *mut W,
    ) -> i32;
    fn XFree(data: D) -> i32;
    fn XKeysymToKeycode(d: D, s: W) -> u8;
    fn XGrabKey(d: D, key: i32, mods: u32, w: W, owner: i32, p: i32, k: i32) -> i32;
    fn XSetErrorHandler(
        handler: unsafe extern "C" fn(D, D) -> i32,
    ) -> Option<unsafe extern "C" fn(D, D) -> i32>;
    fn XPending(d: D) -> i32;
    fn XNextEvent(d: D, e: *mut [W; 24]) -> i32;
    fn XSelectInput(d: D, w: W, mask: i64) -> i32;
    fn XCloseDisplay(d: D) -> i32;
}
#[link(name = "libXext.so.6", kind = "dylib", modifiers = "+verbatim")]
extern "C" {
    fn XShapeCombineRectangles(
        d: D,
        w: W,
        kind: i32,
        x: i32,
        y: i32,
        r: D,
        n: i32,
        op: i32,
        order: i32,
    );
}
pub struct Desktop {
    d: D,
    root: W,
    pub id: W,
    stack: W,
    states: [W; 5],
}
impl Drop for Desktop {
    fn drop(&mut self) {
        unsafe {
            XCloseDisplay(self.d);
        }
    }
}
impl Desktop {
    pub fn open() -> Result<Self, &'static str> {
        unsafe {
            let d = XOpenDisplay(ptr::null());
            if d.is_null() {
                return Err("Tidak dapat membuka layar X11.");
            }
            XSetErrorHandler(on_error);
            let root = XDefaultRootWindow(d);
            let s = XDefaultScreen(d);
            // Verify stacking with a tiny window before covering the root area.
            let id = XCreateSimpleWindow(d, root, 0, 0, 1, 1, 0, 0, 0);
            let atom = |name: &str| XInternAtom(d, CString::new(name).unwrap().as_ptr(), 0);
            let desktop = Self {
                d,
                root,
                id,
                stack: atom("_NET_CLIENT_LIST_STACKING"),
                states: [
                    "_NET_ACTIVE_WINDOW",
                    "_NET_WM_STATE",
                    "_NET_WM_STATE_FULLSCREEN",
                    "_NET_WM_STATE_MAXIMIZED_HORZ",
                    "_NET_WM_STATE_MAXIMIZED_VERT",
                ]
                .map(atom),
            };
            let prop = |name: &str, t: W, data: &[W]| {
                XChangeProperty(d, id, atom(name), t, 32, 0, data.as_ptr(), data.len() as _);
            };
            // Let the compositor manage stacking. Never use override_redirect.
            prop(
                "_NET_WM_WINDOW_TYPE",
                4,
                &[atom("_NET_WM_WINDOW_TYPE_DESKTOP")],
            );
            prop(
                "_NET_WM_STATE",
                4,
                &["BELOW", "STICKY", "SKIP_TASKBAR", "SKIP_PAGER"]
                    .map(|n| atom(&format!("_NET_WM_STATE_{n}"))),
            );
            prop("_NET_WM_DESKTOP", 6, &[0xffffffff]);
            prop("_NET_WM_BYPASS_COMPOSITOR", 6, &[2]);
            prop("WM_HINTS", 35, &[1, 0, 0, 0, 0, 0, 0, 0, 0]);
            XShapeCombineRectangles(d, id, 2, 0, 0, ptr::null_mut(), 0, 0, 0);
            // Ctrl+Alt+Shift+Q, including Caps Lock and Num Lock combinations.
            let key = XKeysymToKeycode(d, 0x71);
            if key == 0 {
                return Err("Tombol Q tidak tersedia.");
            }
            for locks in [0, 2, 16, 18] {
                XGrabKey(d, key.into(), 13 | locks, root, 0, 1, 1);
            }
            XSync(d, 0);
            if FAILED.load(Ordering::Relaxed) {
                return Err("Periksa dukungan X11 dan konflik pintasan Ctrl+Alt+Shift+Q.");
            }
            XSelectInput(d, id, 1 << 17);
            XMapWindow(d, id);
            XSync(d, 0);
            desktop.ensure_bottom()?;
            XMoveResizeWindow(
                d,
                id,
                0,
                0,
                XDisplayWidth(d, s) as _,
                XDisplayHeight(d, s) as _,
            );
            XSync(d, 0);
            desktop.ensure_bottom()?;
            Ok(desktop)
        }
    }
    pub fn ensure_bottom(&self) -> Result<(), &'static str> {
        unsafe {
            for _ in 0..8 {
                if FAILED.load(Ordering::Relaxed) {
                    break;
                }
                let (mut actual, mut fmt, mut count, mut left, mut data) =
                    (0, 0, 0, 0, ptr::null_mut());
                let status = XGetWindowProperty(
                    self.d,
                    self.root,
                    self.stack,
                    0,
                    1,
                    0,
                    33,
                    &mut actual,
                    &mut fmt,
                    &mut count,
                    &mut left,
                    &mut data,
                );
                let bottom = status == 0
                    && actual == 33
                    && fmt == 32
                    && count == 1
                    && !data.is_null()
                    && *data == self.id;
                if !data.is_null() {
                    XFree(data.cast());
                }
                if bottom {
                    return Ok(());
                }
                XLowerWindow(self.d, self.id);
                XSync(self.d, 0);
                sleep(Duration::from_millis(60));
            }
            Err("Pengelola jendela tidak menempatkan wallpaper di bawah desktop. MintLive dihentikan demi keamanan.")
        }
    }
    // A focused window can disappear between the two X11 requests.
    fn property(&self, window: W, name: W, kind: W) -> Vec<W> {
        unsafe {
            let (mut actual, mut fmt, mut count, mut left, mut data) =
                (0, 0, 0, 0, ptr::null_mut());
            let status = XGetWindowProperty(
                self.d,
                window,
                name,
                0,
                64,
                0,
                kind,
                &mut actual,
                &mut fmt,
                &mut count,
                &mut left,
                &mut data,
            );
            if data.is_null() {
                return vec![];
            }
            let values = if status == 0 && actual == kind && fmt == 32 {
                std::slice::from_raw_parts(data, count as usize).to_vec()
            } else {
                vec![]
            };
            XFree(data.cast());
            values
        }
    }
    pub fn covered(&self) -> bool {
        let [active, state, full, h, v] = self.states;
        let Some(&id) = self.property(self.root, active, 33).first() else {
            return false;
        };
        if id == 0 || id == self.id {
            return false;
        }
        let flags = self.property(id, state, 4);
        flags.contains(&full) || (flags.contains(&h) && flags.contains(&v))
    }
    pub fn exit_requested(&self) -> bool {
        unsafe {
            while XPending(self.d) > 0 {
                let mut e = [0; 24];
                XNextEvent(self.d, &mut e);
                if matches!(e[0] as i32, 2 | 17 | 18) {
                    return true;
                }
            }
            FAILED.load(Ordering::Relaxed)
        }
    }
}
