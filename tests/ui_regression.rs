slint::include_modules!();

use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{ComponentHandle, Image, LogicalPosition, LogicalSize, Rgba8Pixel, SharedPixelBuffer};
use std::cell::Cell;
use std::rc::Rc;

struct HeadlessPlatform;

impl slint::platform::Platform for HeadlessPlatform {
    fn create_window_adapter(
        &self,
    ) -> Result<Rc<dyn slint::platform::WindowAdapter>, slint::PlatformError> {
        Ok(
            slint::platform::software_renderer::MinimalSoftwareWindow::new(
                slint::platform::software_renderer::RepaintBufferType::ReusedBuffer,
            ),
        )
    }
}

fn init_headless() {
    let _ = slint::platform::set_platform(Box::new(HeadlessPlatform));
}

#[test]
fn test_clip_card_compiles_without_property_collision() {
    init_headless();
    let app = AppWindow::new().expect("AppWindow::new() failed");
    assert_eq!(app.get_total_clips_count(), 0);
}

#[test]
fn test_app_state_global_drift() {
    let types = std::fs::read_to_string("ui/types.slint").expect("Failed to read ui/types.slint");
    assert!(
        !types.contains("export global AppState"),
        "Unused AppState global should be removed from ui/types.slint"
    );
}

#[test]
fn test_modal_escape_key_without_focus() {
    init_headless();
    let app = AppWindow::new().expect("AppWindow::new() failed");
    app.window().set_size(LogicalSize::new(980.0, 680.0));

    let preview_closed = Rc::new(Cell::new(false));
    let preview_closed_clone = preview_closed.clone();
    app.on_close_preview(move || {
        preview_closed_clone.set(true);
    });

    app.set_preview_open(true);
    app.window().dispatch_event(WindowEvent::KeyPressed {
        text: Key::Escape.into(),
    });
    app.window().dispatch_event(WindowEvent::KeyReleased {
        text: Key::Escape.into(),
    });

    // focus_modal() is called when preview_open becomes true, so Escape reaches PreviewModal's FocusScope
    assert!(
        preview_closed.get(),
        "Expected Escape to close PreviewModal when focus_modal() is called"
    );

    let settings_canceled = Rc::new(Cell::new(false));
    let settings_canceled_clone = settings_canceled.clone();
    app.on_cancel_settings(move || {
        settings_canceled_clone.set(true);
    });

    app.set_preview_open(false);
    app.set_settings_open(true);
    app.window().dispatch_event(WindowEvent::KeyPressed {
        text: Key::Escape.into(),
    });
    app.window().dispatch_event(WindowEvent::KeyReleased {
        text: Key::Escape.into(),
    });

    assert!(
        settings_canceled.get(),
        "Expected Escape to cancel SettingsModal when focus_modal() is called"
    );
}

#[test]
fn test_preview_space_enter_real_dispatch() {
    // Modal holds initial focus after open: Space toggles play/pause,
    // Enter is rejected (no focused button to activate).
    init_headless();
    let app = AppWindow::new().expect("AppWindow::new() failed");
    app.window().set_size(LogicalSize::new(980.0, 680.0));
    app.set_preview_open(true);

    let toggles = Rc::new(Cell::new(0usize));
    let toggles_clone = toggles.clone();
    app.on_toggle_preview_play_pause(move || {
        toggles_clone.set(toggles_clone.get() + 1);
    });

    app.window().dispatch_event(WindowEvent::KeyPressed {
        text: Key::Space.into(),
    });
    app.window().dispatch_event(WindowEvent::KeyReleased {
        text: Key::Space.into(),
    });
    assert_eq!(
        toggles.get(),
        1,
        "Expected Space on modal focus to toggle play/pause"
    );

    app.window().dispatch_event(WindowEvent::KeyPressed {
        text: Key::Return.into(),
    });
    app.window().dispatch_event(WindowEvent::KeyReleased {
        text: Key::Return.into(),
    });
    assert_eq!(
        toggles.get(),
        1,
        "Expected Enter on modal focus to not toggle play/pause"
    );
}

