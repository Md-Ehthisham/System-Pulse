use super::*;
use tiny_skia::{
    Color, FillRule, GradientStop, LineCap, LineJoin, LinearGradient, Paint, Path, PathBuilder,
    Pixmap, Point, Rect, SpreadMode, Stroke, Transform,
};
pub const SOFT: usize = 0;
pub const ORBIT: usize = 1;
pub const BRUTAL: usize = 2;
pub const SWISS: usize = 3;
pub const BENTO: usize = 4;
pub const CLAY: usize = 5;
pub const GLASS: usize = 6;
pub const LIQUID: usize = 7;
const STYLES: usize = 8;
const RADIUS: [usize; STYLES] = [2, 2, 0, 0, 2, 3, 2, 3];
const fn rgb(r: u32, g: u32, b: u32) -> u32 {
    r | (g << 8) | (b << 16)
}
// Soft UI accents, from reference-1.
const INK: [u32; 6] = [
    rgb(0x34, 0xc7, 0x59),
    rgb(0xf0, 0x55, 0x3a),
    rgb(0x7b, 0x61, 0xff),
    rgb(0x3d, 0x6b, 0xf0),
    rgb(0x54, 0xc8, 0xff),
    rgb(0x2b, 0x3a, 0x67),
];
fn hues(style: usize) -> [u32; 6] {
    match style {
        SOFT => INK,
        ORBIT => [0x80ee49, 0xffb05a, 0xff90c4, 0x7183ff, 0x54c8ff, 0xffffff],
        BRUTAL => [
            rgb(0xff, 0xd6, 0x00),
            rgb(0xff, 0x5c, 0x8a),
            rgb(0x33, 0xd1, 0xff),
            rgb(0x9a, 0xff, 0x3d),
            rgb(0xff, 0x8a, 0x00),
            rgb(0xff, 0xff, 0xff),
        ],
        SWISS => [
            rgb(0xe3, 0x1b, 0x23),
            rgb(0x1f, 0x4e, 0xd8),
            rgb(0x6b, 0x6b, 0x6b),
            rgb(0x88, 0x88, 0x88),
            rgb(0x00, 0x9a, 0x4e),
            rgb(0xf5, 0xa6, 0x23),
        ],
        BENTO => [
            rgb(0x30, 0xd1, 0x58),
            rgb(0xff, 0x9f, 0x0a),
            rgb(0xff, 0x37, 0x5f),
            rgb(0x0a, 0x84, 0xff),
            rgb(0x64, 0xd2, 0xff),
            rgb(0xff, 0xff, 0xff),
        ],
        CLAY => [
            rgb(0x8f, 0xe3, 0xc4),
            rgb(0xff, 0xb8, 0x9a),
            rgb(0xc3, 0xb1, 0xff),
            rgb(0x9c, 0xd8, 0xff),
            rgb(0xff, 0xe6, 0x8a),
            rgb(0xff, 0xa8, 0xc6),
        ],
        GLASS => [
            rgb(0x7f, 0xd8, 0xff),
            rgb(0xff, 0xc2, 0x7a),
            rgb(0xff, 0x9e, 0xd0),
            rgb(0xa9, 0x9b, 0xff),
            rgb(0x8f, 0xf5, 0xc4),
            rgb(0xff, 0xff, 0xff),
        ],
        _ => [
            rgb(0x4d, 0xf0, 0xff),
            rgb(0xff, 0x8f, 0x6b),
            rgb(0xc8, 0x8a, 0xff),
            rgb(0x6c, 0xff, 0x9e),
            rgb(0xff, 0xe0, 0x5c),
            rgb(0xff, 0xff, 0xff),
        ],
    }
}
fn color(c: Config, i: usize) -> u32 {
    hues(c.style.min(STYLES - 1))[c.colors[i].min(5)]
}
fn metric_color(c: Config, i: usize, s: &Sample) -> u32 {
    let load = s.load[i];
    let temp = if i < 2 { s.temp[i] } else { None };
    if load.is_some_and(|v| v >= 90.0)
        || temp.is_some_and(|v| v >= if i == 0 { 90.0 } else { 85.0 })
    {
        rgb(0xef, 0x45, 0x4a)
    } else if load.is_some_and(|v| v >= 75.0)
        || temp.is_some_and(|v| v >= if i == 0 { 80.0 } else { 75.0 })
    {
        rgb(0xf2, 0xa9, 0x36)
    } else {
        color(c, i)
    }
}
#[test]
fn warning_colors() {
    let c = Config::default();
    let mut s = Sample::default();
    s.load[0] = Some(75.0);
    assert_eq!(metric_color(c, 0, &s), rgb(0xf2, 0xa9, 0x36));
    s.load[0] = Some(90.0);
    assert_eq!(metric_color(c, 0, &s), rgb(0xef, 0x45, 0x4a));
    s.load[0] = None;
    s.temp[0] = Some(90.0);
    assert_eq!(metric_color(c, 0, &s), rgb(0xef, 0x45, 0x4a));
}
// Per style: [bg, fg, sub, rule, face], in style index order.
const DARK: [[u32; 5]; STYLES] = [
    [
        rgb(0x1b, 0x1f, 0x2e),
        rgb(0xe8, 0xec, 0xf7),
        rgb(0x7d, 0x86, 0xa6),
        rgb(0x2d, 0x33, 0x4a),
        rgb(0x25, 0x2b, 0x3e),
    ],
    [0x201715, 0xfffaf9, 0xc6b8b6, 0x423431, 0x2e221f],
    [
        rgb(0x12, 0x12, 0x12),
        rgb(0xff, 0xff, 0xff),
        rgb(0xb8, 0xb8, 0xb8),
        rgb(0x3a, 0x3a, 0x3a),
        rgb(0x1f, 0x1f, 0x1f),
    ],
    [
        rgb(0x0f, 0x0f, 0x0f),
        rgb(0xf2, 0xf2, 0xf2),
        rgb(0x8a, 0x8a, 0x8a),
        rgb(0x33, 0x33, 0x33),
        rgb(0x0f, 0x0f, 0x0f),
    ],
    [
        rgb(0x0e, 0x0f, 0x12),
        rgb(0xf5, 0xf6, 0xf8),
        rgb(0x9a, 0x9e, 0xa8),
        rgb(0x25, 0x27, 0x2e),
        rgb(0x1a, 0x1c, 0x22),
    ],
    [
        rgb(0x2a, 0x26, 0x33),
        rgb(0xf4, 0xef, 0xfb),
        rgb(0xb3, 0xab, 0xc4),
        rgb(0x3d, 0x37, 0x4a),
        rgb(0x3a, 0x34, 0x46),
    ],
    [
        rgb(0x12, 0x1e, 0x3a),
        rgb(0xff, 0xff, 0xff),
        rgb(0xa9, 0xb8, 0xd6),
        rgb(0x2b, 0x3b, 0x5e),
        rgb(0x1e, 0x2c, 0x4c),
    ],
    [
        rgb(0x0b, 0x0f, 0x1f),
        rgb(0xff, 0xff, 0xff),
        rgb(0x9c, 0xaa, 0xc8),
        rgb(0x1f, 0x2a, 0x44),
        rgb(0x16, 0x1f, 0x36),
    ],
];
const LIGHT: [[u32; 5]; STYLES] = [
    [
        rgb(0xe9, 0xec, 0xf7),
        rgb(0x2b, 0x3a, 0x67),
        rgb(0x8a, 0x93, 0xb2),
        rgb(0xd5, 0xdb, 0xea),
        0xffffff,
    ],
    [
        rgb(0xf7, 0xf1, 0xea),
        rgb(0x3a, 0x26, 0x1e),
        rgb(0x8a, 0x72, 0x62),
        rgb(0xe6, 0xd9, 0xcc),
        0xffffff,
    ],
    [
        rgb(0xff, 0xf6, 0xd8),
        rgb(0x0a, 0x0a, 0x0a),
        rgb(0x4a, 0x4a, 0x4a),
        rgb(0x0a, 0x0a, 0x0a),
        rgb(0xff, 0xff, 0xff),
    ],
    [
        rgb(0xf7, 0xf6, 0xf2),
        rgb(0x11, 0x11, 0x11),
        rgb(0x77, 0x77, 0x77),
        rgb(0x11, 0x11, 0x11),
        rgb(0xf7, 0xf6, 0xf2),
    ],
    [
        rgb(0xf2, 0xf3, 0xf6),
        rgb(0x12, 0x14, 0x1a),
        rgb(0x6b, 0x70, 0x7d),
        rgb(0xdc, 0xdf, 0xe6),
        rgb(0xff, 0xff, 0xff),
    ],
    [
        rgb(0xf5, 0xef, 0xfa),
        rgb(0x3b, 0x33, 0x4f),
        rgb(0x8a, 0x80, 0x9c),
        rgb(0xe4, 0xdc, 0xef),
        rgb(0xff, 0xff, 0xff),
    ],
    [
        rgb(0xd9, 0xe6, 0xf7),
        rgb(0x12, 0x1c, 0x30),
        rgb(0x4f, 0x5f, 0x7a),
        rgb(0xbf, 0xd0, 0xe8),
        rgb(0xf4, 0xf8, 0xfd),
    ],
    [
        rgb(0xe8, 0xe0, 0xf8),
        rgb(0x18, 0x14, 0x2c),
        rgb(0x6a, 0x60, 0x80),
        rgb(0xd2, 0xc8, 0xe8),
        rgb(0xf6, 0xf2, 0xfc),
    ],
];
struct Palette {
    bg: u32,
    fg: u32,
    sub: u32,
    rule: u32,
    face: u32,
    accent: u32,
}
fn palette(c: Config) -> Palette {
    let table = if c.light { &LIGHT } else { &DARK };
    let [bg, fg, sub, rule, face] = table[c.style.min(STYLES - 1)];
    Palette {
        bg,
        fg,
        sub,
        rule,
        face,
        accent: color(c, 0),
    }
}
// Appearance panel colors: [bg, fg, sub, rule, on].
fn panel_ink(c: Config) -> [u32; 5] {
    if c.light {
        [
            rgb(0xf4, 0xf5, 0xf8),
            rgb(0x1d, 0x1d, 0x1f),
            rgb(0x6b, 0x6e, 0x78),
            rgb(0xd9, 0xdb, 0xe2),
            rgb(0x2f, 0x6b, 0xf0),
        ]
    } else {
        [0x201b18, 0xffffff, 0xcac2bc, 0x39332e, 0xffdcac]
    }
}
// How a tile is drawn for the current style.
#[derive(Clone, Copy)]
struct Look {
    e: i32,
    face: u32,
    border: u32,
    bw: i32,
    shadow: u32,
    sd: i32,
    hi: u32,
    flat: bool,
}
fn look(c: Config) -> Look {
    let p = palette(c);
    let light = c.light;
    match c.style.min(STYLES - 1) {
        BRUTAL => Look {
            e: 0,
            face: p.face,
            border: p.fg,
            bw: 3,
            shadow: p.fg,
            sd: 3,
            hi: 0,
            flat: false,
        },
        SWISS => Look {
            e: 0,
            face: p.bg,
            border: p.bg,
            bw: 0,
            shadow: p.bg,
            sd: 0,
            hi: 0,
            flat: true,
        },
        BENTO => Look {
            e: 20,
            face: p.face,
            border: p.face,
            bw: 0,
            shadow: 0,
            sd: 0,
            hi: 0,
            flat: false,
        },
        CLAY => Look {
            e: 34,
            face: p.face,
            border: p.face,
            bw: 0,
            shadow: blend(p.bg, 0, 0.28),
            sd: 4,
            hi: blend(p.face, 0xffffff, 0.85),
            flat: false,
        },
        GLASS => Look {
            e: 24,
            face: blend(p.bg, 0xffffff, if light { 0.68 } else { 0.14 }),
            border: blend(p.bg, 0xffffff, if light { 0.94 } else { 0.36 }),
            bw: 1,
            shadow: blend(p.bg, 0, 0.32),
            sd: 2,
            hi: blend(p.bg, 0xffffff, if light { 0.98 } else { 0.55 }),
            flat: false,
        },
        LIQUID => Look {
            e: 30,
            face: blend(p.bg, 0xffffff, if light { 0.62 } else { 0.12 }),
            border: blend(p.bg, 0xffffff, if light { 0.96 } else { 0.48 }),
            bw: 1,
            shadow: blend(p.bg, 0, 0.35),
            sd: 3,
            hi: 0xffffff,
            flat: false,
        },
        _ => Look {
            e: 12,
            face: p.face,
            border: p.face,
            bw: 0,
            shadow: 0,
            sd: 0,
            hi: 0,
            flat: true,
        },
    }
}
// Linear blend of two COLORREF values; t = 0 gives a, t = 1 gives b.
fn blend(a: u32, b: u32, t: f32) -> u32 {
    let mut out = 0u32;
    for bit in [0, 8, 16] {
        let l = ((a >> bit) & 255) as f32;
        let u = ((b >> bit) & 255) as f32;
        out |= ((l + (u - l) * t).round() as u32) << bit;
    }
    out
}
const ROWS: [(&str, &[&str]); 11] = [
    ("Style", &["Soft UI", "Orbit", "Brutal", "Swiss"]),
    ("", &["Bento", "Clay", "Glass", "Liquid"]),
    ("CPU", &[""; 6]),
    ("GPU", &[""; 6]),
    ("RAM", &[""; 6]),
    ("Graph", &["Trace", "Bars", "Meter"]),
    ("Size", &["90%", "100%", "115%", "130%"]),
    ("Corners", &["Flat", "Soft", "Round", "Pill"]),
    ("Glass blur", &["Off", "Tint", "Frost"]),
    ("On hover", &["Stay", "Expand"]),
    ("Detach", &["CPU", "GPU", "RAM"]),
];
fn buttons(mut f: impl FnMut(usize, usize, i32, i32, i32, &str)) {
    for (i, (_, list)) in ROWS.iter().enumerate() {
        let w = 252 / list.len() as i32;
        for (j, t) in list.iter().enumerate() {
            f(i, j, 98 + j as i32 * w, 103 + i as i32 * 37, w - 5, t);
        }
    }
}
pub fn select(c: &mut Config, x: i32, y: i32) {
    if y < 43 && x >= 282 {
        c.editing = false;
        return;
    }
    if y < 43 && (150..268).contains(&x) {
        c.light = x >= 209;
        return;
    }
    if y >= 43 && y < 99 {
        if x > 286 {
            let d = Config::default();
            *c = Config {
                editing: true,
                dock: c.dock,
                expanded: c.expanded,
                top: c.top,
                pos: c.pos,
                alpha: c.alpha,
                locations: c.locations,
                detached: c.detached,
                light: c.light,
                ..d
            }
        }
        return;
    }
    buttons(|i, j, left, top, w, _| {
        if (left..left + w).contains(&x) && (top..top + 31).contains(&y) {
            match i {
                0 | 1 => {
                    c.style = i * 4 + j;
                    c.radius = RADIUS[c.style];
                    c.graph = if matches!(c.style, BRUTAL | SWISS | BENTO) {
                        1
                    } else {
                        0
                    };
                }
                2..=4 => c.colors[i - 2] = j,
                5 => c.graph = j,
                6 => c.zoom = j,
                7 => c.radius = j,
                8 => c.blur = j,
                9 => {
                    c.hover = j == 1;
                    panes::clear_hover()
                }
                _ => c.detached[j] = !c.detached[j],
            }
        }
    });
}
fn selected(c: Config, i: usize, j: usize) -> bool {
    match i {
        0 | 1 => c.style == i * 4 + j,
        2..=4 => c.colors[i - 2] == j,
        5 => c.graph == j,
        6 => c.zoom == j,
        7 => c.radius == j,
        8 => c.blur == j,
        9 => c.hover == (j == 1),
        _ => c.detached[j],
    }
}
fn pct(n: Option<f32>) -> String {
    n.map(|v| format!("{v:.0}%")).unwrap_or("--".into())
}
struct TextCmd {
    x: i32,
    y: i32,
    size: i32,
    weight: i32,
    color: u32,
    align: u32,
    text: String,
}

