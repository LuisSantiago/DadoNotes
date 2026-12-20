//! Region selection on a frozen desktop snapshot; no subprocess or temporary PNG.
use image::RgbaImage;
use std::{
    mem::{size_of, zeroed},
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM},
    Graphics::{Dwm::DwmFlush, Gdi::*},
    System::LibraryLoader::GetModuleHandleW,
    UI::{HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

struct Bitmap {
    dc: HDC,
    bitmap: HBITMAP,
    old: HGDIOBJ,
}
impl Bitmap {
    unsafe fn new(reference: HDC, w: i32, h: i32) -> Result<Self, String> {
        let dc = CreateCompatibleDC(reference);
        if dc.is_null() {
            return Err("Cannot allocate screenshot context".into());
        }
        let bitmap = CreateCompatibleBitmap(reference, w, h);
        if bitmap.is_null() {
            DeleteDC(dc);
            return Err("Cannot allocate screenshot bitmap".into());
        }
        let old = SelectObject(dc, bitmap);
        if old.is_null() || old as isize == -1 {
            DeleteObject(bitmap);
            DeleteDC(dc);
            return Err("Cannot select screenshot bitmap".into());
        }
        Ok(Self { dc, bitmap, old })
    }
}
impl Drop for Bitmap {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}
struct Dpi(DPI_AWARENESS_CONTEXT);
impl Drop for Dpi {
    fn drop(&mut self) {
        unsafe {
            if !self.0.is_null() {
                SetThreadDpiAwarenessContext(self.0);
            }
        }
    }
}
struct Selection {
    snapshot: Bitmap,
    origin: POINT,
    w: i32,
    h: i32,
    start: Option<POINT>,
    end: POINT,
    chosen: Option<RECT>,
}
fn rect(a: POINT, b: POINT) -> RECT {
    RECT {
        left: a.x.min(b.x),
        top: a.y.min(b.y),
        right: a.x.max(b.x),
        bottom: a.y.max(b.y),
    }
}
unsafe fn cursor(s: &Selection) -> POINT {
    let mut p: POINT = zeroed();
    GetCursorPos(&mut p);
    POINT {
        x: (p.x - s.origin.x).clamp(0, s.w),
        y: (p.y - s.origin.y).clamp(0, s.h),
    }
}
unsafe extern "system" fn window_proc(hwnd: HWND, message: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if message == WM_NCCREATE {
        let cs = &*(lp as *const CREATESTRUCTW);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, cs.lpCreateParams as isize);
        return 1;
    }
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Selection;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, message, wp, lp);
    }
    let s = &mut *ptr;
    match message {
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = zeroed();
            let dc = BeginPaint(hwnd, &mut ps);
            let r = ps.rcPaint;
            BitBlt(
                dc,
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                s.snapshot.dc,
                r.left,
                r.top,
                SRCCOPY,
            );
            if let Some(a) = s.start {
                DrawFocusRect(dc, &rect(a, s.end));
            }
            EndPaint(hwnd, &ps);
            0
        }
        WM_LBUTTONDOWN => {
            s.start = Some(cursor(s));
            s.end = s.start.unwrap();
            SetCapture(hwnd);
            0
        }
        WM_MOUSEMOVE => {
            if let Some(a) = s.start {
                let old = rect(a, s.end);
                s.end = cursor(s);
                let new = rect(a, s.end);
                // Only the four old/new outline strips need redrawing.
                for r in [old, new] {
                    for edge in [
                        RECT {
                            left: r.left - 2,
                            top: r.top - 2,
                            right: r.right + 2,
                            bottom: r.top + 2,
                        },
                        RECT {
                            left: r.left - 2,
                            top: r.bottom - 2,
                            right: r.right + 2,
                            bottom: r.bottom + 2,
                        },
                        RECT {
                            left: r.left - 2,
                            top: r.top - 2,
                            right: r.left + 2,
                            bottom: r.bottom + 2,
                        },
                        RECT {
                            left: r.right - 2,
                            top: r.top - 2,
                            right: r.right + 2,
                            bottom: r.bottom + 2,
                        },
                    ] {
                        InvalidateRect(hwnd, &edge, 0);
                    }
                }
            }
            0
        }
        WM_LBUTTONUP => {
            if let Some(a) = s.start.take() {
                let r = rect(a, cursor(s));
                if r.right - r.left >= 2 && r.bottom - r.top >= 2 {
                    s.chosen = Some(r);
                }
                ReleaseCapture();
                DestroyWindow(hwnd);
            }
            0
        }
        WM_KEYDOWN if wp == VK_ESCAPE as usize => {
            DestroyWindow(hwnd);
            0
        }
        WM_RBUTTONDOWN | WM_CLOSE | WM_TIMER => {
            DestroyWindow(hwnd);
            0
        }
        WM_DESTROY => {
            KillTimer(hwnd, 1);
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, message, wp, lp),
    }
}
unsafe fn crop(snapshot: &Bitmap, r: RECT) -> Result<RgbaImage, String> {
    let (w, h) = (r.right - r.left, r.bottom - r.top);
    let b = Bitmap::new(snapshot.dc, w, h)?;
    if BitBlt(b.dc, 0, 0, w, h, snapshot.dc, r.left, r.top, SRCCOPY) == 0 {
        return Err("Cannot crop screenshot".into());
    }
    let mut info: BITMAPINFO = zeroed();
    info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
    info.bmiHeader.biWidth = w;
    info.bmiHeader.biHeight = -h;
    info.bmiHeader.biPlanes = 1;
    info.bmiHeader.biBitCount = 32;
    info.bmiHeader.biCompression = BI_RGB;
    let mut data = vec![0u8; w as usize * h as usize * 4];
    // GetDIBits requires the bitmap not to be selected into a device context.
    SelectObject(b.dc, b.old);
    if GetDIBits(
        snapshot.dc,
        b.bitmap,
        0,
        h as u32,
        data.as_mut_ptr().cast(),
        &mut info,
        DIB_RGB_COLORS,
    ) != h
    {
        return Err("Cannot read screenshot pixels".into());
    }
    for pixel in data.chunks_exact_mut(4) {
        pixel.swap(0, 2);
        pixel[3] = 255;
    }
    RgbaImage::from_raw(w as u32, h as u32, data).ok_or("Invalid screenshot dimensions".into())
}
pub fn capture_region() -> Result<Option<RgbaImage>, String> {
    unsafe {
        let _dpi = Dpi(SetThreadDpiAwarenessContext(
            DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
        ));
        // Wait for the minimized app to leave the composed frame instead of sleeping.
        let _ = DwmFlush();
        let origin = POINT {
            x: GetSystemMetrics(SM_XVIRTUALSCREEN),
            y: GetSystemMetrics(SM_YVIRTUALSCREEN),
        };
        let (w, h) = (
            GetSystemMetrics(SM_CXVIRTUALSCREEN),
            GetSystemMetrics(SM_CYVIRTUALSCREEN),
        );
        if w <= 0 || h <= 0 || w as i64 * h as i64 > 64_000_000 {
            return Err("Desktop dimensions are unsupported".into());
        }
        let screen = GetDC(null_mut());
        if screen.is_null() {
            return Err("Cannot access the Windows desktop".into());
        }
        let snapshot = Bitmap::new(screen, w, h);
        let copied = snapshot.as_ref().is_ok_and(|b| {
            BitBlt(
                b.dc,
                0,
                0,
                w,
                h,
                screen,
                origin.x,
                origin.y,
                SRCCOPY | CAPTUREBLT,
            ) != 0
        });
        ReleaseDC(null_mut(), screen);
        let snapshot = snapshot?;
        if !copied {
            return Err("Cannot capture the Windows desktop".into());
        }
        let mut state = Selection {
            snapshot,
            origin,
            w,
            h,
            start: None,
            end: POINT { x: 0, y: 0 },
            chosen: None,
        };
        let class: Vec<u16> = "DadoNotesCaptureRegion\0".encode_utf16().collect();
        let instance = GetModuleHandleW(null());
        let mut wc: WNDCLASSW = zeroed();
        wc.lpfnWndProc = Some(window_proc);
        wc.hInstance = instance;
        wc.lpszClassName = class.as_ptr();
        wc.hCursor = LoadCursorW(null_mut(), IDC_CROSS);
        if RegisterClassW(&wc) == 0 {
            return Err("Cannot register screenshot selector".into());
        }
        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            class.as_ptr(),
            class.as_ptr(),
            WS_POPUP,
            origin.x,
            origin.y,
            w,
            h,
            null_mut(),
            null_mut(),
            instance,
            (&mut state as *mut Selection).cast(),
        );
        if hwnd.is_null() {
            UnregisterClassW(class.as_ptr(), instance);
            return Err("Cannot open screenshot selector".into());
        }
        ShowWindow(hwnd, SW_SHOW);
        SetForegroundWindow(hwnd);
        SetFocus(hwnd);
        UpdateWindow(hwnd);
        SetTimer(hwnd, 1, 180_000, None);
        let mut msg: MSG = zeroed();
        loop {
            let result = GetMessageW(&mut msg, null_mut(), 0, 0);
            if result <= 0 {
                if result < 0 {
                    DestroyWindow(hwnd);
                }
                break;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        UnregisterClassW(class.as_ptr(), instance);
        state.chosen.map(|r| crop(&state.snapshot, r)).transpose()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reverse_drag_normalizes() {
        let r = rect(POINT { x: 100, y: 80 }, POINT { x: 4, y: 5 });
        assert_eq!((r.left, r.top, r.right, r.bottom), (4, 5, 100, 80));
    }
}
