//! Win32 acrylic glass composition helper.

///
/// # Safety
/// `hwnd` must be a valid, live window handle for the duration of this call.
pub unsafe fn set_glass(hwnd: windows_sys::Win32::Foundation::HWND, tint: u32, alpha: Option<u8>) {
    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
    #[repr(C)]
    struct Accent { state: u32, flags: u32, color: u32, anim: u32 }
    #[repr(C)]
    struct Data { attr: u32, data: *mut Accent, size: usize }
    type Swca = unsafe extern "system" fn(windows_sys::Win32::Foundation::HWND, *mut Data) -> i32;
    let u: Vec<u16> = "user32.dll\0".encode_utf16().collect();
    let Some(f) = (unsafe { GetProcAddress(GetModuleHandleW(u.as_ptr()), c"SetWindowCompositionAttribute".as_ptr() as *const u8) }) else { return };
    let f: Swca = unsafe { std::mem::transmute(f) };
    // ACCENT_ENABLE_ACRYLICBLURBEHIND (4) takes an ABGR tint; ACCENT_DISABLED (0) takes the glass away
    let (r, g, b) = (tint & 255, (tint >> 8) & 255, (tint >> 16) & 255);
    let mut a = match alpha {
        Some(al) => Accent { state: 4, flags: 2, color: (al as u32) << 24 | b << 16 | g << 8 | r, anim: 0 },
        None => Accent { state: 0, flags: 0, color: 0, anim: 0 },
    };
    let mut d = Data { attr: 19 /* WCA_ACCENT_POLICY */, data: &mut a, size: std::mem::size_of::<Accent>() };
    unsafe { f(hwnd, &mut d) };
}

