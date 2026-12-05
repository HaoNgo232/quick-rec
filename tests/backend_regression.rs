use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use quick_rec_lib::platform::{self, SingleInstanceCommand};
use quick_rec_lib::preview::PreviewPlayer;
use quick_rec_lib::recorder::Recorder;
use quick_rec_lib::settings::Settings;
use quick_rec_lib::vault::Vault;
use tempfile::TempDir;

/// Helper to create a Vault in a temporary directory.
fn temp_vault() -> (TempDir, Vault) {
    let dir = TempDir::new().expect("create temp dir");
    let db_path = dir.path().join("vault.db");
    let thumb_dir = dir.path().join("thumbs");
    let vault = Vault::new(&db_path, &thumb_dir).expect("open vault");
    (dir, vault)
}

#[test]
fn settings_save_to_bare_relative_filename() {
    let dir = TempDir::new().expect("create temp dir");
    let orig_dir = std::env::current_dir().expect("get cwd");
    std::env::set_current_dir(dir.path()).expect("set cwd");

    let res = Settings::default().save_to(Path::new("settings_bare.json"));

    std::env::set_current_dir(orig_dir).expect("restore cwd");
    assert!(
        res.is_ok(),
        "Saving to a bare relative filename should succeed, got: {:?}",
        res.err()
    );
}

#[test]
fn platform_from_wire_str_rejects_trailing_garbage() {
    assert_eq!(
        SingleInstanceCommand::from_wire_str("show-extra"),
        None,
        "Prefix matching should not accept 'show-extra' as Show"
    );
    assert_eq!(
        SingleInstanceCommand::from_wire_str("toggle-anything"),
        None,
        "Prefix matching should not accept 'toggle-anything' as Toggle"
    );
}

#[test]
fn vault_delete_remove_file_false_removes_thumbnail() {
    let (dir, vault) = temp_vault();
    let video_path = dir.path().join("clip1.mp4");
    std::fs::write(&video_path, b"fake mp4").expect("write fake mp4");

    let rec = vault
        .save(video_path.to_str().unwrap(), 1000, 100, 100, 8)
        .expect("save record");

    if let Some(thumb_path) = rec.thumbnail_path.as_deref() {
        assert!(Path::new(thumb_path).exists(), "thumbnail file created");
        vault.delete(rec.id, false).expect("delete record");
        assert!(
            video_path.exists(),
            "video file should be kept when remove_file=false"
        );
        assert!(
            !Path::new(thumb_path).exists(),
            "thumbnail file should be removed when record is deleted with remove_file=false"
        );
    }
}

#[test]
fn vault_insert_duplicate_does_not_leave_orphan_thumbnail() {
    let (dir, vault) = temp_vault();
    let video_path = dir.path().join("dup.mp4");
    std::fs::write(&video_path, b"fake mp4").expect("write fake mp4");
    let thumb_dir = dir.path().join("thumbs");

    let _rec1 = vault
        .save(video_path.to_str().unwrap(), 1000, 100, 100, 8)
        .expect("first save");

    let count_before = std::fs::read_dir(&thumb_dir).unwrap().count();
    let res2 = vault.save(video_path.to_str().unwrap(), 1000, 100, 100, 8);
    assert!(res2.is_err(), "duplicate file_path save should fail");

    let count_after = std::fs::read_dir(&thumb_dir).unwrap().count();
    assert_eq!(
        count_before, count_after,
        "failed duplicate save should not leave an orphan thumbnail"
    );
}

#[test]
fn vault_delete_propagates_io_error_before_removing_row() {
    let (dir, vault) = temp_vault();
    // Create a non-empty directory at video_path so std::fs::remove_file fails with PermissionDenied / IsADirectory
    let video_path = dir.path().join("locked_dir.mp4");
    std::fs::create_dir_all(video_path.join("inner")).expect("create dir");

    let rec = vault
        .save(video_path.to_str().unwrap(), 1000, 100, 100, 0)
        .expect("save record");

    let del_res = vault.delete(rec.id, true);
    assert!(
        del_res.is_err(),
        "delete(id, true) should return an error when file removal fails, got Ok(())"
    );
}

#[test]
fn preview_open_missing_file_reports_error_or_does_not_hang() {
    let start = Instant::now();
    let player = PreviewPlayer::start(
        PathBuf::from("nonexistent_video_12345.mp4"),
        320,
        240,
        |_, _| {},
    );
    drop(player);
    assert!(
        start.elapsed() < Duration::from_secs(3),
        "PreviewPlayer::start + drop should not hang"
    );
}

#[cfg(target_os = "windows")]
#[test]
fn windows_border_overlay_immediate_drop_does_not_hang() {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for _ in 0..5 {
            let handle = platform::spawn_recording_border(100, 100, 200, 200, 0)
                .expect("spawn_recording_border");
            drop(handle);
        }
        let _ = tx.send(());
    });

    rx.recv_timeout(Duration::from_secs(5))
        .expect("BorderOverlayHandle immediate drop deadlocked in GetMessageW");
}

#[test]
fn empty_recording_output_rejected_and_cleaned_up() {
    let (dir, vault) = temp_vault();
    let output_path = dir.path().join("rec_empty.mp4");
    std::fs::write(&output_path, b"").expect("write empty output");

    let res = Recorder::validate_finalized_output(&output_path);
    assert!(
        res.is_err(),
        "0 B output should be rejected, got: {:?}",
        res.ok()
    );
    assert!(
        !output_path.exists(),
        "empty output file should be removed from disk"
    );
    assert_eq!(
        vault.list(10, 0).expect("list vault").len(),
        0,
        "Vault should remain unchanged after empty output"
    );
}

#[test]
fn missing_recording_output_rejected_without_vault_insert() {
    let (dir, vault) = temp_vault();
    let output_path = dir.path().join("rec_missing.mp4");
    assert!(!output_path.exists());

    let res = Recorder::validate_finalized_output(&output_path);
    assert!(res.is_err(), "missing output should be rejected");
    assert_eq!(
        vault.list(10, 0).expect("list vault").len(),
        0,
        "Vault should remain unchanged after missing output"
    );
}

#[test]
fn nonempty_recording_output_passes_validation() {
    let (dir, _vault) = temp_vault();
    let output_path = dir.path().join("rec_ok.mp4");
    std::fs::write(&output_path, b"fake mp4 data").expect("write output");

    let size = Recorder::validate_finalized_output(&output_path).expect("valid output");
    assert_eq!(size, 13);
    assert!(
        output_path.exists(),
        "non-empty output should be kept for Vault indexing"
    );
}
