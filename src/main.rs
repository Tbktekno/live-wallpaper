use std::{
    env, fs,
    io::{self, Write},
    os::unix::{io::AsRawFd, net::UnixStream},
    path::PathBuf,
    process::Command,
    thread::sleep,
    time::Duration,
};
mod desktop;
extern "C" {
    fn flock(fd: i32, op: i32) -> i32;
}
use std::os::unix::net::UnixDatagram;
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
    let control = dir.join("mintlive.stop");
    let signal = |msg: &[u8]| -> io::Result<()> {
        let tx = UnixDatagram::unbound()?;
        tx.set_nonblocking(true)?;
        tx.send_to(msg, &control)?;
        Ok(())
    };
    match arg.as_deref().and_then(|a| a.to_str()) {
        Some("--stats") => {
            let status = Command::new("/usr/bin/python3")
                .args(["-c", include_str!("stats.py")])
                .status()?;
            if !status.success() {
                return Err(
                    "Jalankan wallpaper terlebih dahulu dan biarkan desktop terlihat.".into(),
                );
            }
            return Ok(());
        }
        Some("--stop") => {
            if signal(b"stop").is_err() {
                let _ = send("quit\n");
            }
            return Ok(());
        }
        Some("--pause") => {
            signal(b"pause")?;
            return Ok(());
        }
        _ => {}
    }
    let path = if let Some(a) = arg {
        PathBuf::from(a)
    } else {
        let active = {
            let probe = fs::File::create(dir.join("mintlive.lock"))?;
            unsafe { flock(probe.as_raw_fd(), 6) != 0 }
        };
        if active {
            let menu = Command::new("zenity")
                .args([
                    "--list",
                    "--title=MintLive",
                    "--text=Kontrol wallpaper • Ctrl+Alt+Shift+Q untuk berhenti",
                    "--column=Tindakan",
                    "Hentikan",
                    "Jeda / Lanjutkan",
                    "Ganti video",
                    "--width=430",
                    "--height=300",
                ])
                .output()?;
            match String::from_utf8_lossy(&menu.stdout).trim() {
                "Hentikan" => {
                    if signal(b"stop").is_err() {
                        let _ = send("quit\n");
                    }
                    return Ok(());
                }
                "Jeda / Lanjutkan" => {
                    signal(b"pause")?;
                    return Ok(());
                }
                "Ganti video" => {}
                _ => return Ok(()),
            }
        }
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
        if signal(b"stop").is_err() {
            let _ = send("quit\n");
        }
        sleep(Duration::from_millis(75));
        retries += 1;
    }
    let _ = fs::remove_file(&control);
    let _ = fs::remove_file(&socket);
    let desktop = desktop::Desktop::open()?;
    let w = desktop.id;
    let rx = UnixDatagram::bind(&control)?;
    struct Cleanup(PathBuf, PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.0);
            let _ = fs::remove_file(&self.1);
        }
    }
    let _cleanup = Cleanup(control, socket.clone());
    rx.set_read_timeout(Some(Duration::from_millis(200)))?;
    let mut child = Command::new("mpv")
        .args([
            "--no-config",
            "--no-border",
            "--no-input-cursor",
            "--no-input-vo-keyboard",
            if std::path::Path::new("/dev/dri").exists() {
                "--vo=gpu,x11"
            } else {
                "--vo=x11"
            },
            "--gpu-context=x11egl",
            "--no-audio",
            "--no-sub",
            "--loop-file=inf",
            "--hwdec=vaapi,vaapi-copy",
            "--scale=bilinear",
            "--dscale=bilinear",
            "--cscale=bilinear",
            "--no-interpolation",
            "--no-deband",
            "--vd-lavc-threads=2",
            "--demuxer-max-bytes=8MiB",
            "--demuxer-max-back-bytes=1MiB",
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
        .spawn()?;
    let mut tick = 0;
    let (mut manual, mut covered, mut paused) = (false, false, false);
    let mut msg = [0; 8];
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        let quit = match rx.recv(&mut msg) {
            Ok(n) if &msg[..n] == b"pause" => {
                manual = !manual;
                false
            }
            Ok(_) => true,
            Err(e) => !matches!(
                e.kind(),
                io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut | io::ErrorKind::Interrupted
            ),
        };
        tick += 1;
        if tick % 5 == 0 {
            covered = desktop.covered();
        }
        let target = manual || covered;
        if target != paused
            && send(if target {
                "set pause yes\n"
            } else {
                "set pause no\n"
            })
            .is_ok()
        {
            paused = target;
        }
        let check = if tick % 5 == 0 {
            desktop.ensure_bottom()
        } else {
            Ok(())
        };
        if quit || desktop.exit_requested() || check.is_err() {
            drop(desktop);
            let _ = child.kill();
            child.wait()?;
            check?;
            return Ok(());
        }
    };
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
