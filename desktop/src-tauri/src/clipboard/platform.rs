//! Operating-system specific clipboard details.

#[cfg(windows)]
mod imp {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::DataExchange::GetClipboardOwner;
    use windows_sys::Win32::System::Threading::{
        GetCurrentProcessId, OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

    fn format_present(name: &str) -> Option<u32> {
        let id = clipboard_win::register_format(name)?.get();
        clipboard_win::is_format_avail(id).then_some(id)
    }

    /// True when the copying application asked clipboard history tools to
    /// ignore this content (password managers do this).
    pub fn is_excluded() -> bool {
        if format_present("ExcludeClipboardContentFromMonitorProcessing").is_some()
            || format_present("Clipboard Viewer Ignore").is_some()
        {
            return true;
        }
        let Some(id) = format_present("CanIncludeInClipboardHistory") else {
            return false;
        };
        let Ok(_open) = clipboard_win::Clipboard::new_attempts(5) else {
            return true; // cannot verify, so do not store
        };
        let mut value = [0u8; 4];
        match clipboard_win::raw::get(id, &mut value) {
            Ok(_) => u32::from_le_bytes(value) == 0,
            Err(_) => true,
        }
    }

    pub fn sequence_number() -> Option<u32> {
        clipboard_win::raw::seq_num().map(|n| n.get())
    }

    /// Executable name of the clipboard owner, falling back to the foreground app.
    pub fn source_app() -> Option<String> {
        // SAFETY: plain Win32 calls with locally owned buffers; the process
        // handle is closed on every path.
        unsafe {
            let mut window = GetClipboardOwner();
            if window.is_null() {
                window = GetForegroundWindow();
            }
            let mut pid = 0u32;
            GetWindowThreadProcessId(window, &mut pid);
            if pid == 0 || pid == GetCurrentProcessId() {
                return None;
            }
            let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if process.is_null() {
                return None;
            }
            let mut buf = [0u16; 520];
            let mut len = buf.len() as u32;
            let ok = QueryFullProcessImageNameW(process, 0, buf.as_mut_ptr(), &mut len);
            CloseHandle(process);
            if ok == 0 {
                return None;
            }
            let path = String::from_utf16_lossy(&buf[..len as usize]);
            std::path::Path::new(&path).file_stem().map(|s| s.to_string_lossy().into_owned())
        }
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn is_excluded() -> bool {
        false
    }
    pub fn sequence_number() -> Option<u32> {
        None
    }
    pub fn source_app() -> Option<String> {
        None
    }
}

pub use imp::*;
