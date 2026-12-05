use super::SingleInstanceCommand;
use anyhow::{bail, Context, Result};
use arboard::Clipboard;
use std::ffi::OsStr;
use std::io::Write;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{
    BOOL, CloseHandle, COLORREF, ERROR_FILE_NOT_FOUND, ERROR_NO_DATA, ERROR_PIPE_CONNECTED,
    ERROR_SUCCESS, GetLastError, HANDLE, HWND, INVALID_HANDLE_VALUE, LPARAM, LRESULT, RECT, WPARAM,
};
use windows_sys::Win32::Graphics::Dwm::{
    DwmFlush, DwmSetWindowAttribute, DWMWA_TRANSITIONS_FORCEDISABLED,
};
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, CreatePen, CreateSolidBrush, DeleteObject, EndPaint, FillRect, SelectObject,
    PAINTSTRUCT, PS_SOLID,
};
use windows_sys::Win32::Media::Audio::{
    PlaySoundW, SND_ALIAS, SND_ASYNC, SND_NODEFAULT,
};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, ReadFile, WriteFile, FILE_GENERIC_WRITE, OPEN_EXISTING,
    PIPE_ACCESS_INBOUND,
};
use windows_sys::Win32::System::Diagnostics::Debug::MessageBeep;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, PIPE_READMODE_BYTE, PIPE_TYPE_BYTE,
    PIPE_UNLIMITED_INSTANCES, PIPE_WAIT,
};
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
    HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_OPTION_NON_VOLATILE, REG_SZ,
};
use windows_sys::Win32::System::Threading::GetCurrentProcessId;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, EnumWindows, FindWindowW,
    GetMessageW, GetSystemMetrics, GetWindowTextLengthW, GetWindowTextW,
    GetWindowThreadProcessId, PostMessageW, PostQuitMessage, RegisterClassW,
    SetLayeredWindowAttributes, SetWindowDisplayAffinity, TranslateMessage, LWA_COLORKEY,
    MB_ICONASTERISK, MB_OK, MSG, SM_CXSCREEN, SM_CYSCREEN, WDA_EXCLUDEFROMCAPTURE,
    WM_CLOSE, WM_DESTROY, WM_PAINT, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP, WS_VISIBLE,
};

const CREATE_NO_WINDOW: u32 = 0x08000000;

