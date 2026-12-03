use crate::platform;
use anyhow::Result;

pub struct Deskboard;

impl Deskboard {
    pub fn copy_path(path: &str) -> Result<()> {
        platform::copy_path_to_clipboard(path)
    }

    pub fn play_sound_start() {
        platform::play_sound_start();
    }

    pub fn play_sound_stop() {
        platform::play_sound_stop();
    }

    pub fn open_file(path: &str) -> Result<()> {
        platform::open_file(path)
    }

    pub fn reveal_file_in_folder(path: &str) -> Result<()> {
        platform::reveal_file_in_folder(path)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_deskboard_clipboard_smoke() {
        // Test clipboard initialization does not panic
        let clip_res = arboard::Clipboard::new();
        assert!(clip_res.is_ok() || std::env::var("CI").is_ok());
    }
}
