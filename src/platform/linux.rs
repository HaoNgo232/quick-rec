use super::SingleInstanceCommand;
use anyhow::{bail, Context, Result};
use arboard::Clipboard;
use std::io::{Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

pub struct BorderOverlayInner {
    process: Child,
}

impl Drop for BorderOverlayInner {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

fn socket_path() -> PathBuf {
    let runtime_dir = dirs::runtime_dir().unwrap_or_else(|| PathBuf::from("/tmp"));
    runtime_dir.join(format!("quick-rec-{}.sock", unsafe { libc::getuid() }))
}

pub fn try_send_single_instance_command(cmd: SingleInstanceCommand) -> bool {
    let sock_path = socket_path();
    if let Ok(mut stream) = UnixStream::connect(&sock_path) {
        let _ = stream.write_all(cmd.as_wire_str().as_bytes());
        return true;
    }
    false
}

pub fn start_single_instance_listener<F>(on_command: F) -> Result<()>
where
    F: Fn(SingleInstanceCommand) + Send + 'static,
{
    let sock_path = socket_path();
    let _ = std::fs::remove_file(&sock_path);
    let listener =
        UnixListener::bind(&sock_path).context("Failed to bind unix domain socket")?;

    std::thread::spawn(move || {
        for stream in listener.incoming() {
            if let Ok(mut s) = stream {
                let mut buf = [0u8; 64];
                if let Ok(n) = s.read(&mut buf) {
                    let msg = String::from_utf8_lossy(&buf[..n]);
                    if let Some(cmd) = SingleInstanceCommand::from_wire_str(&msg) {
                        on_command(cmd);
                    }
                }
            }
        }
    });

    Ok(())
}

pub fn copy_path_to_clipboard(path: &str) -> Result<()> {
    for sel in &["clipboard", "primary"] {
        if let Ok(mut child) = Command::new("xclip")
            .arg("-selection")
            .arg(sel)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(path.as_bytes());
            }
        }
    }

    if let Ok(mut clipboard) = Clipboard::new() {
        let _ = clipboard.set_text(path.to_string());
    }

    Ok(())
}

pub fn play_sound_start() {
    let _ = Command::new("paplay")
        .arg("/usr/share/sounds/freedesktop/stereo/screen-capture.oga")
        .spawn();
}

pub fn play_sound_stop() {
    let _ = Command::new("paplay")
        .arg("/usr/share/sounds/freedesktop/stereo/complete.oga")
        .spawn();
}

pub fn open_file(path: &str) -> Result<()> {
    Command::new("xdg-open").arg(path).spawn()?;
    Ok(())
}

pub fn reveal_file_in_folder(path: &str) -> Result<()> {
    if let Some(parent) = Path::new(path).parent() {
        Command::new("xdg-open").arg(parent).spawn()?;
    }
    Ok(())
}

pub fn pick_region() -> Result<Option<(i32, i32, u32, u32)>> {
    let output = Command::new("slop")
        .arg("-f")
        .arg("%x %y %w %h")
        .arg("--nodecorations")
        .output();

    let output = match output {
        Ok(o) => o,
        Err(_) => bail!("slop command not found. Please install slop."),
    };

    if !output.status.success() {
        return Ok(None); // User cancelled with ESC
    }

    let text = String::from_utf8_lossy(&output.stdout);
    let parts: Vec<&str> = text.split_whitespace().collect();
    if parts.len() < 4 {
        return Ok(None);
    }

    let x = parts[0].parse::<i32>()?;
    let y = parts[1].parse::<i32>()?;
    let w = parts[2].parse::<u32>()?;
    let h = parts[3].parse::<u32>()?;
    Ok(Some((x, y, w, h)))
}

pub fn primary_screen_size() -> (u32, u32) {
    (1920, 1080)
}

pub fn spawn_ffmpeg_capture(
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    output_file: &Path,
) -> Result<Child> {
    let display = std::env::var("DISPLAY").unwrap_or_else(|_| ":0.0".to_string());
    let input_arg = format!("{}+{},{}", display, x, y);
    let size_arg = format!("{}x{}", width, height);

    Command::new("ffmpeg")
        .arg("-y")
        .arg("-f")
        .arg("x11grab")
        .arg("-draw_mouse")
        .arg("1")
        .arg("-video_size")
        .arg(&size_arg)
        .arg("-i")
        .arg(&input_arg)
        .arg("-c:v")
        .arg("libx264")
        .arg("-preset")
        .arg("ultrafast")
        .arg("-pix_fmt")
        .arg("yuv420p")
        .arg(output_file)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .context("Failed to spawn ffmpeg")
}

pub fn stop_ffmpeg_gracefully(child: &mut Child) -> Result<()> {
    let pid = child.id() as i32;
    unsafe {
        libc::kill(pid, libc::SIGINT);
    }
    let _ = child.wait();
    Ok(())
}

pub fn spawn_recording_border(
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    ffmpeg_pid: u32,
) -> Option<BorderOverlayInner> {
    let candidates = [
        std::env::current_dir()
            .ok()
            .map(|d| d.join("scripts/quick-rec-overlay")),
        dirs::home_dir().map(|h| h.join(".local/bin/quick-rec-overlay")),
        dirs::home_dir().map(|h| h.join(".local/bin/rec-overlay.py")),
        Some(PathBuf::from("/usr/bin/quick-rec-overlay")),
    ];
    let overlay_bin = candidates.into_iter().flatten().find(|p| p.exists())?;
    let process = Command::new("python3")
        .arg(overlay_bin)
        .arg(x.to_string())
        .arg(y.to_string())
        .arg(width.to_string())
        .arg(height.to_string())
        .arg(ffmpeg_pid.to_string())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    Some(BorderOverlayInner { process })
}

pub fn exclude_slint_window_from_capture(_title: &str) {}

fn autostart_desktop_path() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("autostart").join("quick-rec.desktop"))
}

pub fn is_autostart_enabled() -> bool {
    autostart_desktop_path().is_some_and(|p| p.exists())
}

pub fn set_autostart_enabled(enabled: bool) -> Result<()> {
    let path = autostart_desktop_path().context("Could not determine config directory")?;
    if enabled {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .context("Failed to create ~/.config/autostart directory")?;
        }
        let exe = std::env::current_exe().context("Failed to determine current executable path")?;
        let entry = format!(
            "[Desktop Entry]\nType=Application\nName=Quick Rec\nExec=\"{}\"\nHidden=false\nNoDisplay=false\nX-GNOME-Autostart-enabled=true\n",
            exe.display()
        );
        std::fs::write(&path, entry).context("Failed to write autostart desktop entry")?;
    } else if path.exists() {
        std::fs::remove_file(&path).context("Failed to remove autostart desktop entry")?;
    }
    Ok(())
}