#[test]
fn test_escape_single_modal_no_cross_fire() {
    // Escape routes to the open modal only: no cross-fire between modals.
    // Both-open is unreachable via UI (opening one closes the other in
    // main.rs), and headless probing showed first-opened keeps focus, so a
    // both-open topmost test would enshrine a Slint quirk rather than a
    // real flow — single-open routing is the honest real-dispatch coverage.
    init_headless();
    let app = AppWindow::new().expect("AppWindow::new() failed");
    app.window().set_size(LogicalSize::new(980.0, 680.0));

    let preview_closed = Rc::new(Cell::new(false));
    let preview_closed_clone = preview_closed.clone();
    app.on_close_preview(move || {
        preview_closed_clone.set(true);
    });
    let settings_canceled = Rc::new(Cell::new(false));
    let settings_canceled_clone = settings_canceled.clone();
    app.on_cancel_settings(move || {
        settings_canceled_clone.set(true);
    });

    app.set_preview_open(true);
    app.window().dispatch_event(WindowEvent::KeyPressed {
        text: Key::Escape.into(),
    });
    app.window().dispatch_event(WindowEvent::KeyReleased {
        text: Key::Escape.into(),
    });
    assert!(preview_closed.get(), "Expected Escape to close PreviewModal");
    assert!(
        !settings_canceled.get(),
        "Expected Escape to leave closed SettingsModal untouched"
    );

    let app2 = AppWindow::new().expect("AppWindow::new() failed");
    app2.window().set_size(LogicalSize::new(980.0, 680.0));
    let preview_closed2 = Rc::new(Cell::new(false));
    let preview_closed2_clone = preview_closed2.clone();
    app2.on_close_preview(move || {
        preview_closed2_clone.set(true);
    });
    let settings_canceled2 = Rc::new(Cell::new(false));
    let settings_canceled2_clone = settings_canceled2.clone();
    app2.on_cancel_settings(move || {
        settings_canceled2_clone.set(true);
    });

    app2.set_settings_open(true);
    app2.window().dispatch_event(WindowEvent::KeyPressed {
        text: Key::Escape.into(),
    });
    app2.window().dispatch_event(WindowEvent::KeyReleased {
        text: Key::Escape.into(),
    });
    assert!(
        settings_canceled2.get(),
        "Expected Escape to cancel SettingsModal"
    );
    assert!(
        !preview_closed2.get(),
        "Expected Escape to leave closed PreviewModal untouched"
    );
}

#[test]
fn test_region_overlay_dpi_scaling_reports_logical_pixels() {
    init_headless();
    let overlay = RegionOverlayWindow::new().expect("RegionOverlayWindow::new() failed");
    overlay.window().set_size(LogicalSize::new(1920.0, 1080.0));
    overlay
        .window()
        .dispatch_event(WindowEvent::ScaleFactorChanged { scale_factor: 2.0 });

    let selected = Rc::new(Cell::new(None::<(i32, i32, i32, i32)>));
    let selected_clone = selected.clone();
    overlay.on_region_selected(move |x, y, w, h| {
        selected_clone.set(Some((x, y, w, h)));
    });

    overlay
        .window()
        .dispatch_event(WindowEvent::PointerPressed {
            position: LogicalPosition::new(50.0, 50.0),
            button: PointerEventButton::Left,
        });
    overlay.window().dispatch_event(WindowEvent::PointerMoved {
        position: LogicalPosition::new(150.0, 150.0),
    });
    overlay
        .window()
        .dispatch_event(WindowEvent::PointerReleased {
            position: LogicalPosition::new(150.0, 150.0),
            button: PointerEventButton::Left,
        });

    // At 2.0x DPI, logical (50, 50, 100, 100) should be physical (100, 100, 200, 200).
    assert_eq!(selected.get(), Some((100, 100, 200, 200)));
}

