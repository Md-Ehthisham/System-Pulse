#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(default)]
struct Config {
    style: usize,
    colors: [usize; 3],
    radius: usize,
    hover: bool,
    detached: [bool; 3],
    locations: [Option<(i32, i32)>; 3],
    blur: usize,

    graph: usize,
    zoom: usize,
    #[serde(skip)]
    editing: bool,
    dock: bool,
    expanded: bool,
    top: bool,
    alpha: u8,
    pos: Option<(i32, i32)>,
    light: bool,
    #[serde(default)]
    version: u8,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            style: 4,
            colors: [0, 1, 2],
            radius: 2,
            hover: true,
            detached: [false; 3],
            locations: [None; 3],
            blur: 1,

            graph: 0,
            zoom: 1,
            editing: false,
            dock: true,
            expanded: false,
            top: true,
            alpha: 255,
            pos: None,
            light: false,
            version: 2,
        }
    }
}
fn file() -> PathBuf {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default())
        .join("System Pulse")
        .join("settings.json")
}
thread_local! {
 static CFG:Cell<Config>=Cell::new(Config::default());
 static HISTORY:RefCell<std::collections::VecDeque<Sample>>=RefCell::default();
 static RX:RefCell<Option<std::sync::mpsc::Receiver<(std::time::Instant,Sample)>>>=const{RefCell::new(None)};
 static TEST:Cell<bool>=const{Cell::new(false)};
 static TRAY:Cell<u32>=const{Cell::new(0)};
 static ICON:Cell<HICON>=const{Cell::new(null_mut())};
}
thread_local! {static LAST_SAMPLE:Cell<Option<std::time::Instant>>=const{Cell::new(None)};}
// Readings older than this are shown as "--" rather than presented as current.
fn sample_fresh() -> bool {
    LAST_SAMPLE
        .get()
        .is_some_and(|t| t.elapsed() < std::time::Duration::from_secs(3))
}
fn save() {
    if !TEST.get() {
        let p = file();
        let _ = fs::create_dir_all(p.parent().unwrap());
        let _ = fs::write(p, serde_json::to_vec(&CFG.get()).unwrap());
    }
}
unsafe fn area(h: HWND) -> RECT {
    let mut m: MONITORINFO = zeroed();
    m.cbSize = size_of::<MONITORINFO>() as _;
    GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut m);
    m.rcWork
}
unsafe fn bounds(h: HWND) -> RECT {
    let mut r = zeroed();
    GetWindowRect(h, &mut r);
    r
}
fn zoom(c: Config) -> f32 {
    [0.9, 1., 1.15, 1.3][c.zoom.min(3)]
}
fn dimensions(c: Config) -> (i32, i32) {
    if c.expanded || panes::hover() {
        (366, 248)
    } else if c.dock {
        (330, 46)
    } else {
        (366, 100)
    }
}
unsafe fn place(h: HWND) {
    let c = CFG.get();
    let a = area(h);
    let (w, b) = dimensions(c);
    let s = (GetDpiForWindow(h) as f32 / 96. * zoom(c))
        .min((a.right - a.left) as f32 / w as f32)
        .min((a.bottom - a.top) as f32 / b as f32);
    let (w, b) = ((w as f32 * s) as i32, (b as f32 * s) as i32);
    let (w, b) = panes::tween(h, w, b);
    let (x, y) = if c.dock {
        (a.right - w - 10, a.bottom - b - 6)
    } else {
        c.pos.unwrap_or((a.right - w - 32, a.top + 46))
    };
    let x = x.clamp(a.left, a.right - w);
    let y = y.clamp(a.top, a.bottom - b);
    let r = bounds(h);
    let top = if c.top { HWND_TOPMOST } else { HWND_NOTOPMOST };
    if (r.left, r.top, r.right, r.bottom) != (x, y, x + w, y + b)
        || ((GetWindowLongW(h, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST != 0) != c.top)
    {
        SetWindowPos(h, top, x, y, w, b, SWP_NOACTIVATE);
    }
    let d = ([2., 22., 46., 68.][c.radius.min(3)] * s) as i32;
    thread_local! {static LAST:Cell<(i32,i32,i32,usize,usize,u8)>=const{Cell::new((0,0,0,0,0,0))};}
    let state = (w, b, d, c.style, c.blur, c.alpha);
    if LAST.replace(state) != state {
        panes::corners(h, w, b, d);
        panes::glass(h, c);
    }
    InvalidateRect(h, null(), 0);
}
unsafe fn startup(change: bool) -> bool {
    let mut k = null_mut();
    if RegOpenKeyExW(
        HKEY_CURRENT_USER,
        wide(r"Software\Microsoft\Windows\CurrentVersion\Run").as_ptr(),
        0,
        KEY_QUERY_VALUE | KEY_SET_VALUE,
        &mut k,
    ) != 0
    {
        return false;
    }
    let name = wide("System Pulse");
    let exists =
        RegQueryValueExW(k, name.as_ptr(), null(), null_mut(), null_mut(), null_mut()) == 0;
    if change {
        let rc = if exists {
            RegDeleteValueW(k, name.as_ptr())
        } else if let Ok(path) = std::env::current_exe() {
            let value = wide(&format!("\"{}\"", path.display()));
            RegSetValueExW(
                k,
                name.as_ptr(),
                0,
                REG_SZ,
                value.as_ptr().cast(),
                (value.len() * 2) as _,
            )
        } else {
            1
        };
        if rc != 0 {
            MessageBoxW(
                null_mut(),
                wide("Could not change Windows startup.").as_ptr(),
                wide("System Pulse").as_ptr(),
                MB_ICONWARNING,
            );
        }
    }
    RegCloseKey(k);
    exists
}
unsafe fn menu(h: HWND) {
    let c = CFG.get();
    let m = CreatePopupMenu();
    let settings = CreatePopupMenu();
    for (id, title, on) in [
        (4, "Taskbar mode", c.dock),
        (5, "Expanded graphs", c.expanded),
        (6, "Always on top", c.top),
        (7, "Start with Windows", startup(false)),
        (8, "Opacity   100%", c.alpha == 255),
        (9, "Opacity   85%", c.alpha == 217),
        (10, "Opacity   70%", c.alpha == 179),
        (11, "Opacity   55%", c.alpha == 140),
    ] {
        AppendMenuW(
            settings,
            if on { MF_CHECKED } else { 0 },
            id,
            wide(title).as_ptr(),
        );
    }
    AppendMenuW(m, 0, 1, wide("Show").as_ptr());
    AppendMenuW(m, 0, 2, wide("Hide").as_ptr());
    AppendMenuW(m, 0, 12, wide("Appearance…").as_ptr());
    AppendMenuW(m, MF_POPUP, settings as usize, wide("Settings").as_ptr());
    AppendMenuW(m, MF_SEPARATOR, 0, null());
    AppendMenuW(m, 0, 3, wide("Exit").as_ptr());
    let mut p = zeroed();
    GetCursorPos(&mut p);
    SetForegroundWindow(h);
    TrackPopupMenu(m, TPM_RIGHTBUTTON, p.x, p.y, 0, h, null());
    DestroyMenu(m);
    PostMessageW(h, WM_NULL, 0, 0);
}
unsafe fn tray(h: HWND, op: u32) {
    let mut n: NOTIFYICONDATAW = zeroed();
    n.cbSize = size_of::<NOTIFYICONDATAW>() as _;
    n.hWnd = h;
    n.uID = 1;
    n.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    n.uCallbackMessage = WM_APP;
    n.hIcon = ICON.get();
    let t = wide("System Pulse");
    n.szTip[..t.len()].copy_from_slice(&t);
    Shell_NotifyIconW(op, &n);
}

unsafe extern "system" fn proc(h: HWND, msg: u32, w: usize, l: isize) -> isize {
    if let Some(i) = panes::index(h) {
        return panes::pane_proc(h, i, msg, w, l);
    }
    let mut c = CFG.get();
    match msg {
        WM_MOUSEMOVE | 0x2a1 | 0x2a3 => panes::motion(h, msg),
        WM_TIMER if w == 2 => place(h),
        n if n == WM_APP + 2 => panes::sync(h),
        WM_TIMER => {
            let mut fresh = false;
            RX.with_borrow(|rx| {
                if let Some(rx) = rx {
                    while let Ok((timestamp, s)) = rx.try_recv() {
                        if timestamp.elapsed() >= std::time::Duration::from_secs(3) {
                            continue;
                        }
                        LAST_SAMPLE.set(Some(timestamp));
                        fresh = true;
                        HISTORY.with_borrow_mut(|v| {
                            if v.len() >= 60 {
                                v.pop_front();
                            }
                            v.push_back(s);
                        });
                    }
                }
            });
            if expire_samples() {
                fresh = true;
            }
            if fresh {
                panes::refresh();
            }
            if c.dock && IsWindowVisible(h) != 0 {
                place(h)
            } else if fresh {
                InvalidateRect(h, null(), 0);
            }
            if TEST.get() {
                check(h);
            }
        }
        WM_PAINT => draw::paint(h),
        WM_ERASEBKGND => return 1,
        WM_APP => match l as u32 {
            WM_RBUTTONUP => menu(h),
            WM_LBUTTONUP => {
                ShowWindow(h, SW_SHOWNOACTIVATE);
            }
            _ => {}
        },
        WM_RBUTTONUP => menu(h),
        WM_LBUTTONDOWN => {
            let x = (l & 65535) as i32;
            let y = (l >> 16) as i32;
            let r = bounds(h);
            let scale = (r.right - r.left) as f32 / dimensions(c).0 as f32;
            let (xx, yy) = ((x as f32 / scale) as i32, (y as f32 / scale) as i32);
            if (!c.dock || c.expanded || panes::hover()) && yy < 42 {
                if xx >= 326 {
                    menu(h)
                } else if xx >= 282 {
                    SendMessageW(h, WM_COMMAND, 12, 0);
                } else if !c.dock {
                    SendMessageW(h, WM_NCLBUTTONDOWN, HTCAPTION as usize, l);
                } else {
                    SendMessageW(h, WM_COMMAND, 5, 0);
                }
            } else {
                SendMessageW(h, WM_COMMAND, 5, 0);
            }
        }
        WM_EXITSIZEMOVE if !c.dock => {
            let r = bounds(h);
            c.pos = Some((r.left, r.top));
            CFG.set(c);
            place(h);
            save();
        }
        WM_DPICHANGED | WM_DISPLAYCHANGE | WM_SETTINGCHANGE => {
            PostMessageW(h, WM_APP + 1, 0, 0);
        }
        n if n == WM_APP + 1 => {
            place(h);
            panes::sync(h);
        }
        WM_COMMAND => {
            match w {
                1 => {
                    ShowWindow(h, SW_SHOW);
                }
                2 => {
                    ShowWindow(h, SW_HIDE);
                    return 0;
                }
                3 => {
                    DestroyWindow(h);
                    return 0;
                }
                4 => {
                    panes::clear_hover();
                    c.editing = false;
                    c.dock = !c.dock;
                    c.expanded = !c.dock;
                    if !c.dock {
                        if let Some((x, y)) = c.pos {
                            SetWindowPos(
                                h,
                                null_mut(),
                                x,
                                y,
                                0,
                                0,
                                SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOSIZE,
                            );
                        }
                    }
                }

                5 => {
                    panes::clear_hover();
                    c.expanded = !c.expanded
                }
                12 => {
                    ShowWindow(h, SW_SHOWNOACTIVATE);
                    c.editing = !c.editing
                }
                6 => c.top = !c.top,
                7 => {
                    startup(true);
                }
                8..=11 => c.alpha = [255, 217, 179, 140][w - 8],
                _ => {}
            }
            CFG.set(c);
            if w == 5 {
                panes::animate(h)
            } else {
                place(h)
            }
            panes::sync(h);
            save();
        }
        WM_CLOSE => {
            ShowWindow(h, SW_HIDE);
        }
        WM_DESTROY => {
            tray(h, NIM_DELETE);
            PostQuitMessage(0);
        }
        n if n == TRAY.get() && n != 0 => tray(h, NIM_ADD),
        _ => return DefWindowProcW(h, msg, w, l),
    }
    0
}
unsafe fn check(h: HWND) {
    use std::io::Write;
    thread_local! {static STEP:Cell<u32>=const{Cell::new(0)};}
    let i = STEP.get();
    STEP.set(i + 1);
    let c = CFG.get();
    let r = bounds(h);
    let a = area(h);
    let sample = HISTORY.with_borrow(|v| v.back().cloned());
    let inside = r.left >= a.left && r.top >= a.top && r.bottom <= a.bottom && r.right <= a.right;
    if let Ok(mut f) = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open("smoke.log")
    {
        let _ = writeln!(
            f,
            "{i} dock={} expanded={} visible={} inside={inside} size={}x{} gap={} {sample:?}",
            c.dock,
            c.expanded,
            IsWindowVisible(h),
            r.right - r.left,
            r.bottom - r.top,
            a.bottom - r.bottom
        );
    }
    match i {
        1 | 4 => {
            SendMessageW(
                h,
                WM_LBUTTONDOWN,
                0,
                ((GetDpiForWindow(h) as isize * 60 / 96) << 16) | 45,
            );
        }
        2 => {
            SendMessageW(h, WM_COMMAND, 4, 0);
        }
        3 => {
            SendMessageW(h, WM_LBUTTONDOWN, 0, (15 << 16) | 45);
        }
        5 => {
            SendMessageW(h, WM_COMMAND, 2, 0);
        }
        6 => {
            SendMessageW(h, WM_COMMAND, 1, 0);
        }
        7 => {
            SendMessageW(h, WM_COMMAND, 12, 0);
        }
        8..=15 => {
            let mut preview = c;
            preview.expanded = true;
            preview.detached = [true; 3];
            let style = (i - 8) as i32;
            draw::select(&mut preview, 110 + style % 4 * 63, 116 + style / 4 * 37);
            CFG.set(preview);
            place(h);
            panes::sync(h);
        }
        _ if i >= 16 => {
            DestroyWindow(h);
        }
        _ => {}
    }
}
pub fn run() {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let test = std::env::args().any(|s| s == "--smoke");
        TEST.set(test);
        let name = wide(if test {
            "PulseSmokeWindow"
        } else {
            "SystemPulseWidget"
        });
        if std::env::args().any(|s| s == "--quit") {
            let other = FindWindowW(name.as_ptr(), null());
            if !other.is_null() {
                SendMessageTimeoutW(other, WM_COMMAND, 3, 0, SMTO_ABORTIFHUNG, 2000, null_mut());
            }
            return;
        }
        let _mutex = CreateMutexW(null(), 0, name.as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let other = FindWindowW(name.as_ptr(), null());
            if !other.is_null() {
                PostMessageW(other, WM_COMMAND, 1, 0);
            }
            return;
        }
        if test {
            CFG.set(Config {
                dock: false,
                expanded: true,
                hover: false,
                ..Default::default()
            });
        } else {
            if let Ok(bytes) = fs::read(file()) {
                let mut cfg: Config = serde_json::from_slice(&bytes).unwrap_or_default();
                if cfg.version < 2 {
                    // Settings from the earlier 6-style build map to the closest new style.
                    cfg.style = [4, 0, 6, 4, 3, 1][cfg.style.min(5)];
                    cfg.version = 2;
                }
                CFG.set(cfg);
            }
        }
        let inst = GetModuleHandleW(null());
        let mut wc: WNDCLASSW = zeroed();
        wc.hInstance = inst;
        wc.lpfnWndProc = Some(proc);
        wc.lpszClassName = name.as_ptr();
        wc.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
        wc.hIcon = LoadIconW(inst, 1 as _);
        if wc.hIcon.is_null() {
            wc.hIcon = LoadIconW(null_mut(), IDI_APPLICATION);
        }
        ICON.set(wc.hIcon);
        RegisterClassW(&wc);
        let (x, y) = CFG.get().pos.unwrap_or((10, 10));
        let h = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_LAYERED,
            name.as_ptr(),
            wide("System Pulse").as_ptr(),
            WS_POPUP,
            x,
            y,
            100,
            50,
            null_mut(),
            null_mut(),
            inst,
            null(),
        );
        if h.is_null() {
            MessageBoxW(
                null_mut(),
                wide("Window creation failed").as_ptr(),
                name.as_ptr(),
                MB_ICONERROR,
            );
            return;
        }
        panes::set_main(h);
        TRAY.set(RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()));
        tray(h, NIM_ADD);
        RX.set(Some(sensors::start()));
        if std::env::args().any(|s| s == "--appearance") {
            let mut c = CFG.get();
            c.editing = true;
            CFG.set(c);
        }
        place(h);
        ShowWindow(h, SW_SHOWNOACTIVATE);
        panes::sync(h);
        SetTimer(h, 1, 1000, None);
        let mut msg = zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
fn expire_samples() -> bool {
    if LAST_SAMPLE.get().is_some() && !sample_fresh() {
        LAST_SAMPLE.set(None);
        HISTORY.with_borrow_mut(|v| v.clear());
        return true;
    }
    false
}
#[test]
fn stale_transition() {
    LAST_SAMPLE.set(Some(std::time::Instant::now()));
    assert!(!expire_samples());
    HISTORY.with_borrow_mut(|v| v.push_back(Sample::default()));
    LAST_SAMPLE.set(Some(
        std::time::Instant::now() - std::time::Duration::from_secs(4),
    ));
    assert!(expire_samples());
    assert!(HISTORY.with_borrow(|v| v.is_empty()));
    assert!(!expire_samples());
}
