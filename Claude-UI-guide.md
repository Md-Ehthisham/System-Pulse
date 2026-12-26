# System Pulse 1.2 UI redesign brief

Redesign the Windows widget and its appearance panel. Return complete changed Rust files and list the changes. Keep the lightweight native renderer, existing features, one-second sensor updates and saved settings compatible. Use real readings only. Preserve Unavailable and -- for missing data. Report which tests actually ran.

## Design direction

The compact widget uses a Dynamic Island-inspired pill with glanceable numbers and colored progress rings. Expanded styles include soft UI (neumorphism-inspired raised surfaces), glassmorphism, OLED black, minimal typography and Orbit radial gauges. Keep the visual hierarchy clear even at 100% usage. Included PNGs are real render samples before Windows applies the outer mask and transparency.

## How the code fits together

- src/draw.rs is the main styling file. This is custom-drawn Win32 GDI via windows-sys, using immediate-mode drawing in Rust. palette and color define colors in Windows COLORREF order (0x00BBGGRR). Canvas scales logical coordinates to pixels. label, card, trace and ring draw primitives. content lays out the widget and mini-widgets. panel draws Appearance. buttons and select control clickable areas. paint buffers the frame and releases GDI resources.
- src/main.rs owns Config, persistence, the tray, the sample history and the Windows message loop. Keep dimensions, place and proc hit regions aligned with any layout changes.
- src/panes.rs handles separate windows, hover expansion, animation, rounding and compositor effects. Update sync and pane_proc together when changing panel or mini-widget sizes.
- src/sensors.rs defines Sample and the shared background sampler. src/gpu.rs provides Windows GPU measurements. Included for compilation and context.

## Checks

Use Windows x64 MSVC Rust with Windows SDK. Run cargo test --release, cargo build --locked --release and then .\test.ps1 from the extracted project. The visible smoke test saves BMP previews. Inspect at 100%, 125% and 150% scaling where possible. Check compact and expanded layouts, the settings panel, detached windows and hover transitions. Avoid a continuous render loop. Compare memory in compact mode with the panel closed.