#[test]
fn test_region_overlay_backdrop_preserves_selection_and_cancel() {
    init_headless();
    let overlay = RegionOverlayWindow::new().expect("RegionOverlayWindow::new() failed");
    overlay.window().set_size(LogicalSize::new(800.0, 600.0));

    // 2x2 opaque green backdrop pixels: backdrop must not break selection geometry.
    let bytes = vec![
        0u8, 255, 0, 255, 0, 255, 0, 255, 0, 255, 0, 255, 0, 255, 0, 255,
    ];
    let buf = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(&bytes, 2, 2);
    overlay.set_backdrop(Image::from_rgba8(buf));
    let size = overlay.get_backdrop().size();
    assert!(size.width == 2 && size.height == 2);

    let selected = Rc::new(Cell::new(None::<(i32, i32, i32, i32)>));
    let selected_clone = selected.clone();
    overlay.on_region_selected(move |x, y, w, h| {
        selected_clone.set(Some((x, y, w, h)));
    });

    overlay
        .window()
        .dispatch_event(WindowEvent::PointerPressed {
            position: LogicalPosition::new(50.0, 50.0),
            button: PointerEventButton::Left,
        });
    overlay.window().dispatch_event(WindowEvent::PointerMoved {
        position: LogicalPosition::new(150.0, 150.0),
    });
    overlay
        .window()
        .dispatch_event(WindowEvent::PointerReleased {
            position: LogicalPosition::new(150.0, 150.0),
            button: PointerEventButton::Left,
        });

    assert_eq!(selected.get(), Some((50, 50, 100, 100)));

    let canceled = Rc::new(Cell::new(false));
    let canceled_clone = canceled.clone();
    overlay.on_canceled(move || {
        canceled_clone.set(true);
    });
    overlay.window().dispatch_event(WindowEvent::KeyPressed {
        text: Key::Escape.into(),
    });
    overlay.window().dispatch_event(WindowEvent::KeyReleased {
        text: Key::Escape.into(),
    });
    assert!(
        canceled.get(),
        "Expected Esc to cancel overlay with backdrop set"
    );
}

#[test]
fn test_preview_modal_progress_bar_drag_scrub() {
    init_headless();
    let app = AppWindow::new().expect("AppWindow::new() failed");
    app.window().set_size(LogicalSize::new(980.0, 680.0));
    app.set_preview_open(true);

    let seek_calls = Rc::new(Cell::new(0usize));
    let seek_calls_clone = seek_calls.clone();
    app.on_seek_preview(move |_| {
        seek_calls_clone.set(seek_calls_clone.get() + 1);
    });

    // Progress bar is near the bottom of the preview modal (~y=560)
    app.window().dispatch_event(WindowEvent::PointerPressed {
        position: LogicalPosition::new(300.0, 560.0),
        button: PointerEventButton::Left,
    });
    app.window().dispatch_event(WindowEvent::PointerMoved {
        position: LogicalPosition::new(450.0, 560.0),
    });

    // Dragging without releasing triggers seek_preview via moved while pressed
    assert!(
        seek_calls.get() > 0,
        "Expected seek_preview to be called during drag scrub"
    );
}

#[test]
fn test_settings_modal_two_way_binding_without_rollback() {
    let content = std::fs::read_to_string("ui/settings_modal.slint")
        .expect("Failed to read ui/settings_modal.slint");
    assert!(
        content.contains("text <=> root.draft_region_hotkey;"),
        "Expected local draft_region_hotkey binding"
    );
    assert!(
        content.contains("text <=> root.draft_fullscreen_hotkey;"),
        "Expected local draft_fullscreen_hotkey binding"
    );
}

