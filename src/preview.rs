use crossbeam_channel::{unbounded, Receiver, Sender};
use slint::{Rgba8Pixel, SharedPixelBuffer};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;

const PREVIEW_FPS: f64 = 30.0;
const MAX_PREVIEW_WIDTH: u32 = 960;
const MAX_PREVIEW_HEIGHT: u32 = 540;

#[derive(Debug, Clone, Copy)]
pub enum PreviewCommand {
    Play,
    Pause,
    TogglePlayPause,
    Seek(f64),
    Stop,
}

/// Computes scaled preview dimensions fitting within `MAX_PREVIEW_WIDTH x MAX_PREVIEW_HEIGHT`
/// while preserving aspect ratio and ensuring even width/height >= 2.
pub fn compute_preview_size(src_width: u32, src_height: u32) -> (u32, u32) {
    if src_width == 0 || src_height == 0 {
        return (640, 360);
    }
    let scale_w = MAX_PREVIEW_WIDTH as f64 / src_width as f64;
    let scale_h = MAX_PREVIEW_HEIGHT as f64 / src_height as f64;
    let scale = scale_w.min(scale_h).min(1.0);

    let mut w = ((src_width as f64 * scale).round() as u32).max(2);
    let mut h = ((src_height as f64 * scale).round() as u32).max(2);
    w -= w % 2;
    h -= h % 2;
    (w.max(2), h.max(2))
}

/// Streams decoded RGBA frames from an MP4 file via `ffmpeg` for `slint::Image` playback.
/// Dropping the player terminates any active `ffmpeg` child process and joins its worker thread.
pub struct PreviewPlayer {
    cmd_tx: Sender<PreviewCommand>,
    worker: Option<JoinHandle<()>>,
}

impl PreviewPlayer {
    pub fn start<F>(
        file_path: PathBuf,
        src_width: u32,
        src_height: u32,
        on_frame: F,
    ) -> Self
    where
        F: Fn(SharedPixelBuffer<Rgba8Pixel>, f64) + Send + 'static,
    {
        let (width, height) = compute_preview_size(src_width, src_height);
        let (cmd_tx, cmd_rx) = unbounded::<PreviewCommand>();

        let worker = std::thread::spawn(move || {
            run_preview_loop(&file_path, width, height, cmd_rx, on_frame);
        });

        Self {
            cmd_tx,
            worker: Some(worker),
        }
    }

    pub fn play(&self) {
        let _ = self.cmd_tx.send(PreviewCommand::Play);
    }

    pub fn pause(&self) {
        let _ = self.cmd_tx.send(PreviewCommand::Pause);
    }

    pub fn toggle_play_pause(&self) {
        let _ = self.cmd_tx.send(PreviewCommand::TogglePlayPause);
    }

    pub fn seek(&self, seconds: f64) {
        let _ = self.cmd_tx.send(PreviewCommand::Seek(seconds.max(0.0)));
    }

    pub fn stop(&self) {
        let _ = self.cmd_tx.send(PreviewCommand::Stop);
    }
}

impl Drop for PreviewPlayer {
    fn drop(&mut self) {
        let _ = self.cmd_tx.send(PreviewCommand::Stop);
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
    }
}

fn spawn_decoder(file_path: &Path, start_secs: f64, width: u32, height: u32) -> Option<Child> {
    let mut cmd = Command::new("ffmpeg");
    cmd.arg("-ss")
        .arg(format!("{:.3}", start_secs.max(0.0)))
        .arg("-i")
        .arg(file_path)
        .arg("-vf")
        .arg(format!("scale={}:{}", width, height))
        .arg("-f")
        .arg("rawvideo")
        .arg("-pix_fmt")
        .arg("rgba")
        .arg("-r")
        .arg(format!("{}", PREVIEW_FPS as u32))
        .arg("-")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());

    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);

    cmd.spawn().ok()
}

fn cleanup_child(child_opt: &mut Option<Child>) {
    if let Some(mut child) = child_opt.take() {
        let _ = child.kill();
        let _ = child.wait();
    }
}

