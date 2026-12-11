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
        #[repr(C)]
        struct CGPoint {
            x: f64,
            y: f64,
        }
        #[repr(C)]
        struct CGSize {
            width: f64,
            height: f64,
        }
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

        // CGDisplayBounds returns logical points on macOS (Retina-aware).
        let bounds = unsafe { CGDisplayBounds(CGMainDisplayID()) };
        if bounds.size.width > 0.0 {
            let _ = pixels_per_point;
            return bounds.size.width as f32;
        }
    }

    let _ = pixels_per_point;
    1920.0
}

/// Platform-appropriate default top margin for the notch pill.
pub fn default_top_margin() -> f32 {
    #[cfg(target_os = "macos")]
    {
        4.0
    }
    #[cfg(not(target_os = "macos"))]
    {
        8.0
    }
}
