use std::{env, fs, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") { return; }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    // The 32px application icon follows assets/system-pulse-logo.svg.
    let mut icon = vec![0u8, 0, 1, 0, 1, 0, 32, 32, 0, 0, 1, 0, 32, 0];
    for i in [4264u32, 22, 40, 32, 64, 0x200001, 0, 4096, 0, 0, 0, 0] {
        icon.extend(i.to_le_bytes());
    }
    let trace = [
        (4., 16.),
        (11., 16.),
        (14., 9.),
        (18., 23.),
        (21., 16.),
        (27., 16.),
    ];
    for y in (0..32).rev() {
        for x in 0..32 {
            let (x, y) = (x as f32, y as f32);
            let pulse = trace.windows(2).any(|p| {
                let (a, b) = p[0];
                let (u, v) = (p[1].0 - a, p[1].1 - b);
                let t = (((x - a) * u + (y - b) * v) / (u * u + v * v)).clamp(0., 1.);
                (x - a - t * u).hypot(y - b - t * v) < 1.6
            });
            let edge = (x - x.clamp(7., 24.)).hypot(y - y.clamp(7., 24.)) > 7.;
            icon.extend(if edge {
                [0; 4]
            } else if pulse {
                [170, 239, 117, 255]
            } else {
                [30, 21, 16, 255]
            });
        }
    }
    icon.resize(4286, 0);
    fs::write(out.join("pulse.ico"), icon).unwrap();
    fs::write(out.join("pulse.rc"), "1 ICON \"pulse.ico\"\r\n").unwrap();
    let kits =
        PathBuf::from(env::var_os("ProgramFiles(x86)").unwrap()).join(r"Windows Kits\10\bin");
    let rc = fs::read_dir(kits)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path().join(r"x64\rc.exe"))
        .filter(|p| p.exists())
        .max()
        .unwrap_or_else(|| "rc.exe".into());
    assert!(Command::new(rc)
        .current_dir(&out)
        .args(["/nologo", "pulse.rc"])
        .status()
        .expect("Windows SDK rc.exe is required")
        .success());
    println!("cargo:rustc-link-arg={}", out.join("pulse.res").display());
}
