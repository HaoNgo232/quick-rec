#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use anyhow::Result;
use global_hotkey::hotkey::HotKey;
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use quick_rec_lib::deskboard::Deskboard;
use quick_rec_lib::platform::{self, SingleInstanceCommand};
use quick_rec_lib::preview::PreviewPlayer;
use quick_rec_lib::recorder::{Recorder, Rect};
use quick_rec_lib::settings::{
    format_hotkey_display, parse_hotkey, Settings, FALLBACK_FULLSCREEN_HOTKEY,
    FALLBACK_REGION_HOTKEY,
};
use quick_rec_lib::vault::{ClipRecord, Vault};
use slint::{ComponentHandle, Image, ModelRc, Rgba8Pixel, SharedPixelBuffer, VecModel};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Mutex;
use std::time::Duration;
use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIconBuilder, TrayIconEvent};

slint::include_modules!();

#[derive(Clone)]
enum PendingDelete {
    Single(ClipRecord),
    All,
}

struct AppController {
    vault: Vault,
    recorder: Recorder,
    settings: Mutex<Settings>,
    recordings_dir: PathBuf,
    preview_player: Mutex<Option<PreviewPlayer>>,
    preview_duration_ms: Mutex<i64>,
    preview_playing: Mutex<bool>,
    new_clip_id: Mutex<Option<i64>>,
    pending_delete: Mutex<Option<PendingDelete>>,
    hotkey_manager: Mutex<Option<GlobalHotKeyManager>>,
    registered_region_hk: Mutex<Option<HotKey>>,
    registered_fullscreen_hk: Mutex<Option<HotKey>>,
    region_hk_id: Mutex<Option<u32>>,
    fullscreen_hk_id: Mutex<Option<u32>>,
    pill_window: RefCell<Option<RecordingPillWindow>>,
    pill_timer: slint::Timer,
}

impl AppController {
    fn new(vault: Vault, settings: Settings, recordings_dir: PathBuf) -> Self {
        Self {
            vault,
            recorder: Recorder::new(),
            settings: Mutex::new(settings),
            recordings_dir,
            preview_player: Mutex::new(None),
            preview_duration_ms: Mutex::new(0),
            preview_playing: Mutex::new(false),
            new_clip_id: Mutex::new(None),
            pending_delete: Mutex::new(None),
            hotkey_manager: Mutex::new(GlobalHotKeyManager::new().ok()),
            registered_region_hk: Mutex::new(None),
            registered_fullscreen_hk: Mutex::new(None),
            region_hk_id: Mutex::new(None),
            fullscreen_hk_id: Mutex::new(None),
            pill_window: RefCell::new(None),
            pill_timer: slint::Timer::default(),
        }
    }

    fn register_hotkeys(&self, ui: &AppWindow) {
        let mut mgr_guard = self.hotkey_manager.lock().unwrap();
        let Some(mgr) = mgr_guard.as_mut() else {
            return;
        };

        if let Some(old) = self.registered_region_hk.lock().unwrap().take() {
            let _ = mgr.unregister(old);
        }
        if let Some(old) = self.registered_fullscreen_hk.lock().unwrap().take() {
            let _ = mgr.unregister(old);
        }

        let settings = self.settings.lock().unwrap().clone();
        let mut fallback_used = false;
        let mut fallback_notes = Vec::new();
        let mut active_region_str = format_hotkey_display(&settings.region_hotkey);
        let mut active_fullscreen_str = format_hotkey_display(&settings.fullscreen_hotkey);

        // Region hotkey
        match parse_hotkey(&settings.region_hotkey) {
            Ok(hk) if mgr.register(hk).is_ok() => {
                *self.region_hk_id.lock().unwrap() = Some(hk.id());
                *self.registered_region_hk.lock().unwrap() = Some(hk);
            }
            _ => {
                if let Ok(fb) = parse_hotkey(FALLBACK_REGION_HOTKEY) {
                    if mgr.register(fb).is_ok() {
                        *self.region_hk_id.lock().unwrap() = Some(fb.id());
                        *self.registered_region_hk.lock().unwrap() = Some(fb);
                        fallback_used = true;
                        active_region_str = format_hotkey_display(FALLBACK_REGION_HOTKEY);
                        fallback_notes.push(format!(
                            "{} reserved; using {}",
                            format_hotkey_display(&settings.region_hotkey),
                            format_hotkey_display(FALLBACK_REGION_HOTKEY)
                        ));
                    }
                }
            }
        }

        // Fullscreen hotkey
        match parse_hotkey(&settings.fullscreen_hotkey) {
            Ok(hk) if mgr.register(hk).is_ok() => {
                *self.fullscreen_hk_id.lock().unwrap() = Some(hk.id());
                *self.registered_fullscreen_hk.lock().unwrap() = Some(hk);
            }
            _ => {
                if let Ok(fb) = parse_hotkey(FALLBACK_FULLSCREEN_HOTKEY) {
                    if mgr.register(fb).is_ok() {
                        *self.fullscreen_hk_id.lock().unwrap() = Some(fb.id());
                        *self.registered_fullscreen_hk.lock().unwrap() = Some(fb);
                        fallback_used = true;
                        active_fullscreen_str = format_hotkey_display(FALLBACK_FULLSCREEN_HOTKEY);
                        fallback_notes.push(format!(
                            "{} reserved; using {}",
                            format_hotkey_display(&settings.fullscreen_hotkey),
                            format_hotkey_display(FALLBACK_FULLSCREEN_HOTKEY)
                        ));
                    }
                }
            }
        }

        ui.set_region_hotkey(active_region_str.into());
        ui.set_fullscreen_hotkey(active_fullscreen_str.into());
        ui.set_fallback_hotkey_active(fallback_used);
        ui.set_fallback_hotkey_note(fallback_notes.join(" • ").into());
    }