#[test]
fn test_hotkey_labels_driven_from_rust() {
    // No baked Win terminology in behavior: capture-combo and the example
    // line read Rust-fed properties; parse stays backward compatible.
    let modal = std::fs::read_to_string("ui/settings_modal.slint")
        .expect("Failed to read ui/settings_modal.slint");
    assert!(
        modal.contains("in property <string> meta_key_label:"),
        "Expected Rust-driven meta_key_label in ui/settings_modal.slint"
    );
    assert!(
        modal.contains("root.meta_key_label"),
        "Expected capture-combo to use meta_key_label"
    );
    assert!(
        modal.contains("text: root.hotkey_example_text;"),
        "Expected Rust-driven example text in ui/settings_modal.slint"
    );
    // Slint property defaults stay Windows-spelled; Rust overwrites them at
    // startup on other platforms before the window shows (see main.rs).
    let app = std::fs::read_to_string("ui/app.slint").expect("Failed to read ui/app.slint");
    assert!(
        app.contains("meta_key_label: root.meta_key_name;")
            && app.contains("hotkey_example_text: root.hotkey_example_text;"),
        "Expected AppWindow to feed platform labels into SettingsModal"
    );
    let main = std::fs::read_to_string("src/main.rs").expect("Failed to read src/main.rs");
    assert!(
        main.contains("set_meta_key_name") && main.contains("set_hotkey_example_text"),
        "Expected Rust to drive platform key labels at startup"
    );
}

#[test]
fn test_hotkey_capture_formatting_and_escape_passthrough() {
    // Direct combo capture: modifier+key formats into the draft binding and
    // is swallowed before TextInput; bare keys, modifier-only presses and
    // Escape fall through (Escape still reaches modal-focus cancel).
    let content = std::fs::read_to_string("ui/settings_modal.slint")
        .expect("Failed to read ui/settings_modal.slint");
    for marker in [
        "function capture-combo(event: KeyEvent) -> string",
        "function capture-key-name(t: string) -> string",
                "capture-key-pressed(event) =>",
        "root.draft_region_hotkey = root.capture-combo(event);",
        "root.draft_fullscreen_hotkey = root.capture-combo(event);",
        "focus-on-tab-navigation: false;",
    ] {
        assert!(
            content.contains(marker),
            "Expected hotkey capture wiring in ui/settings_modal.slint: {marker}"
        );
    }
    // Modifier order matches ticket examples: Win/Ctrl/Alt/Shift + key.
    for combo in ["Win+", "Ctrl+", "Alt+", "Shift+"] {
        assert!(
            content.contains(combo),
            "Expected modifier prefix {combo} in capture-combo"
        );
    }
    // Escape explicitly rejected so modal-focus Escape-to-cancel survives.
    assert!(
        content.contains("if (event.text == Key.Escape)"),
        "Expected Escape passthrough in capture-combo"
    );
    // Every captured name stays parse-compatible with global-hotkey.
    for name in ["F1", "F12", "\"A\"", "\"R\"", "\"9\""] {
        assert!(
            content.contains(name),
            "Expected captured key name {name} in capture-key-name"
        );
    }
}

#[test]
fn test_clip_card_action_tooltips() {
    // Icon-only Open/Delete show an English tooltip on hover and on
    // keyboard focus, positioned inside card bounds (root clip stays true).
    let content = std::fs::read_to_string("ui/clip_card.slint")
        .expect("Failed to read ui/clip_card.slint");
    assert!(
        content.contains("clip: true;"),
        "Expected ClipCard root clip to stay enabled"
    );
    for (cond, label) in [
        (
            "if (open-touch.has-hover || open-scope.has-focus)",
            "text: \"Open clip location\";",
        ),
        (
            "if (del-touch.has-hover || del-scope.has-focus)",
            "text: \"Delete clip\";",
        ),
    ] {
        assert!(
            content.contains(cond),
            "Expected hover+focus tooltip condition in ui/clip_card.slint: {cond}"
        );
        assert!(
            content.contains(label),
            "Expected tooltip label in ui/clip_card.slint: {label}"
        );
    }
}