fn to_wide_null(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

fn pipe_name() -> String {
    if let Ok(name) = std::env::var("QUICK_REC_PIPE_NAME") {
        return name;
    }
    let user = std::env::var("USERNAME").unwrap_or_else(|_| "user".to_string());
    let sanitized: String = user
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    format!(r"\\.\pipe\quick-rec-{}", sanitized)
}

pub struct BorderOverlayInner {
    hwnd: Arc<AtomicIsize>,
    closed: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Drop for BorderOverlayInner {
    fn drop(&mut self) {
        self.closed.store(true, Ordering::SeqCst);
        let raw = self.hwnd.load(Ordering::SeqCst);
        if raw != 0 {
            unsafe {
                PostMessageW(raw as HWND, WM_CLOSE, 0, 0);
            }
        }
        if let Some(handle) = self.thread.take() {
            let _ = handle.join();
        }
    }
}

pub fn try_send_single_instance_command(cmd: SingleInstanceCommand) -> bool {
    let wide = to_wide_null(&pipe_name());
    unsafe {
        let handle: HANDLE = CreateFileW(
            wide.as_ptr(),
            FILE_GENERIC_WRITE,
            0,
            std::ptr::null(),
            OPEN_EXISTING,
            0,
            std::ptr::null_mut(),
        );
        if handle == INVALID_HANDLE_VALUE || handle.is_null() {
            return false;
        }
        let bytes = cmd.as_wire_str().as_bytes();
        let mut written: u32 = 0;
        let ok = WriteFile(
            handle,
            bytes.as_ptr(),
            bytes.len() as u32,
            &mut written,
            std::ptr::null_mut(),
        );
        CloseHandle(handle);
        ok != 0
    }
}

pub fn start_single_instance_listener<F>(on_command: F) -> Result<()>
where
    F: Fn(SingleInstanceCommand) + Send + 'static,
{
    let name = pipe_name();
    let wide = to_wide_null(&name);

    // Verify we can create the initial named pipe synchronously so binding errors surface early.
    let initial_pipe = unsafe {
        CreateNamedPipeW(
            wide.as_ptr(),
            PIPE_ACCESS_INBOUND,
            PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT,
            PIPE_UNLIMITED_INSTANCES,
            256,
            256,
            0,
            std::ptr::null(),
        )
    };
    if initial_pipe == INVALID_HANDLE_VALUE || initial_pipe.is_null() {
        bail!("Failed to create Windows named pipe {}", name);
    }

    let initial_raw = initial_pipe as isize;
    std::thread::spawn(move || {
        let mut current_pipe = initial_raw as HANDLE;
        loop {
            let connected = unsafe { ConnectNamedPipe(current_pipe, std::ptr::null_mut()) };
            // A client may connect (and even close) between CreateNamedPipe and
            // ConnectNamedPipe; then it reports ERROR_PIPE_CONNECTED or ERROR_NO_DATA,
            // but any bytes it wrote are still buffered and readable.
            let last_err = unsafe { GetLastError() };
            let connected =
                connected != 0 || matches!(last_err, ERROR_PIPE_CONNECTED | ERROR_NO_DATA);
            if connected {
                let mut buf = [0u8; 64];
                let mut read_bytes: u32 = 0;
                let ok = unsafe {
                    ReadFile(
                        current_pipe,
                        buf.as_mut_ptr(),
                        buf.len() as u32,
                        &mut read_bytes,
                        std::ptr::null_mut(),
                    )
                };
                if ok != 0 && read_bytes > 0 {
                    let msg = String::from_utf8_lossy(&buf[..read_bytes as usize]);
                    if let Some(cmd) = SingleInstanceCommand::from_wire_str(&msg) {
                        on_command(cmd);
                    }
                }
                unsafe {
                    DisconnectNamedPipe(current_pipe);
                }
            }
            unsafe {
                CloseHandle(current_pipe);
            }

            let wide_next = to_wide_null(&name);
            current_pipe = unsafe {
                CreateNamedPipeW(
                    wide_next.as_ptr(),
                    PIPE_ACCESS_INBOUND,
                    PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT,
                    PIPE_UNLIMITED_INSTANCES,
                    256,
                    256,
                    0,
                    std::ptr::null(),
                )
            };
            if current_pipe == INVALID_HANDLE_VALUE || current_pipe.is_null() {
                break;
            }
        }
    });

    Ok(())
}

pub fn copy_path_to_clipboard(path: &str) -> Result<()> {
    if let Ok(mut clipboard) = Clipboard::new() {
        clipboard
            .set_text(path.to_string())
            .context("Failed to write path to Windows clipboard")?;
    }
    Ok(())
}

pub fn play_sound_start() {
    let alias = to_wide_null("SystemNotification");
    unsafe {
        if PlaySoundW(alias.as_ptr(), std::ptr::null_mut(), SND_ALIAS | SND_ASYNC | SND_NODEFAULT)
            == 0
        {
            MessageBeep(MB_OK);
        }
    }
}

pub fn play_sound_stop() {
    let alias = to_wide_null("SystemAsterisk");
    unsafe {
        if PlaySoundW(alias.as_ptr(), std::ptr::null_mut(), SND_ALIAS | SND_ASYNC | SND_NODEFAULT)
            == 0
        {
            MessageBeep(MB_ICONASTERISK);
        }
    }
}

pub fn open_file(path: &str) -> Result<()> {
    Command::new("explorer").arg(path).spawn()?;
    Ok(())
}

pub fn reveal_file_in_folder(path: &str) -> Result<()> {
    Command::new("explorer")
        .arg(format!("/select,{}", path))
        .spawn()?;
    Ok(())
}

pub fn pick_region() -> Result<Option<(i32, i32, u32, u32)>> {
    // On Windows, interactive region selection is provided by the Slint region_overlay window.
    let (w, h) = primary_screen_size();
    Ok(Some((0, 0, w, h)))
}

pub fn primary_screen_size() -> (u32, u32) {
    unsafe {
        let w = GetSystemMetrics(SM_CXSCREEN);
        let h = GetSystemMetrics(SM_CYSCREEN);
        (
            if w > 0 { w as u32 } else { 1920 },
            if h > 0 { h as u32 } else { 1080 },
        )
    }
}

pub fn spawn_ffmpeg_capture(
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    output_file: &Path,
) -> Result<Child> {
    Command::new("ffmpeg")
        .arg("-y")
        .arg("-f")
        .arg("gdigrab")
        .arg("-draw_mouse")
        .arg("1")
        .arg("-offset_x")
        .arg(x.to_string())
        .arg("-offset_y")
        .arg(y.to_string())
        .arg("-video_size")
        .arg(format!("{}x{}", width, height))
        .arg("-i")
        .arg("desktop")
        .arg("-c:v")
        .arg("libx264")
        .arg("-preset")
        .arg("ultrafast")
        .arg("-pix_fmt")
        .arg("yuv420p")
        .arg(output_file)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .context("Failed to spawn ffmpeg on Windows")
}

pub fn stop_ffmpeg_gracefully(child: &mut Child) -> Result<()> {
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(b"q\n");
        let _ = stdin.flush();
    }

    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => return Ok(()),
            Ok(None) => {
                if Instant::now() >= deadline {
                    break;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(_) => break,
        }
    }

    let _ = child.kill();
    let _ = child.wait();
    Ok(())
}

unsafe extern "system" fn border_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            let mut rect: RECT = std::mem::zeroed();
            windows_sys::Win32::UI::WindowsAndMessaging::GetClientRect(hwnd, &mut rect);

            // Black interior is keyed out via LWA_COLORKEY (RGB(0, 0, 0))
            let black_brush = CreateSolidBrush(0x0000_0000);
            FillRect(hdc, &rect, black_brush);
            DeleteObject(black_brush);

            // Draw a 2px red (#DC2626 -> BGR 0x002626DC) border around the interior
            let red_color: COLORREF = 0x0026_26DC;
            let pen = CreatePen(PS_SOLID, 2, red_color);
            let old_pen = SelectObject(hdc, pen);
            let null_brush = windows_sys::Win32::Graphics::Gdi::GetStockObject(
                windows_sys::Win32::Graphics::Gdi::NULL_BRUSH,
            );
            let old_brush = SelectObject(hdc, null_brush);

            windows_sys::Win32::Graphics::Gdi::Rectangle(
                hdc,
                1,
                1,
                rect.right - 1,
                rect.bottom - 1,
            );

            SelectObject(hdc, old_brush);
            SelectObject(hdc, old_pen);
            DeleteObject(pen);
            EndPaint(hwnd, &ps);
            0
        }
        WM_CLOSE => {
            DestroyWindow(hwnd);
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

pub fn spawn_recording_border(
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    _ffmpeg_pid: u32,
) -> Option<BorderOverlayInner> {
    let hwnd_ref = Arc::new(AtomicIsize::new(0));
    let hwnd_thread = hwnd_ref.clone();
    let closed_ref = Arc::new(AtomicBool::new(false));
    let closed_thread = closed_ref.clone();

    let thread = std::thread::spawn(move || unsafe {
        if closed_thread.load(Ordering::SeqCst) {
            return;
        }
        let hinstance = GetModuleHandleW(std::ptr::null());
        let class_name = to_wide_null("QuickRecBorderOverlay");

        let wc = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(border_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: std::ptr::null_mut(),
            hCursor: std::ptr::null_mut(),
            hbrBackground: std::ptr::null_mut(),
            lpszMenuName: std::ptr::null(),
            lpszClassName: class_name.as_ptr(),
        };
        RegisterClassW(&wc);

        let ex_style = WS_EX_TOPMOST
            | WS_EX_TOOLWINDOW
            | WS_EX_LAYERED
            | WS_EX_TRANSPARENT
            | WS_EX_NOACTIVATE;
        let title = to_wide_null("Quick Rec Recording Border");

        let hwnd = CreateWindowExW(
            ex_style,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_POPUP | WS_VISIBLE,
            x - 2,
            y - 2,
            (width as i32) + 4,
            (height as i32) + 4,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            hinstance,
            std::ptr::null(),
        );

        if hwnd.is_null() {
            return;
        }

        // Make black interior transparent and exclude window from screen capture
        SetLayeredWindowAttributes(hwnd, 0x0000_0000, 255, LWA_COLORKEY);
        SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE);

        hwnd_thread.store(hwnd as isize, Ordering::SeqCst);

        if closed_thread.load(Ordering::SeqCst) {
            DestroyWindow(hwnd);
            hwnd_thread.store(0, Ordering::SeqCst);
            return;
        }

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        hwnd_thread.store(0, Ordering::SeqCst);
    });

    Some(BorderOverlayInner {
        hwnd: hwnd_ref,
        closed: closed_ref,
        thread: Some(thread),
    })
}

