#[cfg(windows)]
pub fn copy_svg_to_clipboard(svg: &str) -> Result<(), String> {
    use std::ffi::c_void;
    use std::fs;
    use std::ptr::copy_nonoverlapping;
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{BOOL, HANDLE, HWND, POINT};
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, OpenClipboard, RegisterClipboardFormatW, SetClipboardData,
    };
    use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
    use windows::Win32::System::Ole::{CF_HDROP, CF_UNICODETEXT};
    use windows::Win32::UI::Shell::DROPFILES;

    // Write temporary .svg file for apps like CorelDRAW that prefer CF_HDROP
    let temp_dir = std::env::temp_dir().join("Vect");
    let _ = fs::create_dir_all(&temp_dir);
    let temp_svg = temp_dir.join("vect_clipboard.svg");
    fs::write(&temp_svg, svg).map_err(|e| format!("Failed to write temp SVG: {e}"))?;
    let temp_path_str = temp_svg.to_string_lossy().to_string();

    unsafe fn alloc_and_copy(bytes: &[u8]) -> Result<HANDLE, String> {
        let hmem = GlobalAlloc(GMEM_MOVEABLE, bytes.len())
            .map_err(|e| format!("GlobalAlloc failed: {e}"))?;
        let ptr = GlobalLock(hmem);
        if ptr.is_null() {
            return Err("GlobalLock returned null".to_string());
        }
        copy_nonoverlapping(bytes.as_ptr(), ptr as *mut u8, bytes.len());
        let _ = GlobalUnlock(hmem);
        Ok(HANDLE(hmem.0))
    }

    unsafe {
        OpenClipboard(HWND::default()).map_err(|e| format!("OpenClipboard failed: {e}"))?;
        let _ = EmptyClipboard();

        // 1. Register and write `image/svg+xml` (Illustrator, Inkscape, Figma)
        let fmt_name: Vec<u16> = "image/svg+xml\0".encode_utf16().collect();
        let svg_fmt = RegisterClipboardFormatW(PCWSTR(fmt_name.as_ptr()));
        if svg_fmt != 0 {
            if let Ok(handle) = alloc_and_copy(svg.as_bytes()) {
                let _ = SetClipboardData(svg_fmt, handle);
            }
        }

        // 2. Write CF_UNICODETEXT (raw SVG XML text)
        let mut utf16_svg: Vec<u16> = svg.encode_utf16().collect();
        utf16_svg.push(0);
        let text_bytes = std::slice::from_raw_parts(
            utf16_svg.as_ptr() as *const u8,
            utf16_svg.len() * std::mem::size_of::<u16>(),
        );
        if let Ok(handle) = alloc_and_copy(text_bytes) {
            let _ = SetClipboardData(CF_UNICODETEXT.0 as u32, handle);
        }

        // 3. Write CF_HDROP pointing to temp .svg file (CorelDRAW & Explorer paste)
        let mut drop_path: Vec<u16> = temp_path_str.encode_utf16().collect();
        drop_path.push(0);
        drop_path.push(0); // double null-terminated

        let header_size = std::mem::size_of::<DROPFILES>();
        let path_byte_len = drop_path.len() * std::mem::size_of::<u16>();
        let mut drop_buf = vec![0u8; header_size + path_byte_len];

        let dropfiles = DROPFILES {
            pFiles: header_size as u32,
            pt: POINT { x: 0, y: 0 },
            fNC: BOOL(0),
            fWide: BOOL(1),
        };
        copy_nonoverlapping(
            (&dropfiles as *const DROPFILES) as *const u8,
            drop_buf.as_mut_ptr(),
            header_size,
        );
        copy_nonoverlapping(
            drop_path.as_ptr() as *const u8,
            drop_buf.as_mut_ptr().add(header_size) as *mut c_void as *mut u8,
            path_byte_len,
        );
        if let Ok(handle) = alloc_and_copy(&drop_buf) {
            let _ = SetClipboardData(CF_HDROP.0 as u32, handle);
        }

        let _ = CloseClipboard();
    }

    Ok(())
}

#[cfg(target_os = "linux")]
pub fn copy_svg_to_clipboard(svg: &str) -> Result<(), String> {
    use std::io::Write;
    use std::process::{Command, Stdio};

    let try_cmd = |bin: &str, args: &[&str]| -> bool {
        if let Ok(mut child) = Command::new(bin)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(svg.as_bytes());
            }
            return true;
        }
        false
    };

    if std::env::var_os("WAYLAND_DISPLAY").is_some()
        && try_cmd("wl-copy", &["--type", "image/svg+xml"])
    {
        return Ok(());
    }

    if try_cmd("xclip", &["-selection", "clipboard", "-t", "image/svg+xml", "-i"]) {
        return Ok(());
    }

    Err("Neither wl-copy nor xclip found; falling back to WebView clipboard.".to_string())
}

#[cfg(all(not(windows), not(target_os = "linux")))]
pub fn copy_svg_to_clipboard(_svg: &str) -> Result<(), String> {
    Err("Native multi-format clipboard uses WebView fallback on this OS.".to_string())
}