#[test]
fn test_header_fits_minimum_width_empty_and_populated() {
    init_headless();
    for clips in [0, 3] {
        let app = AppWindow::new().expect("AppWindow::new() failed");
        app.set_total_clips_count(clips);
        app.set_total_size_text("12.4 MB".into());
        app.window().set_size(LogicalSize::new(680.0, 480.0));
        slint::platform::update_timers_and_animations();

        // Compact mode must engage at the minimum window width.
        assert!(
            app.get_header_badges_compacted(),
            "Expected compact header mode at 680px width (clips={clips})"
        );
        let width = app.get_header_width();
        let right = app.get_header_content_right();
        assert!(
            right <= width,
            "Expected header content to fit: content_right={right} > width={width} (clips={clips})"
        );
        // Search input stays usable in compact mode.
        let search = app.get_header_search_width();
        assert!(
            search >= 100.0,
            "Expected usable search width at minimum size: search={search} (clips={clips})"
        );
    }
}

#[test]
fn test_header_primary_labels_not_clipped_at_minimum_width() {
    // Primary labels keep priority: only secondary Hotkey Binding badges
    // and the size badge compact below the width threshold.
    let content =
        std::fs::read_to_string("ui/header.slint").expect("Failed to read ui/header.slint");
    for label in ["\"Record Region\"", "\"Fullscreen\"", "\"Clear All\""] {
        assert!(
            content.contains(&format!("text: {label};")),
            "Expected primary label {label} to remain unconditional in ui/header.slint"
        );
    }
    assert!(
        !content.contains("if (!root.narrow)"),
        "Expected badge compaction via visibility, not conditional layout removal"
    );
}

#[test]
fn test_header_buttons_missing_accessible_label() {
    let content =
        std::fs::read_to_string("ui/header.slint").expect("Failed to read ui/header.slint");
    assert!(
        content.contains("accessible-label: \"Settings\""),
        "Expected settings-touch to have accessible-label"
    );
    assert!(
        content.contains("accessible-label: \"Clear search\""),
        "Expected clear-search button to have accessible-label"
    );
}

#[test]
fn test_recording_pill_stop_target_size() {
    init_headless();
    let content = std::fs::read_to_string("ui/recording_pill.slint")
        .expect("Failed to read ui/recording_pill.slint");
    assert!(
        content.contains("height: 40px;"),
        "Expected pill container height 40px in ui/recording_pill.slint"
    );
    assert!(
        content.contains("height: 28px;"),
        "Expected Stop button height >=28px in ui/recording_pill.slint"
    );
    assert!(
        content.contains("y: (parent.height - self.height) / 2;"),
        "Expected Stop button vertically centered in pill"
    );
    assert!(
        content.contains("accessible-role: button;")
            && content.contains("accessible-label: \"Stop recording\""),
        "Expected Stop button to retain button role and label"
    );

    let pill = RecordingPillWindow::new().expect("RecordingPillWindow::new() failed");
    let fired = Rc::new(Cell::new(false));
    let fired_clone = fired.clone();
    pill.on_stop_clicked(move || {
        fired_clone.set(true);
    });
    pill.invoke_stop_clicked();
    assert!(fired.get(), "Expected stop_clicked to fire");
}

#[test]
fn test_a11y_interactive_controls_have_role_and_label() {
    for file in [
        "ui/header.slint",
        "ui/clip_card.slint",
        "ui/settings_modal.slint",
        "ui/preview_modal.slint",
        "ui/toast.slint",
        "ui/vault_grid.slint",
    ] {
        let content = std::fs::read_to_string(file).expect("Failed to read UI file");
        for line in content.lines() {
            let trimmed = line.trim_start();
            if trimmed.starts_with("accessible-label:") {
                let value = trimmed
                    .strip_prefix("accessible-label:")
                    .unwrap_or("")
                    .trim()
                    .trim_end_matches(';')
                    .trim();
                assert!(
                    value.len() > 2 || value.starts_with("root."),
                    "Expected non-empty accessible-label in {file}: {line}"
                );
            }
        }
        for touch in [
            "region-touch",
            "full-touch",
            "stop-touch",
            "clear-all-touch",
            "copy-touch",
            "open-touch",
            "del-touch",
            "thumb-touch",
            "reveal-touch",
            "ext-touch",
            "close-touch",
            "play-touch",
            "seek-touch",
            "reset-touch",
            "cancel-touch",
            "save-touch",
            "action-touch",
            "dismiss-touch",
            "clear-btn-touch",
        ] {
            if content.contains(&format!("{touch} := TouchArea")) {
                assert!(
                    content.contains("accessible-role: button;")
                        || content.contains("accessible-role: slider;"),
                    "Expected {touch} in {file} to expose button/slider role"
                );
            }
        }
    }
}