    fn refresh_clips(&self, ui: &AppWindow) {
        let all_records = self.vault.list(500, 0).unwrap_or_default();
        let pending = self.pending_delete.lock().unwrap().clone();
        let new_id = *self.new_clip_id.lock().unwrap();
        let query = ui.get_search_query().to_string().to_lowercase();

        let visible_records: Vec<ClipRecord> = all_records
            .into_iter()
            .filter(|r| match &pending {
                Some(PendingDelete::Single(d)) => r.id != d.id,
                Some(PendingDelete::All) => false,
                None => true,
            })
            .collect();

        let total_count = visible_records.len() as i32;
        let total_bytes: u64 = visible_records.iter().map(|r| r.file_size_bytes).sum();

        let filtered: Vec<ClipItem> = visible_records
            .into_iter()
            .filter(|r| {
                if query.is_empty() {
                    return true;
                }
                let fname = Path::new(&r.file_path)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("")
                    .to_lowercase();
                fname.contains(&query) || r.created_at.to_lowercase().contains(&query)
            })
            .map(|r| clip_record_to_item(&r, new_id == Some(r.id)))
            .collect();

        ui.set_total_clips_count(total_count);
        ui.set_total_size_text(format_bytes(total_bytes).into());
        ui.set_clips(ModelRc::new(VecModel::from(filtered)));
    }

    fn commit_pending_delete(&self) {
        let pending = self.pending_delete.lock().unwrap().take();
        match pending {
            Some(PendingDelete::Single(clip)) => {
                let _ = self.vault.delete(clip.id, true);
            }
            Some(PendingDelete::All) => {
                let _ = self.vault.clear_all(true);
            }
            None => {}
        }
    }

    fn hide_recording_pill(&self) {
        self.pill_timer.stop();
        if let Some(pill) = self.pill_window.borrow_mut().take() {
            let _ = pill.hide();
        }
    }

    fn show_recording_pill(
        &self,
        ui: &AppWindow,
        rect: Rect,
        new_clip_timer: &Rc<slint::Timer>,
        ctrl: &Rc<Self>,
    ) {
        self.hide_recording_pill();

        let Ok(pill) = RecordingPillWindow::new() else {
            return;
        };
        pill.set_elapsed_text("00:00".into());
        pill.set_hotkey_hint(ui.get_region_hotkey());

        let ui_weak = ui.as_weak();
        let nct = Rc::clone(new_clip_timer);
        let ctrl_c = Rc::clone(ctrl);
        pill.on_stop_clicked(move || {
            if let Some(u) = ui_weak.upgrade() {
                ctrl_c.stop_recording(&u, &nct, &ctrl_c);
            }
        });

        let _ = pill.show();
        platform::exclude_slint_window_from_capture("Quick Rec - Recording");

        let (sw, sh) = platform::primary_screen_size();
        let size = pill.window().size();
        let pill_w = if size.width > 0 { size.width as i32 } else { 220 };
        let pill_h = if size.height > 0 { size.height as i32 } else { 40 };
        let gap = 8;

        let max_x = (sw as i32 - pill_w - 8).max(8);
        let px = (rect.x + (rect.width as i32 - pill_w) / 2).clamp(8, max_x);

        let above_y = rect.y - pill_h - gap;
        let below_y = rect.y + rect.height as i32 + gap;
        let py = if above_y >= 8 {
            above_y
        } else if below_y + pill_h <= sh as i32 - 8 {
            below_y
        } else {
            12
        };

        pill.window()
            .set_position(slint::WindowPosition::Physical(slint::PhysicalPosition::new(
                px, py,
            )));

        let pill_weak = pill.as_weak();
        let start_time = std::time::Instant::now();
        self.pill_timer.start(
            slint::TimerMode::Repeated,
            Duration::from_secs(1),
            move || {
                if let Some(p) = pill_weak.upgrade() {
                    let secs = start_time.elapsed().as_secs();
                    p.set_elapsed_text(format!("{:02}:{:02}", secs / 60, secs % 60).into());
                }
            },
        );

        *self.pill_window.borrow_mut() = Some(pill);
    }

