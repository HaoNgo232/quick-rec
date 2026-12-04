use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn have(bin: &str) -> bool {
    Command::new(bin)
        .arg("-version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// A graceful stop must finalize the MP4 (`moov` atom), so `ffprobe` accepts it.
#[test]
fn graceful_stop_produces_valid_mp4() {
    if !have("ffmpeg") || !have("ffprobe") {
        eprintln!("skipping graceful_stop_produces_valid_mp4: ffmpeg/ffprobe not on PATH");
        return;
    }

    let dir = tempfile::tempdir().expect("temp dir");
    let out = dir.path().join("clip.mp4");

    let mut child = Command::new("ffmpeg")
        .args([
            "-y",
            "-re",
            "-f",
            "lavfi",
            "-i",
            "testsrc=duration=20:size=320x240:rate=15",
            "-c:v",
            "libx264",
            "-preset",
            "ultrafast",
            "-pix_fmt",
            "yuv420p",
        ])
        .arg(&out)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn ffmpeg");

    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if std::fs::metadata(&out).map(|m| m.len() > 1024).unwrap_or(false) {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }

    quick_rec_lib::platform::stop_ffmpeg_gracefully(&mut child).expect("graceful stop");

    assert!(
        std::fs::metadata(&out).map(|m| m.len() > 0).unwrap_or(false),
        "clip file was not written"
    );

    let probe = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream=codec_name",
            "-of",
            "default=nw=1:nk=1",
        ])
        .arg(&out)
        .output()
        .expect("run ffprobe");
    assert!(
        probe.status.success(),
        "ffprobe rejected clip after graceful stop: {}",
        String::from_utf8_lossy(&probe.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&probe.stdout).trim(), "h264");
}
