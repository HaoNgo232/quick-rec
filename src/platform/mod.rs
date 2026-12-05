#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "linux")]
use linux as imp;
#[cfg(target_os = "windows")]
use windows as imp;

use anyhow::Result;
use std::path::Path;
use std::process::Child;

/// Commands sent from a secondary invocation to the running single-instance daemon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SingleInstanceCommand {
    Show,
    Toggle,
    ToggleFullscreen,
}

impl SingleInstanceCommand {
    pub fn as_wire_str(self) -> &'static str {
        match self {
            Self::Show => "show\n",
            Self::Toggle => "toggle\n",
            Self::ToggleFullscreen => "toggle-fullscreen\n",
        }
    }

    pub fn from_wire_str(s: &str) -> Option<Self> {
        match s.trim() {
            "toggle-fullscreen" => Some(Self::ToggleFullscreen),
            "toggle" => Some(Self::Toggle),
            "show" => Some(Self::Show),
            _ => None,
        }
    }
}

/// Handle to an active recording border overlay. Dropping it closes the overlay.
pub struct BorderOverlayHandle {
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    _inner: imp::BorderOverlayInner,
}

impl BorderOverlayHandle {
    pub fn close(self) {
        drop(self);
    }
}

/// Attempts to forward a command to an already-running instance.
/// Returns `true` if an existing instance accepted the command.
pub fn try_send_single_instance_command(cmd: SingleInstanceCommand) -> bool {
    imp::try_send_single_instance_command(cmd)
}

/// Starts the single-instance IPC listener on a background thread.
pub fn start_single_instance_listener<F>(on_command: F) -> Result<()>
where
    F: Fn(SingleInstanceCommand) + Send + 'static,
{
    imp::start_single_instance_listener(on_command)
}

/// Copies a file path to the system clipboard.
pub fn copy_path_to_clipboard(path: &str) -> Result<()> {
    imp::copy_path_to_clipboard(path)
}

/// Plays the recording-start audio chime.
pub fn play_sound_start() {
    imp::play_sound_start();
}

/// Plays the recording-stop audio chime.
pub fn play_sound_stop() {
    imp::play_sound_stop();
}

/// Opens a file with the OS default application.
pub fn open_file(path: &str) -> Result<()> {
    imp::open_file(path)
}

/// Reveals a file in the OS file manager.
pub fn reveal_file_in_folder(path: &str) -> Result<()> {
    imp::reveal_file_in_folder(path)
}

/// Prompts the user to select a screen region using the native OS tool (if applicable).
/// On Windows, region selection is handled by the Slint overlay window.
pub fn pick_region() -> Result<Option<(i32, i32, u32, u32)>> {
    imp::pick_region()
}

/// Returns the primary display dimensions `(width, height)`.
pub fn primary_screen_size() -> (u32, u32) {
    imp::primary_screen_size()
}

/// Disables DWM hide/show transition animations on the named window on Windows.
/// Returns `true` if the window was found and updated.
#[cfg(target_os = "windows")]
pub fn disable_window_transitions(window_title: &str) -> bool {
    imp::disable_window_transitions(window_title)
}

#[cfg(not(target_os = "windows"))]
pub fn disable_window_transitions(_window_title: &str) -> bool {
    false
}

/// Flushes DWM compositor frames after hiding a window on Windows.
#[cfg(target_os = "windows")]
pub fn flush_compositor() {
    imp::flush_compositor()
}

#[cfg(not(target_os = "windows"))]
pub fn flush_compositor() {}

/// Captures the primary screen as RGBA8 pixels directly into `rgba_out`.
/// Returns `Some((width, height))` on success, or `None` if capture fails.
#[cfg(target_os = "windows")]
pub fn capture_primary_screenshot_into(rgba_out: &mut [u8]) -> Option<(u32, u32)> {
    imp::capture_primary_screenshot_into(rgba_out)
}

#[cfg(not(target_os = "windows"))]
pub fn capture_primary_screenshot_into(_rgba_out: &mut [u8]) -> Option<(u32, u32)> {
    None
}

/// Spawns `ffmpeg` to capture the given screen region into `output_file`.
pub fn spawn_ffmpeg_capture(
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    output_file: &Path,
) -> Result<Child> {
    imp::spawn_ffmpeg_capture(x, y, width, height, output_file)
}

/// Gracefully stops `ffmpeg` so the MP4 `moov` atom is finalized properly.
pub fn stop_ffmpeg_gracefully(child: &mut Child) -> Result<()> {
    imp::stop_ffmpeg_gracefully(child)
}

/// Spawns a click-through recording border overlay excluded from capture.
pub fn spawn_recording_border(
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    ffmpeg_pid: u32,
) -> Option<BorderOverlayHandle> {
    imp::spawn_recording_border(x, y, width, height, ffmpeg_pid)
        .map(|_inner| BorderOverlayHandle { _inner })
}

/// Excludes a Slint window with the given title from screen capture (Windows-only; no-op on Linux).
pub fn exclude_slint_window_from_capture(title: &str) {
    imp::exclude_slint_window_from_capture(title);
}

/// Returns whether launch-at-startup is currently enabled for the current user.
pub fn is_autostart_enabled() -> bool {
    imp::is_autostart_enabled()
}

/// Enables or disables launch-at-startup for the current user.
pub fn set_autostart_enabled(enabled: bool) -> Result<()> {
    imp::set_autostart_enabled(enabled)
}