pub fn exclude_slint_window_from_capture(title: &str) {
    let wide = to_wide_null(title);
    unsafe {
        let hwnd = FindWindowW(std::ptr::null(), wide.as_ptr());
        if !hwnd.is_null() {
            SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE);
        }
    }
}

const AUTOSTART_SUBKEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const AUTOSTART_VALUE_NAME: &str = "QuickRec";

pub fn is_autostart_enabled() -> bool {
    let subkey = to_wide_null(AUTOSTART_SUBKEY);
    let value_name = to_wide_null(AUTOSTART_VALUE_NAME);
    unsafe {
        let mut hkey: HKEY = std::ptr::null_mut();
        if RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ, &mut hkey)
            != ERROR_SUCCESS
        {
            return false;
        }
        let mut val_type: u32 = 0;
        let mut data_len: u32 = 0;
        let status = RegQueryValueExW(
            hkey,
            value_name.as_ptr(),
            std::ptr::null_mut(),
            &mut val_type,
            std::ptr::null_mut(),
            &mut data_len,
        );
        RegCloseKey(hkey);
        status == ERROR_SUCCESS && val_type == REG_SZ && data_len > 2
    }
}

pub fn set_autostart_enabled(enabled: bool) -> Result<()> {
    let subkey = to_wide_null(AUTOSTART_SUBKEY);
    let value_name = to_wide_null(AUTOSTART_VALUE_NAME);

    if enabled {
        let exe = std::env::current_exe().context("Failed to determine current executable path")?;
        let quoted = format!("\"{}\"", exe.display());
        let wide_val = to_wide_null(&quoted);
        let byte_len = (wide_val.len() * std::mem::size_of::<u16>()) as u32;

        unsafe {
            let mut hkey: HKEY = std::ptr::null_mut();
            let open_status = RegCreateKeyExW(
                HKEY_CURRENT_USER,
                subkey.as_ptr(),
                0,
                std::ptr::null(),
                REG_OPTION_NON_VOLATILE,
                KEY_WRITE,
                std::ptr::null(),
                &mut hkey,
                std::ptr::null_mut(),
            );
            if open_status != ERROR_SUCCESS {
                bail!("Failed to open Windows Run registry key (error {})", open_status);
            }
            let set_status = RegSetValueExW(
                hkey,
                value_name.as_ptr(),
                0,
                REG_SZ,
                wide_val.as_ptr() as *const u8,
                byte_len,
            );
            RegCloseKey(hkey);
            if set_status != ERROR_SUCCESS {
                bail!("Failed to write QuickRec autostart registry value (error {})", set_status);
            }
        }
    } else {
        unsafe {
            let mut hkey: HKEY = std::ptr::null_mut();
            let open_status =
                RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_WRITE, &mut hkey);
            if open_status == ERROR_FILE_NOT_FOUND {
                return Ok(());
            }
            if open_status != ERROR_SUCCESS {
                bail!("Failed to open Windows Run registry key (error {})", open_status);
            }
            let del_status = RegDeleteValueW(hkey, value_name.as_ptr());
            RegCloseKey(hkey);
            if del_status != ERROR_SUCCESS && del_status != ERROR_FILE_NOT_FOUND {
                bail!("Failed to delete QuickRec autostart registry value (error {})", del_status);
            }
        }
    }

    Ok(())
}

