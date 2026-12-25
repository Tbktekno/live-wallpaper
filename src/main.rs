use std::{
    env, fs,
    io::{self, Write},
    os::unix::{io::AsRawFd, net::UnixStream},
    path::PathBuf,
    process::Command,
    thread::sleep,
    time::Duration,
};
type D = *mut std::ffi::c_void;
type W = std::os::raw::c_ulong;
#[link(name = "libX11.so.6", kind = "dylib", modifiers = "+verbatim")]
extern "C" {
    fn XOpenDisplay(s: *const i8) -> D;
    fn XDefaultRootWindow(d: D) -> W;
    fn XDefaultScreen(d: D) -> i32;
    fn XDisplayWidth(d: D, s: i32) -> i32;
    fn XDisplayHeight(d: D, s: i32) -> i32;
    fn XCreateSimpleWindow(d: D, r: W, x: i32, y: i32, w: u32, h: u32, b: u32, bg: W, c: W) -> W;
    fn XChangeWindowAttributes(d: D, w: W, mask: W, a: *const W) -> i32;
    fn XMapWindow(d: D, w: W) -> i32;
    fn XLowerWindow(d: D, w: W) -> i32;
    fn XSync(d: D, b: i32) -> i32;
    fn flock(fd: i32, op: i32) -> i32;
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
fn desktop() -> Result<W, String> {
    unsafe {
        let d = XOpenDisplay(std::ptr::null());
        if d.is_null() {
            return Err("Tidak dapat membuka layar X11.".into());
        }
        let s = XDefaultScreen(d);
        let w = XCreateSimpleWindow(
            d,
            XDefaultRootWindow(d),
            0,
            0,
            XDisplayWidth(d, s) as _,
            XDisplayHeight(d, s) as _,
            0,
            0,
            0,
        );
        // XSetWindowAttributes.override_redirect at offset 11 machine words on LP64.
        let mut attrs = [0 as W; 20];
        attrs[11] = 1;
        XChangeWindowAttributes(d, w, 1 << 9, attrs.as_ptr());
        XShapeCombineRectangles(d, w, 2, 0, 0, std::ptr::null_mut(), 0, 0, 0);
        XLowerWindow(d, w);
        XMapWindow(d, w);
        XSync(d, 0);
        Ok(w)
    }
}
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let arg = env::args_os().nth(1);
    if env::var("XDG_SESSION_TYPE").as_deref() == Ok("wayland") {
        return Err("Pilih sesi Cinnamon X11 saat masuk.".into());
    }
    let dir =
        PathBuf::from(env::var_os("XDG_RUNTIME_DIR").ok_or("XDG_RUNTIME_DIR tidak tersedia")?);
    let socket = dir.join("mintlive.sock");
    let send =
        |cmd: &str| -> io::Result<()> { UnixStream::connect(&socket)?.write_all(cmd.as_bytes()) };
    match arg.as_deref().and_then(|a| a.to_str()) {
        Some("--stop") => {
            let _ = send("quit\n");
            return Ok(());
        }
        Some("--pause") => {
            send("cycle pause\n")?;
            return Ok(());
        }
        _ => {}
    }
    let path = if let Some(a) = arg {
        PathBuf::from(a)
    } else {
        let output = Command::new("zenity")
            .args([
                "--file-selection",
                "--title=Pilih video wallpaper • MintLive",
                "--file-filter=Video | *.mp4 *.webm *.mkv *.mov *.avi *.gif",
                "--file-filter=Semua | *",
            ])
            .output()?;
        if !output.status.success() {
            return Ok(());
        }
        PathBuf::from(String::from_utf8(output.stdout)?.trim_end_matches('\n'))
    };
    let path = path.canonicalize()?;
    if !path.is_file() {
        return Err("Pilih berkas video lokal.".into());
    }
    let lock = fs::File::create(dir.join("mintlive.lock"))?;
    let mut retries = 0;
    while unsafe { flock(lock.as_raw_fd(), 6) } != 0 {
        if retries >= 40 {
            return Err("MintLive masih aktif.".into());
        }
        let _ = send("quit\n");
        sleep(Duration::from_millis(75));
        retries += 1;
    }
    let w = desktop()?;
    let status = Command::new("mpv")
        .args([
            "--no-config",
            "--vo=gpu,x11",
            "--gpu-context=x11egl",
            "--no-audio",
            "--no-sub",
            "--loop-file=inf",
            "--hwdec=auto-safe",
            "--panscan=1",
            "--no-osc",
            "--osd-level=0",
            "--no-input-default-bindings",
            "--no-terminal",
            "--no-ytdl",
            "--load-scripts=no",
            "--cache=no",
            "--stop-screensaver=no",
        ])
        .arg(format!("--wid={w}"))
        .arg(format!("--input-ipc-server={}", socket.display()))
        .arg("--")
        .arg(path)
        .status()?;
    let _ = fs::remove_file(socket);
    if !status.success() {
        return Err("mpv gagal memutar video. Periksa format dan driver grafis.".into());
    }
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("MintLive — {e}");
        if env::args_os().len() == 1 {
            let _ = Command::new("zenity")
                .args([
                    "--error",
                    "--title=MintLive",
                    "--no-markup",
                    "--text",
                    &e.to_string(),
                ])
                .status();
        }
        std::process::exit(1)
    }
}
