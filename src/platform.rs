use raw_window_handle::HasWindowHandle;
#[cfg(windows)]
use raw_window_handle::RawWindowHandle;

/// Returns the logical width (in points) of the primary monitor on Windows, macOS, and Linux.
pub fn primary_monitor_logical_width(pixels_per_point: f32) -> f32 {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN};
        let phys_w = unsafe { GetSystemMetrics(SM_CXSCREEN) };
        if phys_w > 0 {
            let scale = if pixels_per_point > 0.1 {
                pixels_per_point
            } else {
                1.0
            };
            return phys_w as f32 / scale;
        }
    }

    #[cfg(target_os = "macos")]
    {
        #[allow(dead_code)]
        #[repr(C)]
        struct CGPoint {
            x: f64,
            y: f64,
        }
        #[allow(dead_code)]
        #[repr(C)]
        struct CGSize {
            width: f64,
            height: f64,
        }
        #[allow(dead_code)]
        #[repr(C)]
        struct CGRect {
            origin: CGPoint,
            size: CGSize,
        }

        #[link(name = "CoreGraphics", kind = "framework")]
        unsafe extern "C" {
            fn CGMainDisplayID() -> u32;
            fn CGDisplayBounds(display: u32) -> CGRect;
        }

        let bounds = unsafe { CGDisplayBounds(CGMainDisplayID()) };
        if bounds.size.width > 0.0 {
            let _ = pixels_per_point;
            return bounds.size.width as f32;
        }
    }

    let _ = pixels_per_point;
    1920.0
}

/// Top edge is flush with the top bezel (0px) by default on all platforms.
pub fn default_top_margin() -> f32 {
    0.0
}

/// Configures native OS window attributes to remove unwanted Windows 11 DWM border/corner artifacts.
pub fn apply_native_glass_backdrop(handle_source: &impl HasWindowHandle, _is_light: bool) {
    let Ok(wh) = handle_source.window_handle() else {
        return;
    };
    match wh.as_raw() {
        #[cfg(windows)]
        RawWindowHandle::Win32(win32) => {
            let hwnd = win32.hwnd.get() as windows_sys::Win32::Foundation::HWND;
            disable_windows_dwm_border_artifacts(hwnd);
        }
        _ => {}
    }
}

#[cfg(windows)]
fn disable_windows_dwm_border_artifacts(hwnd: windows_sys::Win32::Foundation::HWND) {
    use std::ffi::c_void;
    use windows_sys::Win32::Graphics::Dwm::{
        DWMWA_BORDER_COLOR, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND,
        DwmSetWindowAttribute,
    };

    unsafe {
        // Disable Windows 11 forced window rounding & gray 1px border so our transparent
        // flat-top, bottom-rounded glass notch renders with zero rectangular corner artifacts.
        let corner_pref = DWMWCP_DONOTROUND as u32;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            &corner_pref as *const u32 as *const c_void,
            std::mem::size_of::<u32>() as u32,
        );

        // DWMWA_COLOR_NONE = 0xFFFFFFFE
        let border_none: u32 = 0xFFFF_FFFE;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR as u32,
            &border_none as *const u32 as *const c_void,
            std::mem::size_of::<u32>() as u32,
        );
    }
}