/// Finds a top-level window owned by the current process whose exact title
/// matches `window_title`. Scoping to `GetCurrentProcessId()` avoids colliding
/// with unrelated Explorer folders or browser tabs that share the same title.
fn find_own_window(window_title: &str) -> Option<HWND> {
    struct Search {
        pid: u32,
        target: Vec<u16>,
        found: HWND,
    }

    unsafe extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let state = &mut *(lparam as *mut Search);
        let mut win_pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut win_pid);
        if win_pid != state.pid {
            return 1;
        }
        let len = GetWindowTextLengthW(hwnd);
        if len < 0 || (len as usize) + 1 != state.target.len() {
            return 1;
        }
        let mut buf = vec![0u16; len as usize + 1];
        let copied = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
        if copied >= 0 && (copied as usize) + 1 == state.target.len() && buf == state.target {
            state.found = hwnd;
            return 0;
        }
        1
    }

    let mut state = Search {
        pid: unsafe { GetCurrentProcessId() },
        target: to_wide_null(window_title),
        found: std::ptr::null_mut(),
    };
    unsafe {
        EnumWindows(Some(enum_proc), &mut state as *mut Search as LPARAM);
    }
    if state.found.is_null() {
        None
    } else {
        Some(state.found)
    }
}

/// Disables DWM hide/show transition animations on the named window owned by
/// this process so `hide()` completes without a ~150ms fade-out animation.
/// Returns `true` if a matching window for this process was found.
pub fn disable_window_transitions(window_title: &str) -> bool {
    let Some(hwnd) = find_own_window(window_title) else {
        return false;
    };
    let disable: i32 = 1;
    unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_TRANSITIONS_FORCEDISABLED as u32,
            &disable as *const i32 as *const _,
            std::mem::size_of::<i32>() as u32,
        ) == 0
    }
}