    fn start_recording_with_rect(
        &self,
        ui: &AppWindow,
        rect: Rect,
        new_clip_timer: &Rc<slint::Timer>,
        ctrl: &Rc<Self>,
    ) {
        let filename = format!("rec_{}.mp4", chrono::Utc::now().format("%Y%m%d_%H%M%S"));
        let output_path = self.recordings_dir.join(filename);
        match self.recorder.start(rect, &output_path) {
            Ok(()) => {
                Deskboard::play_sound_start();
                ui.set_is_recording(true);
                self.show_recording_pill(ui, rect, new_clip_timer, ctrl);
            }
            Err(e) => {
                show_toast(ui, &format!("Failed to start recording: {}", e), "");
            }
        }
    }

    fn stop_recording(&self, ui: &AppWindow, new_clip_timer: &slint::Timer, ctrl: &Rc<Self>) {
        self.hide_recording_pill();
        match self.recorder.stop() {
            Ok((output_path, duration_ms, rect, _reported_size)) => {
                let file_size = match Recorder::validate_finalized_output(&output_path) {
                    Ok(size) => size,
                    Err(e) => {
                        ui.set_is_recording(false);
                        // Region flow hid the Vault; re-show so the error toast is visible.
                        let _ = ui.show();
                        show_toast(ui, &format!("Recording failed: {}", e), "");
                        return;
                    }
                };
                Deskboard::play_sound_stop();
                ui.set_is_recording(false);

                let path_str = output_path.to_string_lossy().to_string();
                match self
                    .vault
                    .save(&path_str, duration_ms, rect.width, rect.height, file_size)
                {
                    Ok(record) => {
                        let _ = Deskboard::copy_path(&record.file_path);
                        *self.new_clip_id.lock().unwrap() = Some(record.id);

                        let ui_weak = ui.as_weak();
                        let ctrl_clone = Rc::clone(ctrl);
                        new_clip_timer.start(
                            slint::TimerMode::SingleShot,
                            Duration::from_secs(3),
                            move || {
                                *ctrl_clone.new_clip_id.lock().unwrap() = None;
                                if let Some(u) = ui_weak.upgrade() {
                                    ctrl_clone.refresh_clips(&u);
                                }
                            },
                        );

                        self.refresh_clips(ui);
                        let _ = ui.show();
                        show_toast(ui, "Recording saved & path copied", "");
                    }
                    Err(e) => {
                        // Region flow hid the Vault; re-show so the error toast is visible.
                        let _ = ui.show();
                        show_toast(ui, &format!("Failed to save clip: {}", e), "");
                    }
                }
            }
            Err(e) => {
                ui.set_is_recording(false);
                // Region flow hid the Vault; re-show so the error toast is visible.
                let _ = ui.show();
                show_toast(ui, &format!("Failed to stop recording: {}", e), "");
            }
        }
    }

    fn stop_preview(&self, ui: &AppWindow) {
        if let Some(player) = self.preview_player.lock().unwrap().take() {
            player.stop();
        }
        *self.preview_playing.lock().unwrap() = false;
        ui.set_preview_open(false);
        ui.set_preview_playing(false);
        ui.set_preview_has_frame(false);
    }
}

fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.1} KB", b / KB)
    } else {
        format!("{} B", bytes)
    }
}

fn format_duration_ms(ms: i64) -> String {
    let total_secs = (ms.max(0) / 1000) as u64;
    let mins = total_secs / 60;
    let secs = total_secs % 60;
    format!("{:02}:{:02}", mins, secs)
}

fn clip_record_to_item(r: &ClipRecord, is_new: bool) -> ClipItem {
    let thumb_path_str = r.thumbnail_path.clone().unwrap_or_default();
    let (thumbnail, has_thumbnail) = if !thumb_path_str.is_empty() {
        match Image::load_from_path(Path::new(&thumb_path_str)) {
            Ok(img) => (img, true),
            Err(_) => (Image::default(), false),
        }
    } else {
        (Image::default(), false)
    };

    ClipItem {
        id: r.id as i32,
        file_path: r.file_path.clone().into(),
        thumbnail_path: thumb_path_str.into(),
        thumbnail,
        has_thumbnail,
        duration_text: format_duration_ms(r.duration_ms).into(),
        resolution_text: format!("{}×{}", r.width, r.height).into(),
        size_text: format_bytes(r.file_size_bytes).into(),
        created_at_text: r.created_at.clone().into(),
        is_new,
    }
}

