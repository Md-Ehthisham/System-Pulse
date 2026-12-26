# System Pulse 1.5

Windows x64 widget with an experimental Linux/macOS interface. On Windows, run the release installer or build with .\build.ps1. No elevation is required. This build is unsigned. Windows may display a reputation warning. Exit the tray app before upgrading or uninstalling.

CPU, GPU, and RAM accents become amber at 75% usage and red at 90%. CPU temperature also triggers amber at 80°C and red at 90°C, while GPU temperature triggers amber at 75°C and red at 85°C.

The Linux and macOS source uses egui. Run ./build-linux.sh on Linux or ./build-macos.sh on macOS. These versions currently offer CPU, RAM, optional NVIDIA GPU monitoring, compact/expanded display, pinning and opacity. The macOS app has not been built or tested on a Mac. CPU temperature is unavailable in these builds until a reliable platform sensor is integrated.

## Appearance

Click the sliders by the title or right-click > Appearance. Choose Soft UI, Orbit, Brutal, Swiss, Bento, Clay, Glass or Liquid. Each has light and dark variants. The panel shows live readings. Choose CPU, GPU and RAM colors separately. Soft UI and Orbit use rings in place of graphs. Glass relies on Windows compositor support for blur and falls back to translucency. Detach opens independent draggable mini-widgets sharing the same sensor feed. Right-click a mini-widget to remove it. Choices save immediately. Reset restores visual defaults and Done closes the panel. Trace shows 60 samples, Bars 30 samples, Meter the latest reading. Use the dots menu for opacity and positioning.

## Controls

- Drag the floating header. Click the readings to expand or collapse the 60-s graphs. The first CPU sample needs a second measurement.
- Right-click the widget or tray icon, or click the header dots. Settings offers taskbar mode, expanded graphs, always on top, opacity and optional sign-in launch. Uncheck Taskbar mode to float again.
- Taskbar mode anchors at the bottom right of the current monitor's usable desktop. Hover for a temporary preview or click to pin expansion. Choose Stay in Appearance to disable hover. The widget adapts to DPI and display changes.
- Left-click the tray icon to show. Alt+F4 hides. Use Exit to stop sampling. Hiding continues sampling to preserve graph history.
- Preferences live in %LOCALAPPDATA%\System Pulse\settings.json. To reset, exit and rename this file. Startup uses HKCU\Software\Microsoft\Windows\CurrentVersion\Run (System Pulse). Disable before moving a portable copy.
- Uninstall via Windows Settings > Apps > Installed apps > System Pulse. Preferences are retained.

## Sensors

Windows GetSystemTimes and GlobalMemoryStatusEx sample whole-system CPU and physical memory (GB displayed in binary units). Windows reserves some installed RAM. Windows WDDM provides the busiest engine load and temperature for the first suitable NVIDIA adapter. This can differ from NVIDIA utilization. NVML is loaded on demand when a native GPU reading is missing. GPU load and temperature fall back independently. When samples are three seconds old, the widget clears stale values and history. Use a compatible NVIDIA driver. Polling can keep a laptop GPU awake, affecting battery life. Missing usage shows -- and missing temperatures show Unavailable.
Windows does not reliably expose Intel CPU package temperature directly. Optionally run LibreHardwareMonitor from https://github.com/LibreHardwareMonitor/LibreHardwareMonitor/releases with hardware monitoring enabled. Its sensor driver may require administrator rights and may be restricted by Windows security. System Pulse installs no sensor drivers. When LibreHardwareMonitor.exe is running, it checks ROOT\LibreHardwareMonitor for a CPU Package temperature under a CPU identifier, retrying every 30 seconds. No ACPI or estimated substitute is used.

## Build and check

Install stable Rust x64 MSVC, Visual Studio C++ Build Tools with Windows SDK, and Inno Setup 6 for packaging. From this folder in PowerShell run .\build.ps1 or .\build.ps1 -AppOnly. Cargo.lock pins the tested versions. Native Win32/GDI uses a buffered, once-per-second redraw without a GPU renderer.
Run .\test.ps1 for a visible 15-second test. It logs real measurements and bounds to smoke.log without saving preferences. The test writes BMP previews of each style, the compact display, detached windows and settings panel. These contain real readings before window masking and compositor effects. For manual checks drag the header between screens, try the opacity and pin controls, restart, then check tray Show/Hide and Exit.