fn run_preview_loop<F>(
    file_path: &Path,
    width: u32,
    height: u32,
    cmd_rx: Receiver<PreviewCommand>,
    on_frame: F,
) where
    F: Fn(SharedPixelBuffer<Rgba8Pixel>, f64) + Send + 'static,
{
    let frame_bytes = (width as usize) * (height as usize) * 4;
    let frame_interval = Duration::from_secs_f64(1.0 / PREVIEW_FPS);
    let mut raw_buf = vec![0u8; frame_bytes];

    let mut is_playing = true;
    let mut pos_secs = 0.0_f64;
    let mut child: Option<Child> = spawn_decoder(file_path, pos_secs, width, height);

    loop {
        // Drain any pending control commands first
        while let Ok(cmd) = cmd_rx.try_recv() {
            match cmd {
                PreviewCommand::Play => {
                    if child.is_none() {
                        child = spawn_decoder(file_path, pos_secs, width, height);
                    }
                    is_playing = true;
                }
                PreviewCommand::Pause => {
                    is_playing = false;
                }
                PreviewCommand::TogglePlayPause => {
                    is_playing = !is_playing;
                    if is_playing && child.is_none() {
                        child = spawn_decoder(file_path, pos_secs, width, height);
                    }
                }
                PreviewCommand::Seek(target) => {
                    pos_secs = target.max(0.0);
                    cleanup_child(&mut child);
                    child = spawn_decoder(file_path, pos_secs, width, height);
                }
                PreviewCommand::Stop => {
                    cleanup_child(&mut child);
                    return;
                }
            }
        }

        if !is_playing {
            match cmd_rx.recv_timeout(Duration::from_millis(50)) {
                Ok(PreviewCommand::Play) => {
                    if child.is_none() {
                        child = spawn_decoder(file_path, pos_secs, width, height);
                    }
                    is_playing = true;
                }
                Ok(PreviewCommand::TogglePlayPause) => {
                    if child.is_none() {
                        child = spawn_decoder(file_path, pos_secs, width, height);
                    }
                    is_playing = true;
                }
                Ok(PreviewCommand::Seek(target)) => {
                    pos_secs = target.max(0.0);
                    cleanup_child(&mut child);
                    child = spawn_decoder(file_path, pos_secs, width, height);
                }
                Ok(PreviewCommand::Stop) => {
                    cleanup_child(&mut child);
                    return;
                }
                Ok(PreviewCommand::Pause) | Err(_) => {}
            }
            continue;
        }

        let tick_start = Instant::now();
        let read_ok = if let Some(ref mut c) = child {
            if let Some(ref mut stdout) = c.stdout {
                stdout.read_exact(&mut raw_buf).is_ok()
            } else {
                false
            }
        } else {
            false
        };

        if read_ok {
            let mut pixel_buf = SharedPixelBuffer::<Rgba8Pixel>::new(width, height);
            pixel_buf.make_mut_bytes().copy_from_slice(&raw_buf);
            on_frame(pixel_buf, pos_secs);
            pos_secs += 1.0 / PREVIEW_FPS;

            let elapsed = tick_start.elapsed();
            if elapsed < frame_interval {
                std::thread::sleep(frame_interval - elapsed);
            }
        } else {
            // Reached EOF or decoder exited; clean up and pause at end
            cleanup_child(&mut child);
            is_playing = false;
            pos_secs = 0.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compute_preview_size_preserves_aspect_and_even_parity() {
        assert_eq!(compute_preview_size(1920, 1080), (960, 540));
        assert_eq!(compute_preview_size(800, 600), (720, 540));
        assert_eq!(compute_preview_size(321, 241), (320, 240));
        assert_eq!(compute_preview_size(0, 0), (640, 360));
    }

    #[test]
    fn test_preview_player_stop_and_drop_clean() {
        let player = PreviewPlayer::start(
            PathBuf::from("nonexistent_preview_test.mp4"),
            640,
            360,
            |_buf, _pos| {},
        );
        player.pause();
        player.seek(1.5);
        player.play();
        player.stop();
        drop(player);
    }
}