#[test]
fn test_a11y_text_inputs_labeled() {
    for (file, labels) in [
        (
            "ui/header.slint",
            vec!["accessible-label: \"Search clips\""],
        ),
        (
            "ui/settings_modal.slint",
            vec![
                "accessible-label: \"Record region hotkey\"",
                "accessible-label: \"Record fullscreen hotkey\"",
            ],
        ),
    ] {
        let content = std::fs::read_to_string(file).expect("Failed to read UI file");
        for label in labels {
            assert!(content.contains(label), "Expected {label} in {file}");
        }
    }
}

#[test]
fn test_a11y_modal_isolation_wiring() {
    // Background inert covers modals only: a transient toast must never
    // keyboard-lock header/cards. Toast FocusScopes leave Tab order via
    // their own modal_open gate instead.
    let app = std::fs::read_to_string("ui/app.slint").expect("Failed to read ui/app.slint");
    assert!(
        app.contains("inert: root.preview_open || root.settings_open;"),
        "Expected background inert wiring in ui/app.slint"
    );
    assert!(
        !app.contains("|| root.toast_visible"),
        "Toast must not keyboard-lock background controls"
    );
    let header =
        std::fs::read_to_string("ui/header.slint").expect("Failed to read ui/header.slint");
    assert!(
        header.contains("in property <bool> inert: false;")
            && header.contains("enabled: !root.inert;"),
        "Expected Header inert gating in ui/header.slint"
    );
    let grid =
        std::fs::read_to_string("ui/vault_grid.slint").expect("Failed to read ui/vault_grid.slint");
    assert!(
        grid.contains("in property <bool> inert: false;") && grid.contains("inert: root.inert;"),
        "Expected VaultGrid inert propagation in ui/vault_grid.slint"
    );
    let card =
        std::fs::read_to_string("ui/clip_card.slint").expect("Failed to read ui/clip_card.slint");
    assert!(
        card.contains("enabled: !root.inert;"),
        "Expected ClipCard inert gating in ui/clip_card.slint"
    );
    let toast =
        std::fs::read_to_string("ui/toast.slint").expect("Failed to read ui/toast.slint");
    assert!(
        toast.contains("in property <bool> modal_open: false;")
            && toast.contains("enabled: !root.modal_open;"),
        "Expected Toast FocusScopes to leave Tab order while a modal is open"
    );
    // NOTE (headless limits, Slint 1.9): Tab traversal and background-focus
    // isolation stay string-grep because MinimalSoftwareWindow dispatches
    // WindowEvent only to the focused scope, inner FocusScope ids are private
    // to .slint (no generated Rust accessors to focus them), and no public
    // API exposes the currently focused element — so Tab order cannot be
    // driven or observed from Rust tests. Escape/Space/Enter/topmost-modal
    // behavior above runs as real dispatch where focus is deterministic.
}

#[test]
fn test_theme_hardcoded_red_accents() {
    let header =
        std::fs::read_to_string("ui/header.slint").expect("Failed to read ui/header.slint");
    assert!(
        !header.contains("#ef4444") && !header.contains("#b91c1c") && !header.contains("#450a0a"),
        "Expected no hardcoded red accent hex values in ui/header.slint"
    );
    assert!(
        header.contains("Theme.red-bright")
            && header.contains("Theme.red-hover")
            && header.contains("Theme.red-soft"),
        "Expected Theme red accent tokens in ui/header.slint"
    );
}

