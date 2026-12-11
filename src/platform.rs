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

/// Configures native OS frosted glass blur and removes unwanted Windows 11 DWM border/corner artifacts.
pub fn apply_native_glass_backdrop(handle_source: &impl HasWindowHandle, is_light: bool) {
    let Ok(wh) = handle_source.window_handle() else {
        return;
    };
    match wh.as_raw() {
        #[cfg(windows)]
        RawWindowHandle::Win32(win32) => {
            let hwnd = win32.hwnd.get() as windows_sys::Win32::Foundation::HWND;
            apply_windows_dwm_and_acrylic(hwnd, is_light);
        }
        _ => {
            let _ = is_light;
        }
    }
}

/// Clips the native window region to an exact flat-top, bottom-rounded notch shape on Windows,
/// ensuring real OS Acrylic blur stays strictly inside the notch with zero corner bleed.
pub fn apply_notch_clip_region(
    handle_source: &impl HasWindowHandle,
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
    bottom_radius: i32,
) {
    let Ok(wh) = handle_source.window_handle() else {
        return;
    };
    match wh.as_raw() {
        #[cfg(windows)]
        RawWindowHandle::Win32(win32) => {
            use windows_sys::Win32::Graphics::Gdi::{
                CombineRgn, CreateRectRgn, CreateRoundRectRgn, DeleteObject, RGN_AND, SetWindowRgn,
            };
            let hwnd = win32.hwnd.get() as windows_sys::Win32::Foundation::HWND;
            let r = bottom_radius.max(1);
            unsafe {
                // Round rect extended upwards by `r` so top corners are outside the final clip -> flat top!
                let round_rgn = CreateRoundRectRgn(left, top - r, right + 1, bottom + 1, r * 2, r * 2);
                let clip_rgn = CreateRectRgn(left, top, right + 1, bottom + 1);
                let final_rgn = CreateRectRgn(0, 0, 1, 1);
                if !round_rgn.is_null() && !clip_rgn.is_null() && !final_rgn.is_null() {
                    CombineRgn(final_rgn, round_rgn, clip_rgn, RGN_AND);
                    // Windows takes ownership of `final_rgn` after SetWindowRgn succeeds.
                    if SetWindowRgn(hwnd, final_rgn, 1) == 0 {
                        DeleteObject(final_rgn as _);
                    }
                }
                if !round_rgn.is_null() {
                    DeleteObject(round_rgn as _);
                }
                if !clip_rgn.is_null() {
                    DeleteObject(clip_rgn as _);
                }
            }
        }
        _ => {
            let _ = (left, top, right, bottom, bottom_radius);
        }
    }
}

#[cfg(windows)]
fn apply_windows_dwm_and_acrylic(hwnd: windows_sys::Win32::Foundation::HWND, is_light: bool) {
    use std::ffi::c_void;
    use windows_sys::Win32::Graphics::Dwm::{
        DWMWA_BORDER_COLOR, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND,
        DwmSetWindowAttribute,
    };

    unsafe {
        // 1. Disable Windows 11 forced window rounding & gray 1px border (fixes corner artifacts)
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

        // 2. Enable genuine Windows Acrylic frosted blur-behind via runtime-loaded SetWindowCompositionAttribute
        //    (loaded dynamically from user32.dll so MSVC release link.exe never fails on missing import lib symbol)
        #[repr(C)]
        struct AccentPolicy {
            accent_state: u32,
            accent_flags: u32,
            gradient_color: u32, // 0xAABBGGRR
            animation_id: u32,
        }

        #[repr(C)]
        struct WindowCompositionAttribData {
            attrib: u32,
            pv_data: *mut c_void,
            cb_data: usize,
        }

        type SetWcaFn = unsafe extern "system" fn(
            windows_sys::Win32::Foundation::HWND,
            *mut WindowCompositionAttribData,
        ) -> i32;

        use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress};

        let user32 = GetModuleHandleA(b"user32.dll\0".as_ptr());
        if !user32.is_null() {
            if let Some(proc) = GetProcAddress(user32, b"SetWindowCompositionAttribute\0".as_ptr())
            {
                let set_wca: SetWcaFn = std::mem::transmute(proc);

                // ACCENT_ENABLE_ACRYLICBLURBEHIND = 4, WCA_ACCENT_POLICY = 19
                let tint_aabbggrr: u32 = if is_light {
                    0x18_FA_F6_F2 // Subtle warm-pearl acrylic base
                } else {
                    0x28_18_12_0D // Subtle deep-obsidian acrylic base
                };

                let mut policy = AccentPolicy {
                    accent_state: 4,
                    accent_flags: 2,
                    gradient_color: tint_aabbggrr,
                    animation_id: 0,
                };

                let mut data = WindowCompositionAttribData {
                    attrib: 19,
                    pv_data: &mut policy as *mut AccentPolicy as *mut c_void,
                    cb_data: std::mem::size_of::<AccentPolicy>(),
                };

                let _ = set_wca(hwnd, &mut data);
            }
        }
    }
}