fn show_toast(ui: &AppWindow, message: &str, action_label: &str) {
    ui.set_toast_message(message.into());
    ui.set_toast_action_label(action_label.into());
    ui.set_toast_visible(true);
}

fn build_tray_icon_image() -> Icon {
    let size = 16usize;
    let mut rgba = vec![0u8; size * size * 4];
    for y in 0..size {
        for x in 0..size {
            let idx = (y * size + x) * 4;
            let in_center = (4..12).contains(&x) && (4..12).contains(&y);
            if in_center {
                rgba[idx] = 220;
                rgba[idx + 1] = 38;
                rgba[idx + 2] = 38;
                rgba[idx + 3] = 255;
            } else {
                rgba[idx] = 24;
                rgba[idx + 1] = 24;
                rgba[idx + 2] = 27;
                rgba[idx + 3] = 255;
            }
        }
    }
    Icon::from_rgba(rgba, size as u32, size as u32).expect("valid tray icon")
}

fn trigger_toggle_region(
    ui: &AppWindow,
    ctrl: &Rc<AppController>,
    new_clip_timer: &Rc<slint::Timer>,
    overlay_holder: &Rc<RefCell<Option<RegionOverlayWindow>>>,
) {
    if ctrl.recorder.is_recording() {
        ctrl.stop_recording(ui, new_clip_timer, ctrl);
        return;
    }

    if cfg!(target_os = "windows") {
        let was_visible = ui.window().is_visible();
        if was_visible {
            platform::disable_window_transitions("Quick Rec");
            let _ = ui.hide();
            platform::flush_compositor();
        }
        let (sw, sh) = platform::primary_screen_size();

        // Lazily create and reuse RegionOverlayWindow so subsequent captures
        // skip OpenGL context & window initialization overhead.
        if overlay_holder.borrow().is_none() {
            if let Ok(overlay) = RegionOverlayWindow::new() {
                let ui_weak = ui.as_weak();
                let ctrl_clone = Rc::clone(ctrl);
                let nct_clone = Rc::clone(new_clip_timer);
                let holder_clone = Rc::clone(overlay_holder);
                overlay.on_region_selected(move |x, y, w, h| {
                    platform::disable_window_transitions("Quick Rec - Select Region");
                    if let Some(ov) = holder_clone.borrow().as_ref() {
                        let _ = ov.hide();
                    }
                    let rect = Rect::new(x, y, w.max(0) as u32, h.max(0) as u32).normalized();
                    if rect.width >= 10 && rect.height >= 10 {
                        if let Some(u) = ui_weak.upgrade() {
                            ctrl_clone.start_recording_with_rect(&u, rect, &nct_clone, &ctrl_clone);
                        }
                    } else if let Some(u) = ui_weak.upgrade() {
                        let _ = u.show();
                    }
                });

                let ui_weak_cancel = ui.as_weak();
                let holder_cancel = Rc::clone(overlay_holder);
                overlay.on_canceled(move || {
                    platform::disable_window_transitions("Quick Rec - Select Region");
                    if let Some(ov) = holder_cancel.borrow().as_ref() {
                        let _ = ov.hide();
                    }
                    if let Some(u) = ui_weak_cancel.upgrade() {
                        let _ = u.show();
                    }
                });

                *overlay_holder.borrow_mut() = Some(overlay);
            }
        }

        if let Some(overlay) = overlay_holder.borrow().as_ref() {
            // Capture directly into Slint's SharedPixelBuffer to avoid extra copies.
            // Clear any stale backdrop if capture fails so an earlier snapshot never leaks.
            let captured = if sw > 0 && sh > 0 {
                let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(sw, sh);
                if platform::capture_primary_screenshot_into(buf.make_mut_bytes()).is_some() {
                    Some(Image::from_rgba8(buf))
                } else {
                    None
                }
            } else {
                None
            };
            overlay.set_backdrop(captured.unwrap_or_default());
            overlay.set_is_dragging(false);
            let scale = overlay.window().scale_factor().max(1.0);
            overlay.set_screen_width(sw as f32 / scale);
            overlay.set_screen_height(sh as f32 / scale);
            overlay
                .window()
                .set_position(slint::PhysicalPosition::new(0, 0));
            overlay
                .window()
                .set_size(slint::PhysicalSize::new(sw, sh));
            let _ = overlay.show();
        }
    } else if let Ok(Some(rect)) = Recorder::pick_region() {
        ctrl.start_recording_with_rect(ui, rect, new_clip_timer, ctrl);
    }
}