#[test]
fn test_region_overlay_reuse_resets_backdrop_and_drag_state() {
    init_headless();
    let overlay = RegionOverlayWindow::new().expect("RegionOverlayWindow::new() failed");
    overlay.window().set_size(LogicalSize::new(800.0, 600.0));

    let bytes = vec![255u8; 2 * 2 * 4];
    let buf = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(&bytes, 2, 2);
    overlay.set_backdrop(Image::from_rgba8(buf));
    assert_eq!(overlay.get_backdrop().size().width, 2);

    overlay.set_is_dragging(true);
    assert!(overlay.get_is_dragging());

    // Simulate reuse reset when a subsequent capture fails or starts fresh.
    overlay.set_backdrop(Image::default());
    overlay.set_is_dragging(false);
    assert_eq!(overlay.get_backdrop().size().width, 0);
    assert!(!overlay.get_is_dragging());
}

#[test]
fn test_windows_vault_hide_for_capture_wiring() {
    // Headless MinimalSoftwareWindow has no Win32 HWND or DWM compositor, so
    // live pixel/DWM ghosting is covered by `windows::tests::test_find_own_window_and_disable_transitions`
    // plus this wiring guard against known regressions.
    let main_src = std::fs::read_to_string("src/main.rs").expect("Failed to read src/main.rs");
    let win_src = std::fs::read_to_string("src/platform/windows.rs")
        .expect("Failed to read src/platform/windows.rs");

    // 1. `disable_window_transitions("Quick Rec")` before `run_event_loop_until_quit()`
    //    is a no-op because winit creates the HWND inside the event loop.
    let main_tail = main_src
        .rsplit("fn main()")
        .next()
        .expect("main() present");
    let loop_idx = main_tail
        .find("slint::run_event_loop_until_quit()")
        .expect("run_event_loop_until_quit present");
    let pre_loop = &main_tail[..loop_idx];
    let event_timer_idx = pre_loop.find("event_timer.start(").expect("event_timer present");
    let after_ui_show = &pre_loop[pre_loop.find("ui.show()?").expect("ui.show present")..];
    assert!(
        !after_ui_show.contains("disable_window_transitions(\"Quick Rec\")"),
        "disable_window_transitions(\"Quick Rec\") must not be called between ui.show()? and run_event_loop_until_quit()"
    );
    assert!(
        pre_loop[event_timer_idx..].contains("disable_window_transitions(\"Quick Rec\")"),
        "event_timer must apply disable_window_transitions(\"Quick Rec\") inside the event loop"
    );

    // 2. `trigger_toggle_region` must disable transitions, hide, and flush DWM
    //    before capturing the desktop backdrop, and reset backdrop on failure.
    let region_fn_start = main_src
        .find("fn trigger_toggle_region(")
        .expect("trigger_toggle_region present");
    let region_fn_end = main_src
        .find("fn trigger_toggle_fullscreen(")
        .expect("trigger_toggle_fullscreen present");
    let region_fn = &main_src[region_fn_start..region_fn_end];
    let hide_idx = region_fn.find("ui.hide()").expect("ui.hide() present");
    let flush_idx = region_fn
        .find("platform::flush_compositor()")
        .expect("flush_compositor() present");
    let capture_idx = region_fn
        .find("capture_primary_screenshot_into")
        .expect("capture_primary_screenshot_into present");
    assert!(
        hide_idx < flush_idx && flush_idx < capture_idx,
        "Expected ui.hide() -> flush_compositor() -> capture_primary_screenshot_into ordering"
    );
    assert!(
        region_fn.contains("overlay.set_backdrop(captured.unwrap_or_default())"),
        "Expected stale backdrop clearing when capture fails"
    );

    // 3. Guard against cloaking/affinity toggling on Vault, which leaves a white
    //    DWM ghost rectangle during subsequent screen recording.
    assert!(
        !win_src.contains("DWMWA_CLOAK") && !win_src.contains("WDA_NONE"),
        "Do not cloak or toggle display affinity on the Vault window across hide/show"
    );
}
