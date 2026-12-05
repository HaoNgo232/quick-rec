use crate::platform::{self, BorderOverlayHandle};
use anyhow::{bail, Context, Result};
use std::path::{Path, PathBuf};
use std::process::Child;
use std::sync::Mutex;
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl Rect {
    pub fn new(x: i32, y: i32, width: u32, height: u32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub fn normalized(&self) -> Self {
        Self {
            x: self.x,
            y: self.y,
            width: self.width - (self.width % 2),
            height: self.height - (self.height % 2),
        }
    }
}

pub struct ActiveSession {
    pub process: Child,
    pub output_file: PathBuf,
    pub rect: Rect,
    pub start_time: Instant,
    pub overlay: Option<BorderOverlayHandle>,
}

pub struct Recorder {
    session: Mutex<Option<ActiveSession>>,
}

impl Default for Recorder {
    fn default() -> Self {
        Self::new()
    }
}

impl Recorder {
    pub fn new() -> Self {
        Self {
            session: Mutex::new(None),
        }
    }

    pub fn is_recording(&self) -> bool {
        self.session.lock().unwrap().is_some()
    }

    pub fn pick_region() -> Result<Option<Rect>> {
        let Some((x, y, w, h)) = platform::pick_region()? else {
            return Ok(None);
        };
        let rect = Rect::new(x, y, w, h).normalized();
        if rect.width < 10 || rect.height < 10 {
            return Ok(None);
        }
        Ok(Some(rect))
    }

    pub fn start(&self, rect: Rect, output_file: &Path) -> Result<()> {
        let mut lock = self.session.lock().unwrap();
        if lock.is_some() {
            bail!("A recording session is already active.");
        }

        if let Some(parent) = output_file.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let rect = rect.normalized();
        if rect.width < 2 || rect.height < 2 {
            bail!("Capture region must be at least 2x2 pixels.");
        }

        let child =
            platform::spawn_ffmpeg_capture(rect.x, rect.y, rect.width, rect.height, output_file)?;
        let pid = child.id();

        let overlay =
            platform::spawn_recording_border(rect.x, rect.y, rect.width, rect.height, pid);

        *lock = Some(ActiveSession {
            process: child,
            output_file: output_file.to_path_buf(),
            rect,
            start_time: Instant::now(),
            overlay,
        });

        Ok(())
    }

    pub fn stop(&self) -> Result<(PathBuf, i64, Rect, u64)> {
        let mut lock = self.session.lock().unwrap();
        let mut session = lock.take().context("No active recording session")?;

        // 1. Terminate overlay immediately
        if let Some(overlay) = session.overlay.take() {
            overlay.close();
        }

        // 2. Gracefully stop ffmpeg so the MP4 moov atom is written cleanly
        platform::stop_ffmpeg_gracefully(&mut session.process)?;

        let duration_ms = session.start_time.elapsed().as_millis() as i64;
        let file_size = std::fs::metadata(&session.output_file)
            .map(|m| m.len())
            .unwrap_or(0);

        Ok((session.output_file, duration_ms, session.rect, file_size))
    }

    /// Validate a finalized Recording Session output before Vault indexing.
    ///
    /// Returns the on-disk size when the output exists and is non-empty.
    /// On empty or missing output, removes any leftover file (best-effort)
    /// and returns an error so callers skip Vault save and Deskboard handoff.
    pub fn validate_finalized_output(output_file: &Path) -> Result<u64> {
        let size = std::fs::metadata(output_file).map(|m| m.len()).unwrap_or(0);
        if size == 0 {
            let _ = std::fs::remove_file(output_file);
            bail!("Recording produced no video data; empty output was discarded.");
        }
        Ok(size)
    }

    pub fn cancel(&self) {
        let mut lock = self.session.lock().unwrap();
        if let Some(mut session) = lock.take() {
            if let Some(overlay) = session.overlay.take() {
                overlay.close();
            }
            let _ = session.process.kill();
            let _ = session.process.wait();
            let _ = std::fs::remove_file(&session.output_file);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rect_normalization_even_parity() {
        let odd_rect = Rect::new(101, 203, 801, 603);
        let normalized = odd_rect.normalized();
        assert_eq!(normalized.x, 101);
        assert_eq!(normalized.y, 203);
        assert_eq!(normalized.width, 800);
        assert_eq!(normalized.height, 602);
        assert_eq!(normalized.width % 2, 0);
        assert_eq!(normalized.height % 2, 0);

        let even_rect = Rect::new(0, 0, 1920, 1080);
        assert_eq!(even_rect.normalized(), even_rect);
    }
}
