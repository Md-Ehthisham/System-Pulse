use super::*;
thread_local! {
 static MAIN:Cell<HWND>=const{Cell::new(null_mut())};
 static PANES:Cell<[HWND;4]>=const{Cell::new([null_mut();4])};
 static AUTO:Cell<bool>=const{Cell::new(false)};
 static MOTION:Cell<Option<(std::time::Instant,i32,i32)>>=const{Cell::new(None)};
}
pub fn set_main(h: HWND) {
    MAIN.set(h)
}
pub fn index(h: HWND) -> Option<usize> {
    PANES.get().iter().position(|&p| p == h)
}
pub fn hover() -> bool {
    AUTO.get()
}
pub unsafe fn animate(h: HWND) {
    if TEST.get() {
        place(h);
        return;
    }
    let r = bounds(h);
    MOTION.set(Some((
        std::time::Instant::now(),
        r.right - r.left,
        r.bottom - r.top,
    )));
    SetTimer(h, 2, 16, None);
    place(h);
}
pub unsafe fn tween(h: HWND, w: i32, b: i32) -> (i32, i32) {
    if let Some((start, x, y)) = MOTION.get() {
        let t = (start.elapsed().as_secs_f32() / 0.18).min(1.);
        if t < 1. {
            let p = (1. - t).powi(3);
            return (
                w + ((x - w) as f32 * p) as i32,
                b + ((y - b) as f32 * p) as i32,
            );
        }
        MOTION.set(None);
        KillTimer(h, 2);
    }
    (w, b)
}
pub unsafe fn motion(h: HWND, msg: u32) {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
    let c = CFG.get();
    if msg == WM_MOUSEMOVE {
        if !c.hover || c.expanded || TEST.get() {
            return;
        }
        let mut event = TRACKMOUSEEVENT {
            cbSize: size_of::<TRACKMOUSEEVENT>() as _,
            dwFlags: TME_HOVER | TME_LEAVE,
            hwndTrack: h,
            dwHoverTime: 300,
        };
        TrackMouseEvent(&mut event);
    } else if msg == 0x2a1 && !c.expanded && c.hover {
        AUTO.set(true);
        animate(h);
    } else if msg == 0x2a3 && AUTO.replace(false) {
        animate(h)
    }
}
pub fn clear_hover() {
    AUTO.set(false)
}
pub unsafe fn corners(h: HWND, w: i32, b: i32, d: i32) {
    let region = CreateRoundRectRgn(0, 0, w + 1, b + 1, d, d);
    if SetWindowRgn(h, region, 1) == 0 {
        DeleteObject(region);
    }
}
pub unsafe fn sync(h: HWND) {
    let c = CFG.get();
    let main = bounds(h);
    for i in 0..4 {
        let mut panes = PANES.get();
        let mut p = panes[i];
        let want = if i == 3 { c.editing } else { c.detached[i] };
        if !want {
            if !p.is_null() {
                DestroyWindow(p);
                panes[i] = null_mut();
                PANES.set(panes);
            }
            continue;
        }
        let fresh = p.is_null();
        if fresh {
            let pos = if i == 3 { None } else { c.locations[i] };
            let (x, y) = pos.unwrap_or((main.left, main.top));
            p = CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_LAYERED,
                wide(if TEST.get() {
                    "PulseSmokeWindow"
                } else {
                    "SystemPulseWidget"
                })
                .as_ptr(),
                wide(["CPU", "GPU", "RAM", "Appearance"][i]).as_ptr(),
                WS_POPUP,
                x,
                y,
                10,
                10,
                h,
                null_mut(),
                GetModuleHandleW(null()),
                null(),
            );
            if p.is_null() {
                continue;
            }
            panes[i] = p;
            PANES.set(panes);
        }
        let a = area(p);
        let (width, height) = if i == 3 { (366, 528) } else { (168, 78) };
        let scale = (GetDpiForWindow(p) as f32 / 96. * if i == 3 { 1. } else { zoom(c) })
            .min((a.right - a.left) as f32 / width as f32)
            .min((a.bottom - a.top) as f32 / height as f32);
        let (w, b) = (
            (width as f32 * scale) as i32,
            (height as f32 * scale) as i32,
        );
        let r = bounds(p);
        let (x, y) = if !fresh || (i < 3 && c.locations[i].is_some()) {
            (r.left, r.top)
        } else if i == 3 {
            (
                if main.left - w - 12 >= a.left {
                    main.left - w - 12
                } else {
                    main.right + 12
                },
                main.bottom - b,
            )
        } else {
            (
                main.right - w,
                if main.top - a.top > 3 * (b + 10) {
                    main.top - (i as i32 + 1) * (b + 10)
                } else {
                    main.bottom + 10 + i as i32 * (b + 10)
                },
            )
        };
        SetWindowPos(
            p,
            if c.top { HWND_TOPMOST } else { HWND_NOTOPMOST },
            x.clamp(a.left, a.right - w),
            y.clamp(a.top, a.bottom - b),
            w,
            b,
            SWP_NOACTIVATE,
        );
        corners(p, w, b, (32. * scale) as i32);
        SetLayeredWindowAttributes(p, 0, if i == 3 { 255 } else { c.alpha }, LWA_ALPHA);
        if IsWindowVisible(h) != 0 {
            ShowWindow(p, SW_SHOWNOACTIVATE);
        }
        InvalidateRect(p, null(), 0);
    }
}
pub unsafe fn refresh() {
    for p in PANES.get() {
        if !p.is_null() {
            InvalidateRect(p, null(), 0);
        }
    }
}
pub unsafe fn pane_proc(h: HWND, i: usize, msg: u32, w: usize, l: isize) -> isize {
    let mut c = CFG.get();
    let main = MAIN.get();
    match msg {
        WM_PAINT => draw::paint(h),
        WM_ERASEBKGND => return 1,
        WM_CLOSE => {
            if i == 3 {
                c.editing = false
            } else {
                c.detached[i] = false
            }
            CFG.set(c);
            save();
            sync(main);
        }
        WM_LBUTTONDOWN => {
            let r = bounds(h);
            let s = (r.right - r.left) as f32 / if i == 3 { 366. } else { 168. };
            let (x, y) = (
                ((l & 65535) as f32 / s) as i32,
                ((l >> 16) as f32 / s) as i32,
            );
            if i < 3 || (y < 43 && x < 282 && !(150..268).contains(&x)) {
                SendMessageW(h, WM_NCLBUTTONDOWN, HTCAPTION as usize, l);
            } else {
                draw::select(&mut c, x, y);
                CFG.set(c);
                place(main);
                sync(main);
                save();
            }
        }
        WM_EXITSIZEMOVE => {
            if i < 3 {
                let r = bounds(h);
                c.locations[i] = Some((r.left, r.top));
                CFG.set(c);
                save();
            }
            sync(main);
        }
        WM_RBUTTONUP => {
            if i < 3 {
                SendMessageW(h, WM_CLOSE, 0, 0);
            } else {
                menu(main);
            }
        }
        WM_DPICHANGED => {
            PostMessageW(main, WM_APP + 2, 0, 0);
        }
        _ => return DefWindowProcW(h, msg, w, l),
    }
    0
}
pub unsafe fn glass(h: HWND, c: Config) {
    // Best-effort system accent blur; builds without the compositor entry point use opacity.
    #[repr(C)]
    struct Accent {
        state: u32,
        flags: u32,
        color: u32,
        animation: u32,
    }
    #[repr(C)]
    struct Data {
        attribute: u32,
        value: *mut Accent,
        bytes: usize,
    }
    let enabled = (c.style == draw::GLASS || c.style == draw::LIQUID) && c.blur > 0;
    let key = (enabled, c.blur, c.light);
    thread_local! {static LAST:Cell<Option<(bool, usize, bool)>>=const{Cell::new(None)};}
    if LAST.replace(Some(key)) != Some(key) {
        let dll = GetModuleHandleW(wide("user32.dll").as_ptr());
        if let Some(p) = windows_sys::Win32::System::LibraryLoader::GetProcAddress(
            dll,
            c"SetWindowCompositionAttribute".as_ptr().cast(),
        ) {
            let apply: unsafe extern "system" fn(HWND, *mut Data) -> i32 = std::mem::transmute(p);
            let (state, color) = if !enabled {
                (0, 0)
            } else if c.blur == 2 {
                // ACCENT_ENABLE_ACRYLICBLURBEHIND (AABBGGRR) for true frosted glassmorphism.
                (4, if c.light { 0xB8_FF_F6_F0 } else { 0xAA_22_16_10 })
            } else {
                (3, 0)
            };
            let mut policy = Accent {
                state,
                flags: if state == 4 { 2 } else { 0 },
                color,
                animation: 0,
            };
            apply(
                h,
                &mut Data {
                    attribute: 19,
                    value: &mut policy,
                    bytes: size_of::<Accent>(),
                },
            );
        }
    }
    let opacity = if enabled {
        c.alpha.min(if c.blur == 1 { 218 } else { 196 })
    } else {
        c.alpha
    };
    SetLayeredWindowAttributes(h, 0, opacity, LWA_ALPHA);
}