fn trigger_toggle_fullscreen(
    ui: &AppWindow,
    ctrl: &Rc<AppController>,
    new_clip_timer: &Rc<slint::Timer>,
) {
    if ctrl.recorder.is_recording() {
        ctrl.stop_recording(ui, new_clip_timer, ctrl);
    } else {
        let (sw, sh) = platform::primary_screen_size();
        let rect = Rect::new(0, 0, sw, sh).normalized();
        ctrl.start_recording_with_rect(ui, rect, new_clip_timer, ctrl);
    }
}

fn main() -> Result<()> {
    // 1. Single-instance CLI forwarding
    let args: Vec<String> = std::env::args().collect();
    let cli_cmd = if args.iter().any(|a| a == "--toggle") {
        SingleInstanceCommand::Toggle
    } else if args.iter().any(|a| a == "--toggle-fullscreen") {
        SingleInstanceCommand::ToggleFullscreen
    } else {
        SingleInstanceCommand::Show
    };

    if platform::try_send_single_instance_command(cli_cmd) {
        return Ok(());
    }

    // 2. Initialize storage, vault, settings
    let data_dir = dirs::data_local_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("quick-rec");
    let recordings_dir = dirs::video_dir()
        .map(|v| v.join("QuickRec"))
        .unwrap_or_else(|| data_dir.join("recordings"));
    let db_path = data_dir.join("vault.db");
    let thumb_dir = data_dir.join("thumbnails");

    let vault = Vault::new(&db_path, &thumb_dir)?;
    let settings = Settings::load().unwrap_or_default();
    let ctrl = Rc::new(AppController::new(vault, settings, recordings_dir));

    // 3. Create Slint AppWindow
    let ui = AppWindow::new()?;
    // Platform key names drive Slint labels (Win on Windows, Super elsewhere).
    ui.set_meta_key_name(if cfg!(target_os = "windows") {
        "Win"
    } else {
        "Super"
    }
    .into());
    ui.set_hotkey_example_text(
        format!(
            "Examples: {}+Shift+R, Ctrl+Shift+R, Alt+F9",
            ui.get_meta_key_name()
        )
        .into(),
    );
    ctrl.register_hotkeys(&ui);
    ctrl.refresh_clips(&ui);

    // Hide instead of quit when closing window
    let ui_weak_close = ui.as_weak();
    ui.window().on_close_requested(move || {
        if let Some(u) = ui_weak_close.upgrade() {
            let _ = u.hide();
        }
        slint::CloseRequestResponse::HideWindow
    });

    // Timers
    let undo_timer = Rc::new(slint::Timer::default());
    let copied_timer = Rc::new(slint::Timer::default());
    let new_clip_timer = Rc::new(slint::Timer::default());
    let overlay_holder: Rc<RefCell<Option<RegionOverlayWindow>>> = Rc::new(RefCell::new(None));
    let tray_icon_holder: Rc<RefCell<Option<tray_icon::TrayIcon>>> = Rc::new(RefCell::new(None));

    // 4. Wire UI callbacks
    {
        let ui_weak = ui.as_weak();
        let ctrl_c = Rc::clone(&ctrl);
        ui.on_search_changed(move |_| {
            if let Some(u) = ui_weak.upgrade() {
                ctrl_c.refresh_clips(&u);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctrl_c = Rc::clone(&ctrl);
        ui.on_clear_search(move || {
            if let Some(u) = ui_weak.upgrade() {
                u.set_search_query("".into());
                ctrl_c.refresh_clips(&u);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctrl_c = Rc::clone(&ctrl);
        let nct = Rc::clone(&new_clip_timer);
        let ov = Rc::clone(&overlay_holder);
        ui.on_toggle_record(move || {
            if let Some(u) = ui_weak.upgrade() {
                trigger_toggle_region(&u, &ctrl_c, &nct, &ov);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctrl_c = Rc::clone(&ctrl);
        let nct = Rc::clone(&new_clip_timer);
        ui.on_toggle_record_fullscreen(move || {
            if let Some(u) = ui_weak.upgrade() {
                trigger_toggle_fullscreen(&u, &ctrl_c, &nct);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctrl_c = Rc::clone(&ctrl);
        let ct = Rc::clone(&copied_timer);
        ui.on_copy_clip_path(move |id| {
            if let Some(u) = ui_weak.upgrade() {
                if let Ok(records) = ctrl_c.vault.list(500, 0) {
                    if let Some(rec) = records.into_iter().find(|r| r.id == id as i64) {
                        if Deskboard::copy_path(&rec.file_path).is_ok() {
                            u.set_copied_clip_id(id);
                            let ui_w2 = u.as_weak();
                            ct.start(
                                slint::TimerMode::SingleShot,
                                Duration::from_secs(2),
                                move || {
                                    if let Some(u2) = ui_w2.upgrade() {
                                        u2.set_copied_clip_id(-1);
                                    }
                                },
                            );
                        }
                    }
                }
            }
        });
    }
    {
        let ctrl_c = Rc::clone(&ctrl);
        ui.on_open_clip_external(move |id| {
            if let Ok(records) = ctrl_c.vault.list(500, 0) {
                if let Some(rec) = records.into_iter().find(|r| r.id == id as i64) {
                    let _ = Deskboard::open_file(&rec.file_path);
                }
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctrl_c = Rc::clone(&ctrl);
        let ut = Rc::clone(&undo_timer);
        ui.on_delete_clip(move |id| {
            if let Some(u) = ui_weak.upgrade() {
                ctrl_c.commit_pending_delete();
                if let Ok(records) = ctrl_c.vault.list(500, 0) {
                    if let Some(rec) = records.into_iter().find(|r| r.id == id as i64) {
                        *ctrl_c.pending_delete.lock().unwrap() = Some(PendingDelete::Single(rec));
                        ctrl_c.refresh_clips(&u);
                        show_toast(&u, "Clip deleted", "Undo");

                        let ui_w2 = u.as_weak();
                        let ctrl_c2 = Rc::clone(&ctrl_c);
                        ut.start(
                            slint::TimerMode::SingleShot,
                            Duration::from_secs(5),
                            move || {
                                ctrl_c2.commit_pending_delete();
                                if let Some(u2) = ui_w2.upgrade() {
                                    u2.set_toast_visible(false);
                                    ctrl_c2.refresh_clips(&u2);
                                }
                            },
                        );
                    }
                }
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctrl_c = Rc::clone(&ctrl);
        let ut = Rc::clone(&undo_timer);
        ui.on_clear_vault(move || {
            if let Some(u) = ui_weak.upgrade() {
                ctrl_c.commit_pending_delete();
                if let Ok(records) = ctrl_c.vault.list(500, 0) {
                    if records.is_empty() {
                        return;
                    }
                    *ctrl_c.pending_delete.lock().unwrap() = Some(PendingDelete::All);
                    ctrl_c.refresh_clips(&u);
                    show_toast(&u, "All clips cleared", "Undo");

                    let ui_w2 = u.as_weak();
                    let ctrl_c2 = Rc::clone(&ctrl_c);
                    ut.start(
                        slint::TimerMode::SingleShot,
                        Duration::from_secs(5),
                        move || {
                            ctrl_c2.commit_pending_delete();
                            if let Some(u2) = ui_w2.upgrade() {
                                u2.set_toast_visible(false);
                                ctrl_c2.refresh_clips(&u2);
                            }
                        },
                    );
                }
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctrl_c = Rc::clone(&ctrl);
        let ut = Rc::clone(&undo_timer);
        ui.on_toast_action(move || {
            ut.stop();
            *ctrl_c.pending_delete.lock().unwrap() = None;
            if let Some(u) = ui_weak.upgrade() {
                u.set_toast_visible(false);
                ctrl_c.refresh_clips(&u);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        ui.on_dismiss_toast(move || {
            if let Some(u) = ui_weak.upgrade() {
                u.set_toast_visible(false);
            }
        });
    }

    // Preview callbacks
    {
        let ui_weak = ui.as_weak();
        let ctrl_c = Rc::clone(&ctrl);
        ui.on_preview_clip(move |id| {
            if let Some(u) = ui_weak.upgrade() {
                ctrl_c.stop_preview(&u);
                u.set_settings_open(false);
                if let Ok(records) = ctrl_c.vault.list(500, 0) {
                    if let Some(rec) = records.into_iter().find(|r| r.id == id as i64) {
                        let fname = Path::new(&rec.file_path)
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("clip.mp4")
                            .to_string();
                        u.set_preview_filename(fname.into());
                        u.set_preview_path(rec.file_path.clone().into());
                        u.set_preview_open(true);
                        u.set_preview_loading(true);
                        u.set_preview_playing(true);
                        u.set_preview_progress(0.0);
                        *ctrl_c.preview_duration_ms.lock().unwrap() = rec.duration_ms;
                        *ctrl_c.preview_playing.lock().unwrap() = true;

                        let ui_w2 = u.as_weak();
                        let dur_ms = rec.duration_ms.max(1);
                        match PreviewPlayer::start(
                            PathBuf::from(&rec.file_path),
                            rec.width,
                            rec.height,
                            move |buf: SharedPixelBuffer<Rgba8Pixel>, pts_secs: f64| {
                                let ui_w3 = ui_w2.clone();
                                let _ = slint::invoke_from_event_loop(move || {
                                    if let Some(u3) = ui_w3.upgrade() {
                                        u3.set_preview_frame(Image::from_rgba8(buf));
                                        u3.set_preview_has_frame(true);
                                        u3.set_preview_loading(false);
                                        let total_s = dur_ms as f64 / 1000.0;
                                        let prog = (pts_secs / total_s).clamp(0.0, 1.0) as f32;
                                        u3.set_preview_progress(prog);
                                        let pos_text = format!(
                                            "{} / {}",
                                            format_duration_ms((pts_secs * 1000.0) as i64),
                                            format_duration_ms(dur_ms)
                                        );
                                        u3.set_preview_position_text(pos_text.into());
                                    }
                                });
                            },
                        ) {
                            Ok(player) => {
                                *ctrl_c.preview_player.lock().unwrap() = Some(player);
                            }
                            Err(e) => {
                                eprintln!("[Preview] failed to start decoder: {}", e);
                                u.set_preview_loading(false);
                            }
                        }
                    }
                }
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctrl_c = Rc::clone(&ctrl);
        ui.on_close_preview(move || {
            if let Some(u) = ui_weak.upgrade() {
                ctrl_c.stop_preview(&u);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctrl_c = Rc::clone(&ctrl);
        ui.on_toggle_preview_play_pause(move || {
            if let Some(player) = ctrl_c.preview_player.lock().unwrap().as_ref() {
                player.toggle_play_pause();
            }
            let mut playing = ctrl_c.preview_playing.lock().unwrap();
            *playing = !*playing;
            if let Some(u) = ui_weak.upgrade() {
                u.set_preview_playing(*playing);
            }
        });
    }
    {
        let ctrl_c = Rc::clone(&ctrl);
        ui.on_seek_preview(move |progress| {
            let dur_ms = *ctrl_c.preview_duration_ms.lock().unwrap();
            let target_secs = (dur_ms as f64 / 1000.0) * (progress as f64).clamp(0.0, 1.0);
            if let Some(player) = ctrl_c.preview_player.lock().unwrap().as_ref() {
                player.seek(target_secs);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        ui.on_reveal_preview_in_folder(move || {
            if let Some(u) = ui_weak.upgrade() {
                let p = u.get_preview_path().to_string();
                let _ = Deskboard::reveal_file_in_folder(&p);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        ui.on_open_preview_external(move || {
            if let Some(u) = ui_weak.upgrade() {
                let p = u.get_preview_path().to_string();
                let _ = Deskboard::open_file(&p);
            }
        });
    }

    // Settings callbacks
    {
        let ui_weak = ui.as_weak();
        let ctrl_c = Rc::clone(&ctrl);
        ui.on_open_settings(move || {
            if let Some(u) = ui_weak.upgrade() {
                ctrl_c.stop_preview(&u);
                let s = ctrl_c.settings.lock().unwrap().clone();
                u.set_settings_region_hotkey(format_hotkey_display(&s.region_hotkey).into());
                u.set_settings_fullscreen_hotkey(
                    format_hotkey_display(&s.fullscreen_hotkey).into(),
                );
                u.set_settings_open(true);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctrl_c = Rc::clone(&ctrl);
        let tray_c = Rc::clone(&tray_icon_holder);
        ui.on_save_settings(move |r, f| {
            if let Some(u) = ui_weak.upgrade() {
                {
                    let mut s = ctrl_c.settings.lock().unwrap();
                    s.region_hotkey = r.to_string();
                    s.fullscreen_hotkey = f.to_string();
                    let _ = s.save();
                }
                ctrl_c.register_hotkeys(&u);
                if let Some(ref tray) = *tray_c.borrow() {
                    let tip = format!(
                        "Quick Rec — Region: {} | Fullscreen: {}",
                        u.get_region_hotkey(),
                        u.get_fullscreen_hotkey()
                    );
                    let _ = tray.set_tooltip(Some(tip));
                }
                u.set_settings_open(false);
                show_toast(&u, "Settings saved", "");
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctrl_c = Rc::clone(&ctrl);
        ui.on_reset_settings_defaults(move || {
            if let Some(u) = ui_weak.upgrade() {
                let mut s = ctrl_c.settings.lock().unwrap();
                s.reset_defaults();
                u.set_settings_region_hotkey(
                    format_hotkey_display(&s.region_hotkey).into(),
                );
                u.set_settings_fullscreen_hotkey(
                    format_hotkey_display(&s.fullscreen_hotkey).into(),
                );
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        ui.on_cancel_settings(move || {
            if let Some(u) = ui_weak.upgrade() {
                u.set_settings_open(false);
            }
        });
    }

    // 5. Single-instance listener (forwarded via channel to UI thread)
    let (single_tx, single_rx) = crossbeam_channel::unbounded::<SingleInstanceCommand>();
    let _ = platform::start_single_instance_listener(move |cmd| {
        let _ = single_tx.send(cmd);
    });

    // 6. System Tray
    let tray_menu = Menu::new();
    let item_show = MenuItem::new("Show Vault", true, None);
    let item_region = MenuItem::new("Record Region", true, None);
    let item_fullscreen = MenuItem::new("Record Fullscreen", true, None);
    #[cfg(target_os = "windows")]
    let autostart_label = "Start on Windows Startup";
    #[cfg(not(target_os = "windows"))]
    let autostart_label = "Launch at Startup";
    let item_autostart = CheckMenuItem::new(
        autostart_label,
        true,
        platform::is_autostart_enabled(),
        None,
    );
    let item_quit = MenuItem::new("Quit", true, None);
    let _ = tray_menu.append_items(&[
        &item_show,
        &item_region,
        &item_fullscreen,
        &PredefinedMenuItem::separator(),
        &item_autostart,
        &PredefinedMenuItem::separator(),
        &item_quit,
    ]);

    let show_id = item_show.id().clone();
    let region_id = item_region.id().clone();
    let fullscreen_id = item_fullscreen.id().clone();
    let autostart_id = item_autostart.id().clone();
    let quit_id = item_quit.id().clone();

    let tray_tooltip = format!(
        "Quick Rec — Region: {} | Fullscreen: {}",
        ui.get_region_hotkey(),
        ui.get_fullscreen_hotkey()
    );
    let tray_icon = TrayIconBuilder::new()
        .with_menu(Box::new(tray_menu))
        .with_tooltip(tray_tooltip)
        .with_icon(build_tray_icon_image())
        .build()
        .ok();
    *tray_icon_holder.borrow_mut() = tray_icon;

    // 7. Poll hotkeys & tray events on UI thread (50ms)
    let event_timer = slint::Timer::default();
    {
        let ui_weak = ui.as_weak();
        let ctrl_c = Rc::clone(&ctrl);
        let nct = Rc::clone(&new_clip_timer);
        let ov = Rc::clone(&overlay_holder);
        let transitions_disabled = Rc::new(std::cell::Cell::new(false));
        event_timer.start(
            slint::TimerMode::Repeated,
            Duration::from_millis(50),
            move || {
                let Some(u) = ui_weak.upgrade() else {
                    return;
                };
                if !transitions_disabled.get() && platform::disable_window_transitions("Quick Rec")
                {
                    transitions_disabled.set(true);
                }

                while let Ok(ev) = GlobalHotKeyEvent::receiver().try_recv() {
                    if ev.state == HotKeyState::Pressed {
                        let r_id = *ctrl_c.region_hk_id.lock().unwrap();
                        let f_id = *ctrl_c.fullscreen_hk_id.lock().unwrap();
                        if Some(ev.id) == r_id {
                            trigger_toggle_region(&u, &ctrl_c, &nct, &ov);
                        } else if Some(ev.id) == f_id {
                            trigger_toggle_fullscreen(&u, &ctrl_c, &nct);
                        }
                    }
                }

                while let Ok(ev) = MenuEvent::receiver().try_recv() {
                    if ev.id == show_id {
                        let _ = u.show();
                    } else if ev.id == region_id {
                        trigger_toggle_region(&u, &ctrl_c, &nct, &ov);
                    } else if ev.id == fullscreen_id {
                        trigger_toggle_fullscreen(&u, &ctrl_c, &nct);
                    } else if ev.id == autostart_id {
                        let target = item_autostart.is_checked();
                        if let Err(e) = platform::set_autostart_enabled(target) {
                            eprintln!("Failed to update autostart setting: {e}");
                            item_autostart.set_checked(!target);
                        }
                    } else if ev.id == quit_id {
                        ctrl_c.commit_pending_delete();
                        let _ = slint::quit_event_loop();
                    }
                }

                while let Ok(TrayIconEvent::DoubleClick { .. }) =
                    TrayIconEvent::receiver().try_recv()
                {
                    let _ = u.show();
                }

                while let Ok(cmd) = single_rx.try_recv() {
                    match cmd {
                        SingleInstanceCommand::Show => {
                            let _ = u.show();
                        }
                        SingleInstanceCommand::Toggle => {
                            trigger_toggle_region(&u, &ctrl_c, &nct, &ov);
                        }
                        SingleInstanceCommand::ToggleFullscreen => {
                            trigger_toggle_fullscreen(&u, &ctrl_c, &nct);
                        }
                    }
                }
            },
        );
    }

    ui.show()?;
    slint::run_event_loop_until_quit()?;
    ctrl.commit_pending_delete();
    Ok(())
}