fn sk_color(bgr: u32, alpha: u8) -> Color {
    Color::from_rgba8(
        (bgr & 0xff) as u8,
        ((bgr >> 8) & 0xff) as u8,
        ((bgr >> 16) & 0xff) as u8,
        alpha,
    )
}

fn solid_paint(bgr: u32, alpha: u8) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color(sk_color(bgr, alpha));
    p.anti_alias = true;
    p
}

fn rounded_rect(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<Path> {
    if w <= 0. || h <= 0. {
        return None;
    }
    let r = r.clamp(0., w.min(h) * 0.5);
    if r <= 0.4 {
        return Some(PathBuilder::from_rect(Rect::from_xywh(x, y, w, h)?));
    }
    let k = r * 0.55228475;
    let mut pb = PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.cubic_to(x + w - r + k, y, x + w, y + r - k, x + w, y + r);
    pb.line_to(x + w, y + h - r);
    pb.cubic_to(x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.cubic_to(x + r - k, y + h, x, y + h - r + k, x, y + h - r);
    pb.line_to(x, y + r);
    pb.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    pb.close();
    pb.finish()
}

struct Canvas {
    dc: HDC,
    scale: f32,
    pix: std::cell::RefCell<Pixmap>,
    texts: std::cell::RefCell<Vec<TextCmd>>,
    align: std::cell::Cell<u32>,
}

impl Canvas {
    fn new(dc: HDC, scale: f32, w: u32, h: u32, bg: u32) -> Self {
        let mut pix = Pixmap::new(w.max(1), h.max(1)).expect("pixmap");
        let top = blend(bg, rgb(0xff, 0xff, 0xff), 0.03);
        let bot = blend(bg, rgb(0x00, 0x00, 0x00), 0.14);
        if let Some(shader) = LinearGradient::new(
            Point::from_xy(0., 0.),
            Point::from_xy(0., h as f32),
            vec![
                GradientStop::new(0.0, sk_color(top, 255)),
                GradientStop::new(1.0, sk_color(bot, 255)),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        ) {
            let mut p = Paint::default();
            p.shader = shader;
            if let Some(rect) = Rect::from_xywh(0., 0., w as f32, h as f32) {
                pix.fill_rect(rect, &p, Transform::identity(), None);
            }
        } else {
            pix.fill(sk_color(bg, 255));
        }
        Self {
            dc,
            scale,
            pix: std::cell::RefCell::new(pix),
            texts: std::cell::RefCell::new(Vec::new()),
            align: std::cell::Cell::new(TA_LEFT),
        }
    }
    fn p(&self, x: i32) -> i32 {
        (x as f32 * self.scale).round() as i32
    }
    fn f(&self, x: i32) -> f32 {
        x as f32 * self.scale
    }
    fn set_align(&self, align: u32) {
        self.align.set(align);
    }
    // Queue text to be drawn with ClearType GDI on top of the anti-aliased Pixmap.
    unsafe fn text(&self, x: i32, y: i32, size: i32, weight: i32, color: u32, str: &str) {
        self.texts.borrow_mut().push(TextCmd {
            x,
            y,
            size,
            weight,
            color,
            align: self.align.get(),
            text: str.to_string(),
        });
    }
    unsafe fn flush_to_dc(&self) {
        let mut pix = self.pix.borrow_mut();
        let (w, h) = (pix.width() as i32, pix.height() as i32);
        let data = pix.data_mut();
        for px in data.chunks_exact_mut(4) {
            px.swap(0, 2);
            px[3] = 255;
        }
        let mut info: BITMAPINFO = zeroed();
        info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as _;
        info.bmiHeader.biWidth = w;
        info.bmiHeader.biHeight = -h;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        SetDIBitsToDevice(
            self.dc,
            0,
            0,
            w as _,
            h as _,
            0,
            0,
            0,
            h as _,
            data.as_ptr().cast(),
            &info,
            DIB_RGB_COLORS,
        );
        for cmd in self.texts.borrow().iter() {
            SetTextAlign(self.dc, cmd.align);
            let f = CreateFontW(
                -self.p(cmd.size),
                0,
                0,
                0,
                cmd.weight,
                0,
                0,
                0,
                1,
                0,
                0,
                5,
                0,
                wide("Segoe UI").as_ptr(),
            );
            let old = SelectObject(self.dc, f);
            SetTextColor(self.dc, cmd.color);
            let t = wide(&cmd.text);
            TextOutW(
                self.dc,
                self.p(cmd.x),
                self.p(cmd.y),
                t.as_ptr(),
                (t.len() - 1) as _,
            );
            SelectObject(self.dc, old);
            DeleteObject(f);
        }
        SetTextAlign(self.dc, TA_LEFT);
    }
    unsafe fn label(&self, x: i32, y: i32, size: i32, color: u32, str: &str) {
        self.text(x, y, size, 600, color, str)
    }
    unsafe fn caption(&self, x: i32, y: i32, size: i32, color: u32, str: &str) {
        self.text(x, y, size, 400, color, str)
    }
    unsafe fn value(&self, x: i32, y: i32, size: i32, color: u32, str: &str) {
        self.text(x, y, size, 700, color, str)
    }
    fn fill_rr(&self, x: f32, y: f32, w: f32, h: f32, r: f32, color: u32, alpha: u8) {
        if let Some(path) = rounded_rect(x, y, w, h, r) {
            self.pix.borrow_mut().fill_path(
                &path,
                &solid_paint(color, alpha),
                FillRule::Winding,
                Transform::identity(),
                None,
            );
        }
    }
    // Rounded rectangle with corner ellipse size e, no outline.
    unsafe fn card_r(&self, x: i32, y: i32, w: i32, h: i32, e: i32, color: u32) {
        if w <= 7 && h <= 7 && (w - h).abs() <= 1 && e >= 6 {
            let cx = self.f(x) + self.f(w) * 0.5;
            let cy = self.f(y) + self.f(h) * 0.5;
            let r = self.f(w.min(h)) * 0.5;
            if let Some(path) = PathBuilder::from_circle(cx, cy, r) {
                self.pix.borrow_mut().fill_path(
                    &path,
                    &solid_paint(color, 255),
                    FillRule::Winding,
                    Transform::identity(),
                    None,
                );
                return;
            }
        }
        self.fill_rr(
            self.f(x),
            self.f(y),
            self.f(w),
            self.f(h),
            self.f(e) * 0.5,
            color,
            255,
        );
    }
    unsafe fn card(&self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        self.card_r(x, y, w, h, 12, color)
    }
    // Rounded rectangle with a solid anti-aliased outline of width bw.
    unsafe fn round(
        &self,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        e: i32,
        face: u32,
        border: u32,
        bw: i32,
    ) {
        let (fx, fy, fw, fh, fr) = (self.f(x), self.f(y), self.f(w), self.f(h), self.f(e) * 0.5);
        if let Some(path) = rounded_rect(fx, fy, fw, fh, fr) {
            let mut pix = self.pix.borrow_mut();
            pix.fill_path(
                &path,
                &solid_paint(face, 255),
                FillRule::Winding,
                Transform::identity(),
                None,
            );
            let mut stroke = Stroke::default();
            stroke.width = self.f(bw).max(1.);
            pix.stroke_path(
                &path,
                &solid_paint(border, 255),
                &stroke,
                Transform::identity(),
                None,
            );
        }
    }
    fn fill_rr_grad(&self, x: f32, y: f32, w: f32, h: f32, r: f32, top: u32, bot: u32) {
        if let Some(path) = rounded_rect(x, y, w, h, r) {
            let mut p = Paint::default();
            p.anti_alias = true;
            if let Some(shader) = LinearGradient::new(
                Point::from_xy(0., y),
                Point::from_xy(0., y + h),
                vec![
                    GradientStop::new(0.0, sk_color(top, 255)),
                    GradientStop::new(1.0, sk_color(bot, 255)),
                ],
                SpreadMode::Pad,
                Transform::identity(),
            ) {
                p.shader = shader;
            } else {
                p.set_color(sk_color(top, 255));
            }
            self.pix.borrow_mut().fill_path(
                &path,
                &p,
                FillRule::Winding,
                Transform::identity(),
                None,
            );
        }
    }
    // One tile in the current style: soft or hard shadow, gradient face, crisp rim, and top specular highlight.
    unsafe fn tile(&self, x: i32, y: i32, w: i32, h: i32, k: Look) {
        if k.flat {
            return;
        }
        if k.sd > 0 {
            if k.bw >= 2 {
                self.card_r(x + k.sd, y + k.sd, w, h, k.e, k.shadow);
            } else {
                for (step, alpha) in [(3.0, 22u8), (1.5, 42u8), (0.0, 68u8)] {
                    let spread = step * self.scale;
                    self.fill_rr(
                        self.f(x + k.sd) - spread * 0.5,
                        self.f(y + k.sd) - spread * 0.25,
                        self.f(w) + spread,
                        self.f(h) + spread,
                        self.f(k.e) * 0.5 + spread * 0.5,
                        k.shadow,
                        alpha,
                    );
                }
            }
        }
        let (fx, fy, fw, fh, fr) = (self.f(x), self.f(y), self.f(w), self.f(h), self.f(k.e) * 0.5);
        if k.bw > 0 {
            if k.bw == 1 {
                // Glass / Liquid card: diagonal frosted sheen + crisp luminous 1px rim.
                let top_c = blend(k.face, rgb(0xff, 0xff, 0xff), 0.10);
                let bot_c = blend(k.face, rgb(0x00, 0x00, 0x00), 0.10);
                self.fill_rr_grad(fx, fy, fw, fh, fr, top_c, bot_c);
                if let Some(gloss) = rounded_rect(fx + 1., fy + 1., fw - 2., (fh * 0.42).max(4.), (fr - 1.).max(0.)) {
                    let mut gp = Paint::default();
                    gp.anti_alias = true;
                    if let Some(shader) = LinearGradient::new(
                        Point::from_xy(0., fy),
                        Point::from_xy(0., fy + fh * 0.42),
                        vec![
                            GradientStop::new(0.0, sk_color(rgb(0xff, 0xff, 0xff), 34)),
                            GradientStop::new(1.0, sk_color(rgb(0xff, 0xff, 0xff), 0)),
                        ],
                        SpreadMode::Pad,
                        Transform::identity(),
                    ) {
                        gp.shader = shader;
                        self.pix.borrow_mut().fill_path(
                            &gloss,
                            &gp,
                            FillRule::Winding,
                            Transform::identity(),
                            None,
                        );
                    }
                }
                if let Some(path) = rounded_rect(fx + 0.5, fy + 0.5, fw - 1., fh - 1., (fr - 0.5).max(0.)) {
                    let mut stroke = Stroke::default();
                    stroke.width = self.scale.max(1.);
                    self.pix.borrow_mut().stroke_path(
                        &path,
                        &solid_paint(k.border, 195),
                        &stroke,
                        Transform::identity(),
                        None,
                    );
                }
            } else {
                self.round(x, y, w, h, k.e, k.face, k.border, k.bw);
            }
        } else {
            let top_c = blend(k.face, rgb(0xff, 0xff, 0xff), 0.06);
            let bot_c = blend(k.face, rgb(0x00, 0x00, 0x00), 0.08);
            self.fill_rr_grad(fx, fy, fw, fh, fr, top_c, bot_c);
            if let Some(path) = rounded_rect(fx + 0.5, fy + 0.5, fw - 1., fh - 1., (fr - 0.5).max(0.)) {
                let mut stroke = Stroke::default();
                stroke.width = self.scale.max(1.);
                self.pix.borrow_mut().stroke_path(
                    &path,
                    &solid_paint(rgb(0xff, 0xff, 0xff), 26),
                    &stroke,
                    Transform::identity(),
                    None,
                );
            }
        }
        if k.hi != 0 {
            self.fill_rr(
                self.f(x + k.e / 2 + 2),
                self.f(y) + self.scale * 1.5,
                self.f(w - k.e - 4),
                (self.scale * 1.5).max(1.),
                1.,
                k.hi,
                180,
            );
        }
    }
    // Soft UI depth: soft multi-pass elevation shadow under a gradient face card with subtle rim.
    unsafe fn shadow(&self, x: i32, y: i32, w: i32, h: i32, shade: u32, face: u32) {
        for (oy, spread, alpha) in [(5.0, 5.0, 22u8), (3.0, 2.5, 46u8), (1.5, 0.5, 75u8)] {
            let s = spread * self.scale;
            self.fill_rr(
                self.f(x) + self.scale - s * 0.5,
                self.f(y) + oy * self.scale - s * 0.25,
                self.f(w) + s,
                self.f(h) + s,
                self.f(12) * 0.5 + s * 0.5,
                shade,
                alpha,
            );
        }
        let (fx, fy, fw, fh, fr) = (self.f(x), self.f(y), self.f(w), self.f(h), self.f(12) * 0.5);
        let top_c = blend(face, rgb(0xff, 0xff, 0xff), 0.05);
        let bot_c = blend(face, rgb(0x00, 0x00, 0x00), 0.07);
        self.fill_rr_grad(fx, fy, fw, fh, fr, top_c, bot_c);
        if let Some(path) = rounded_rect(fx + 0.5, fy + 0.5, fw - 1., fh - 1., (fr - 0.5).max(0.)) {
            let mut stroke = Stroke::default();
            stroke.width = self.scale.max(1.);
            self.pix.borrow_mut().stroke_path(
                &path,
                &solid_paint(rgb(0xff, 0xff, 0xff), 24),
                &stroke,
                Transform::identity(),
                None,
            );
        }
    }
    fn stroke_pts(&self, pts: &[(i32, i32)], color: u32, alpha: u8, width: f32) {
        if pts.len() < 2 {
            return;
        }
        let mut pb = PathBuilder::new();
        for (i, &(x, y)) in pts.iter().enumerate() {
            let (fx, fy) = (self.f(x), self.f(y));
            if i == 0 {
                pb.move_to(fx, fy);
            } else {
                pb.line_to(fx, fy);
            }
        }
        if let Some(path) = pb.finish() {
            let mut stroke = Stroke::default();
            stroke.width = width;
            stroke.line_cap = LineCap::Round;
            stroke.line_join = LineJoin::Round;
            self.pix.borrow_mut().stroke_path(
                &path,
                &solid_paint(color, alpha),
                &stroke,
                Transform::identity(),
                None,
            );
        }
    }
    unsafe fn line(&self, pts: &[(i32, i32)], color: u32, width: i32) {
        self.stroke_pts(pts, color, 255, (width as f32 * self.scale).max(1.2));
    }
    // Smooth vertical gradient fill under a trace run, closed down to the baseline.
    unsafe fn fill(&self, pts: &[(i32, i32)], base: i32, color: u32) {
        if pts.len() < 2 {
            return;
        }
        let mut min_y = base;
        let mut pb = PathBuilder::new();
        for (i, &(x, y)) in pts.iter().enumerate() {
            min_y = min_y.min(y);
            let (fx, fy) = (self.f(x), self.f(y));
            if i == 0 {
                pb.move_to(fx, fy);
            } else {
                pb.line_to(fx, fy);
            }
        }
        pb.line_to(self.f(pts[pts.len() - 1].0), self.f(base));
        pb.line_to(self.f(pts[0].0), self.f(base));
        pb.close();
        if let Some(path) = pb.finish() {
            let top = self.f(min_y);
            let bot = self.f(base).max(top + 1.);
            let shader = LinearGradient::new(
                Point::from_xy(0., top),
                Point::from_xy(0., bot),
                vec![
                    GradientStop::new(0.0, sk_color(color, 110)),
                    GradientStop::new(1.0, sk_color(color, 0)),
                ],
                SpreadMode::Pad,
                Transform::identity(),
            );
            let paint = if let Some(shader) = shader {
                let mut p = Paint::default();
                p.shader = shader;
                p.anti_alias = true;
                p
            } else {
                solid_paint(color, 60)
            };
            self.pix.borrow_mut().fill_path(
                &path,
                &paint,
                FillRule::Winding,
                Transform::identity(),
                None,
            );
        }
    }
    unsafe fn trace(&self, pts: &[(i32, i32)], col: u32, style: usize) {
        if matches!(style, SOFT | GLASS | LIQUID) {
            self.stroke_pts(pts, col, 48, 4.5 * self.scale);
        }
        self.stroke_pts(pts, col, 255, (1.75 * self.scale).max(1.4));
    }
    unsafe fn ring(&self, x: i32, y: i32, r: i32, n: Option<f32>, color: u32, base: u32) {
        let cx = self.f(x);
        let cy = self.f(y);
        let rad = self.f(r);
        let sw = if r > 20 { 5.4 } else { 3.0 } * self.scale;
        let mut stroke = Stroke::default();
        stroke.width = sw;
        stroke.line_cap = LineCap::Round;
        let mut pix = self.pix.borrow_mut();
        if let Some(track) = PathBuilder::from_circle(cx, cy, rad) {
            pix.stroke_path(
                &track,
                &solid_paint(base, 145),
                &stroke,
                Transform::identity(),
                None,
            );
        }
        let pct = n.unwrap_or(0.).clamp(0., 100.);
        if pct > 0.2 {
            let steps = ((pct * 0.72).ceil() as usize).max(8);
            let sweep = pct * std::f32::consts::TAU / 100.;
            let mut pb = PathBuilder::new();
            let (mut ex, mut ey) = (cx, cy - rad);
            for i in 0..=steps {
                let a = -std::f32::consts::FRAC_PI_2 + sweep * (i as f32 / steps as f32);
                let (px, py) = (cx + rad * a.cos(), cy + rad * a.sin());
                if i == 0 {
                    pb.move_to(px, py);
                } else {
                    pb.line_to(px, py);
                }
                ex = px;
                ey = py;
            }
            if let Some(arc) = pb.finish() {
                let mut glow = Stroke::default();
                glow.width = sw * 1.9;
                glow.line_cap = LineCap::Round;
                pix.stroke_path(
                    &arc,
                    &solid_paint(color, 44),
                    &glow,
                    Transform::identity(),
                    None,
                );
                pix.stroke_path(
                    &arc,
                    &solid_paint(color, 255),
                    &stroke,
                    Transform::identity(),
                    None,
                );
                if r > 20 {
                    if let Some(tip) = PathBuilder::from_circle(ex, ey, sw * 0.28) {
                        pix.fill_path(
                            &tip,
                            &solid_paint(blend(color, rgb(0xff, 0xff, 0xff), 0.55), 220),
                            FillRule::Winding,
                            Transform::identity(),
                            None,
                        );
                    }
                }
            }
        }
    }
    unsafe fn center_w(&self, x: i32, y: i32, size: i32, weight: i32, col: u32, t: &str) {
        let prev = self.align.get();
        self.align.set(TA_CENTER);
        self.text(x, y, size, weight, col, t);
        self.align.set(prev);
    }
    unsafe fn center(&self, x: i32, y: i32, size: i32, col: u32, t: &str) {
        self.center_w(x, y, size, 600, col, t)
    }
    unsafe fn panel(&self, c: Config, s: &Sample) {
        let [pbg, fg, sub, rule, on] = panel_ink(c);
        self.label(18, 12, 17, fg, "Appearance");
        self.label(308, 14, 14, on, "Done");
        // Dark / Light switch.
        self.card(150, 10, 118, 22, rule);
        self.card(if c.light { 209 } else { 151 }, 11, 56, 20, on);
        self.center(179, 13, 12, if c.light { sub } else { pbg }, "Dark");
        self.center(237, 13, 12, if c.light { pbg } else { sub }, "Light");
        self.card(17, 50, 260, 39, palette(c).bg);
        for i in 0..3 {
            let x = 26 + i as i32 * 84;
            self.card(x, 67, 6, 6, metric_color(c, i, s));
            self.label(
                x + 11,
                60,
                12,
                palette(c).fg,
                &format!("{} {}", ["CPU", "GPU", "RAM"][i], pct(s.load[i])),
            );
        }
        self.label(304, 60, 13, sub, "Reset");
        for (i, (name, _)) in ROWS.iter().enumerate() {
            self.label(19, 109 + i as i32 * 37, 13, sub, name);
        }
        buttons(|i, j, x, y, w, t| {
            let active = selected(c, i, j);
            if (2..=4).contains(&i) {
                let mut demo = c;
                demo.colors[0] = j;
                let col = color(demo, 0);
                if active {
                    self.card(x + 2, y, 32, 31, fg);
                    self.card(x + 4, y + 2, 28, 27, pbg);
                }
                self.card(x + 7, y + 5, 22, 21, col);
            } else {
                self.card(x, y, w, 30, if active { on } else { rule });
                self.center(x + w / 2, y + 5, 13, if active { pbg } else { fg }, t);
            }
        });
    }
    unsafe fn content(
        &self,
        c: Config,
        v: &std::collections::VecDeque<Sample>,
        pane: Option<usize>,
    ) {
        let Palette {
            bg,
            fg,
            sub,
            rule,
            face,
            accent: _,
        } = palette(c);
        let k = look(c);
        let blank = Sample::default();
        let s = if sample_fresh() {
            v.back().unwrap_or(&blank)
        } else {
            &blank
        };
        if pane == Some(3) {
            self.panel(c, s);
            return;
        }
        let large = c.expanded || panes::hover();
        let row = c.dock && !large;
        let soft = c.style == SOFT;
        let orbit = c.style == ORBIT;
        let swiss = c.style == SWISS;
        if !row && pane.is_none() {
            self.card(16, 7, 27, 29, rgb(0x10, 0x15, 0x1e));
            self.line(&[(20,22),(25,22),(29,13),(34,29),(38,22),(41,22)], rgb(0x75,0xef,0xaa), 2);
            self.label(49, 11, 16, fg, "System Pulse");
            for (y, k) in [(18, 303), (26, 296)] {
                self.line(&[(291, y), (310, y)], sub, 1);
                self.card(k - 3, y - 3, 7, 7, fg);
            }
            for x in [333, 339, 345] {
                self.card(x, 21, 3, 3, sub);
            }
        }
        for (i, title) in ["CPU", "GPU", "RAM"].iter().enumerate() {
            let accent = metric_color(c, i, s);
            let n = s.load[i];
            let value = pct(n);
            let detail = if i == 2 {
                s.memory.clone()
            } else {
                s.temp[i]
                    .map(|t| format!("{t:.0} °C"))
                    .unwrap_or("Unavailable".into())
            };
            if let Some(p) = pane {
                if i == p {
                    self.tile(4, 4, 160, 70, k);
                    self.ring(35, 39, 24, n, accent, rule);
                    self.center_w(35, 29, 14, 700, fg, &value);
                    self.label(72, 15, 16, fg, title);
                    self.caption(72, 40, 12, sub, &detail);
                }
                continue;
            }
            if !large {
                let (x, y) = if row {
                    (14 + i as i32 * 104, 23)
                } else {
                    (20 + i as i32 * 113, 64)
                };
                if row {
                    self.tile(x - 8, 5, 98, 34, k);
                } else {
                    self.tile(x - 8, 40, 108, 56, k);
                }
                if swiss {
                    for j in 0..4 {
                        let h = 6 + j * 4;
                        self.card(
                            x + j * 5,
                            y + 9 - h,
                            3,
                            h,
                            if n.is_some_and(|v| v > 25. * j as f32) {
                                accent
                            } else {
                                rule
                            },
                        );
                    }
                } else {
                    self.ring(x + 10, y, 9, n, accent, rule);
                }
                self.label(x + 25, y - 9, 11, sub, title);
                self.value(x + 58, y - 11, 15, fg, &value);
                if !row {
                    self.fill_rr(self.f(x), self.f(y + 21), self.f(94), self.f(4), 2. * self.scale, rule, 150);
                    if let Some(n) = n {
                        let fw = (n * 0.94).max(4.);
                        self.fill_rr_grad(
                            self.f(x),
                            self.f(y + 21),
                            fw * self.scale,
                            self.f(4),
                            2. * self.scale,
                            blend(accent, rgb(0xff, 0xff, 0xff), 0.25),
                            accent,
                        );
                    }
                }
                continue;
            }
            if orbit || soft {
                let x = 67 + i as i32 * 116;
                if soft {
                    self.shadow(x - 54, 54, 107, 173, rule, face);
                }
                self.center(x, 65, 14, sub, title);
                self.ring(x, 137, 39, n, accent, rule);
                self.center_w(x, 121, 22, 700, fg, &value);
                self.center_w(x, 191, 12, 400, sub, &detail);
                continue;
            }
            let y = 46 + i as i32 * 65;
            self.tile(12, y, 342, 59, k);
            self.label(21, y + 9, 15, if swiss { fg } else { accent }, title);
            self.caption(21, y + 31, 12, sub, &detail);
            self.set_align(TA_RIGHT);
            self.value(345, y + 12, 25, fg, &value);
            self.set_align(TA_LEFT);
            let base = y + 46;
            match c.graph {
                2 => {
                    for j in 0..30 {
                        self.card(
                            115 + j * 5,
                            base - 20,
                            3,
                            20,
                            if s.load[i].is_some_and(|n| n > j as f32 * 100. / 30.) {
                                accent
                            } else {
                                rule
                            },
                        );
                    }
                }
                1 => {
                    for (j, item) in v.iter().rev().take(30).enumerate() {
                        if let Some(n) = item.load[i] {
                            let h = (n * 0.34) as i32 + 2;
                            self.card(260 - j as i32 * 5, base - h, 3, h, accent);
                        }
                    }
                }
                _ => {
                    self.line(&[(114, base), (263, base)], rule, 1);
                    // Soft tint under the trace, so the line reads as a filled area.
                    let tint = blend(bg, accent, 0.16);
                    let mut pts = vec![];
                    for (j, item) in v.iter().rev().enumerate() {
                        if let Some(n) = item.load[i] {
                            pts.push((262 - j as i32 * 148 / 59, base - (n * 0.35) as i32));
                        } else {
                            self.fill(&pts, base, tint);
                            self.trace(&pts, accent, c.style);
                            pts.clear();
                        }
                    }
                    self.fill(&pts, base, tint);
                    self.trace(&pts, accent, c.style);
                    if let Some(n) = s.load[i] {
                        self.card(259, base - 3 - (n * 0.35) as i32, 6, 6, accent);
                    }
                }
            }
            if i < 2 && k.flat {
                self.card(20, y + 62, 326, 1, rule);
            }
        }
    }
}
pub unsafe fn paint(h: HWND) {
    let mut ps = zeroed();
    let target = BeginPaint(h, &mut ps);
    let mut r = zeroed();
    GetClientRect(h, &mut r);
    let dc = CreateCompatibleDC(target);
    let buf = CreateCompatibleBitmap(target, r.right, r.bottom);
    let old = SelectObject(dc, buf);
    let pane = panes::index(h);
    let cur = CFG.get();
    let bg_col = if pane == Some(3) {
        panel_ink(cur)[0]
    } else {
        palette(cur).bg
    };
    SetBkMode(dc, TRANSPARENT as _);
    let c = CFG.get();
    let scale = r.right as f32
        / match pane {
            Some(3) => 366.,
            Some(_) => 168.,
            None => dimensions(c).0 as f32,
        };
    let canvas = Canvas::new(dc, scale, r.right as u32, r.bottom as u32, bg_col);
    HISTORY.with_borrow(|v| canvas.content(c, v, pane));
    canvas.flush_to_dc();
    BitBlt(target, 0, 0, r.right, r.bottom, dc, 0, 0, SRCCOPY);
    SelectObject(dc, old);
    if TEST.get() && c.editing {
        let mut info: BITMAPINFO = zeroed();
        let hdr = &mut info.bmiHeader;
        hdr.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        hdr.biWidth = r.right;
        hdr.biHeight = r.bottom;
        hdr.biPlanes = 1;
        hdr.biBitCount = 32;
        let mut pixels = vec![0u8; (r.right * r.bottom * 4) as usize];
        if GetDIBits(
            dc,
            buf,
            0,
            r.bottom as _,
            pixels.as_mut_ptr().cast(),
            &mut info,
            DIB_RGB_COLORS,
        ) != 0
        {
            let mut bmp = b"BM".to_vec();
            for n in [
                pixels.len() as u32 + 54,
                0,
                54,
                40,
                r.right as u32,
                r.bottom as u32,
                0x200001,
                0,
                pixels.len() as u32,
                0,
                0,
                0,
                0,
            ] {
                bmp.extend(n.to_le_bytes());
            }
            bmp.extend(pixels);
            let path = match pane {
                Some(3) => "panel.bmp".into(),
                Some(i) => format!("detached-{i}.bmp"),
                None if c.expanded => format!("style-{}.bmp", c.style),
                None => "appearance.bmp".into(),
            };
            let _ = fs::write(path, bmp);
        }
    }
    DeleteObject(buf);
    DeleteDC(dc);
    EndPaint(h, &ps);
}
#[test]
fn controls() {
    let mut c: Config = serde_json::from_str(r#"{"alpha":217,"dock":true}"#).unwrap();
    c.editing = true;
    buttons(|i, j, x, y, w, _| {
        select(&mut c, x + w / 2, y + 13);
        assert!(selected(c, i, j));
    });
    let d: Config = serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();
    assert!(!d.editing && d.dock && d.alpha == 217 && d.style == LIQUID && d.colors == [5; 3]);
    select(&mut c, 310, 60);
    assert_eq!(c.style, BENTO);
    select(&mut c, 310, 18);
    assert!(!c.editing);
}