/// Flushes three DWM compositor frames (~18–50ms depending on refresh rate)
/// after hiding a window so a subsequent screenshot does not capture a stale frame.
pub fn flush_compositor() {
    unsafe {
        let _ = DwmFlush();
        let _ = DwmFlush();
        let _ = DwmFlush();
    }
}

/// Captures the primary screen as RGBA8 pixels directly into `rgba_out`.
/// `rgba_out` must have length `>= w * h * 4` for the current primary screen.
/// Returns `Some((width, height))` on success, or `None` if capture fails.
pub fn capture_primary_screenshot_into(rgba_out: &mut [u8]) -> Option<(u32, u32)> {
    use windows_sys::Win32::Graphics::Gdi::{
        BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC,
        GetDIBits, ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
        DIB_RGB_COLORS, SRCCOPY,
    };

    let (w, h) = primary_screen_size();
    let needed = (w as usize).checked_mul(h as usize)?.checked_mul(4)?;
    if w == 0 || h == 0 || rgba_out.len() < needed {
        return None;
    }
    unsafe {
        let screen_dc = GetDC(std::ptr::null_mut());
        if screen_dc.is_null() {
            return None;
        }
        let mem_dc = CreateCompatibleDC(screen_dc);
        if mem_dc.is_null() {
            ReleaseDC(std::ptr::null_mut(), screen_dc);
            return None;
        }
        let bmp = CreateCompatibleBitmap(screen_dc, w as i32, h as i32);
        if bmp.is_null() {
            DeleteDC(mem_dc);
            ReleaseDC(std::ptr::null_mut(), screen_dc);
            return None;
        }
        let old_obj = SelectObject(mem_dc, bmp);
        let blitted = BitBlt(
            mem_dc,
            0,
            0,
            w as i32,
            h as i32,
            screen_dc,
            0,
            0,
            SRCCOPY,
        );
        SelectObject(mem_dc, old_obj);

        let result = if blitted == 0 {
            None
        } else {
            let mut bmi: BITMAPINFO = std::mem::zeroed();
            bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
            bmi.bmiHeader.biWidth = w as i32;
            // Negative height requests a top-down DIB (no vertical flip needed).
            bmi.bmiHeader.biHeight = -(h as i32);
            bmi.bmiHeader.biPlanes = 1;
            bmi.bmiHeader.biBitCount = 32;
            bmi.bmiHeader.biCompression = BI_RGB;
            let lines = GetDIBits(
                mem_dc,
                bmp,
                0,
                h,
                rgba_out.as_mut_ptr() as *mut _,
                &mut bmi,
                DIB_RGB_COLORS,
            );
            if lines == 0 {
                None
            } else {
                // DIB pixels are BGRA; swap to RGBA in place for Slint.
                for px in rgba_out[..needed].chunks_exact_mut(4) {
                    px.swap(0, 2);
                }
                Some((w, h))
            }
        };

        DeleteObject(bmp);
        DeleteDC(mem_dc);
        ReleaseDC(std::ptr::null_mut(), screen_dc);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        IsWindowVisible, ShowWindow, SW_HIDE, SW_SHOW,
    };

    unsafe extern "system" fn test_wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        DefWindowProcW(hwnd, msg, wparam, lparam)
    }

    fn create_test_window(title: &str) -> HWND {
        let class_name = to_wide_null(&format!("QuickRecTestClass_{}", std::process::id()));
        let title_w = to_wide_null(title);
        unsafe {
            let hinstance = GetModuleHandleW(std::ptr::null());
            let wc = WNDCLASSW {
                lpfnWndProc: Some(test_wnd_proc),
                hInstance: hinstance,
                lpszClassName: class_name.as_ptr(),
                ..std::mem::zeroed()
            };
            let _ = RegisterClassW(&wc);
            CreateWindowExW(
                WS_EX_TOOLWINDOW,
                class_name.as_ptr(),
                title_w.as_ptr(),
                WS_POPUP,
                0,
                0,
                64,
                64,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                hinstance,
                std::ptr::null(),
            )
        }
    }

    #[test]
    fn test_find_own_window_and_disable_transitions() {
        let title = format!("QuickRecHideTest_{}", std::process::id());
        let hwnd = create_test_window(&title);
        assert!(!hwnd.is_null(), "CreateWindowExW failed");

        assert_eq!(find_own_window(&format!("{title}_missing")), None);
        assert!(!disable_window_transitions(&format!("{title}_missing")));
        assert_eq!(find_own_window(&title), Some(hwnd));

        unsafe {
            ShowWindow(hwnd, SW_SHOW);
            assert_ne!(IsWindowVisible(hwnd), 0);
            assert!(
                disable_window_transitions(&title),
                "disable_window_transitions should find own window and succeed"
            );

            ShowWindow(hwnd, SW_HIDE);
            assert_eq!(IsWindowVisible(hwnd), 0);
            ShowWindow(hwnd, SW_SHOW);
            assert_ne!(IsWindowVisible(hwnd), 0);

            DestroyWindow(hwnd);
        }
    }
}
