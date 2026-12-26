<div align="center">

<img src="assets/system-pulse-logo.svg" alt="System Pulse Logo" width="88" height="88" />

# System Pulse

**Ultra-lightweight native Windows CPU, GPU & RAM desktop widget — built in Rust.**  
*8 visual styles · Taskbar dock or floating · Detachable gauges · ~450 KB binary · Zero Electron bloat.*

[![Latest Release](https://img.shields.io/github/v/release/Md-Ehthisham/System-Pulse?style=for-the-badge&color=75efaa&labelColor=10151e)](https://github.com/Md-Ehthisham/System-Pulse/releases/latest)
[![Total Downloads](https://img.shields.io/github/downloads/Md-Ehthisham/System-Pulse/total?style=for-the-badge&color=58a6ff&labelColor=10151e)](https://github.com/Md-Ehthisham/System-Pulse/releases/latest)
[![Platform](https://img.shields.io/badge/Windows-x64-0078D6?style=for-the-badge&logo=windows&logoColor=white&labelColor=10151e)](https://github.com/Md-Ehthisham/System-Pulse/releases/latest)
[![Built with Rust](https://img.shields.io/badge/Rust-Native_Win32%2FGDI-orange?style=for-the-badge&logo=rust&labelColor=10151e)](#-build-from-source)
[![License: MIT](https://img.shields.io/github/license/Md-Ehthisham/System-Pulse?style=for-the-badge&color=a371f7&labelColor=10151e)](LICENSE)

<br />

### ⚡ One-Click Download (Windows 10 / 11 x64)

<table>
  <tr>
    <td align="center">
      <a href="https://github.com/Md-Ehthisham/System-Pulse/releases/latest/download/System-Pulse-Setup.exe">
        <img src="https://img.shields.io/badge/⬇_Download_Installer-System--Pulse--Setup.exe_(2.2_MB)-2ea44f?style=for-the-badge" alt="Download Windows Installer" />
      </a>
      <br />
      <sub>Recommended · No admin rights required · Clean Start Menu &amp; Uninstall entry</sub>
    </td>
    <td align="center">
      <a href="https://github.com/Md-Ehthisham/System-Pulse/releases/latest/download/system-pulse.exe">
        <img src="https://img.shields.io/badge/📦_Portable_EXE-system--pulse.exe_(450_KB)-1f6feb?style=for-the-badge" alt="Download Portable EXE" />
      </a>
      <br />
      <sub>Zero install · Drop anywhere and run</sub>
    </td>
  </tr>
</table>

<sub><i>Note: Releases are currently unsigned, so Windows SmartScreen may show a reputation prompt — click <b>More info → Run anyway</b>. Exit the tray app before upgrading or uninstalling.</i></sub>

</div>

---

## ✨ Visual Showcase

| Orbit (Dark) | Soft UI (Light) | Trace Graphs (Dark) |
| :---: | :---: | :---: |
| <img src="assets/preview-orbit-dark.png" alt="Orbit Dark Style" width="260" /> | <img src="assets/preview-soft-light.png" alt="Soft UI Light Style" width="260" /> | <img src="assets/preview-trace-dark.png" alt="Trace Graphs Dark Style" width="260" /> |

| Appearance Customizer | Compact Bar &amp; Detached Mini-Widget |
| :---: | :---: |
| <img src="assets/preview-appearance.png" alt="Appearance Customizer Panel" width="240" /> | <img src="assets/preview-compact.png" alt="Compact Bar" width="280" /><br /><br /><img src="assets/preview-detached.png" alt="Detached RAM Mini-Widget" width="180" /> |

---

## 🚀 Why System Pulse?

Most desktop monitors ship a 150 MB Chromium/Electron runtime just to show three numbers. **System Pulse** is written in **Rust** directly against native **Win32 + GDI** with a buffered once-per-second redraw and no GPU renderer overhead:

- **🪶 Featherweight footprint**: ~450 KB executable, ~15 MB RAM, negligible CPU usage.
- **🎨 8 Styles × Light & Dark**: **Soft UI**, **Orbit**, **Brutal**, **Swiss**, **Bento**, **Clay**, **Glass** (Windows compositor blur with translucent fallback), and **Liquid**.
- **📊 3 Visualization Modes**: **Trace** (60-second sparkline), **Bars** (30 samples), or **Meter** (instant readout). *Soft UI and Orbit render live progress rings.*
- **📌 Taskbar Dock or Floating**: Dock to the bottom-right of your monitor's usable desktop (with optional hover-to-expand) or float anywhere with always-on-top and opacity controls.
- **🧩 Detachable Mini-Widgets**: Pop out independent, draggable CPU, GPU, or RAM gauges sharing the same sensor feed.
- **🚦 Smart Threshold Warnings**:
  - **CPU / GPU / RAM usage**: turns **Amber** at `75%` and **Red** at `90%`.
  - **CPU temperature**: turns **Amber** at `80°C` and **Red** at `90°C`.
  - **GPU temperature**: turns **Amber** at `75°C` and **Red** at `85°C`.
- **🔒 100% Local & Private**: Zero telemetry, zero network calls, zero kernel drivers installed.

---

## 🎛️ Controls & Customization

- **Move & Expand**: Drag the floating header to reposition across monitors. Click the readings to expand or collapse the 60-second graphs. *(The first CPU sample appears after the second 1-second measurement.)*
- **Appearance Panel**: Click the sliders icon by the title (or right-click → **Appearance**). Customize style, light/dark mode, individual CPU/GPU/RAM accent colors, graph type, scale, corner radius, glass blur, hover behavior, and detached mini-widgets. Changes save immediately.
- **Settings Menu**: Right-click the widget or tray icon (or click `•••`) for **Taskbar mode**, **Expanded graphs**, **Always on top**, **Opacity**, and **Start at sign-in**.
- **Taskbar Mode**: Anchors cleanly to the bottom-right of the current monitor's usable desktop, adapts to DPI/display changes, and supports hover-preview or pinned expansion (**Stay** in Appearance disables hover).
- **Tray & Lifecycle**: Left-click the tray icon to show. `Alt+F4` hides while keeping sensor history alive. Use **Exit** in the tray menu to stop sampling.
- **Detached Mini-Widgets**: Right-click any detached gauge to remove it.
- **Config & Uninstall**: Preferences are stored in `%LOCALAPPDATA%\System Pulse\settings.json`. Startup uses `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` (`System Pulse`). Uninstall anytime via **Windows Settings → Apps → Installed apps → System Pulse**.

---

## 🌡️ Sensors & Accuracy

- **CPU & RAM**: Sampled natively via Windows `GetSystemTimes` and `GlobalMemoryStatusEx` (binary GB units; Windows reserves a portion of installed RAM).
- **GPU (NVIDIA)**: Uses Windows WDDM for the busiest engine load and temperature on the first suitable NVIDIA adapter, falling back independently to **NVML** on demand when a native reading is unavailable. *(Note: WDDM engine load can differ slightly from NVIDIA Control Panel utilization, and polling can keep a laptop GPU awake.)*
- **CPU Package Temperature (Optional)**: Windows does not reliably expose Intel CPU package temperature without a driver, and System Pulse installs no drivers. If you run [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor/releases) with hardware monitoring enabled, System Pulse automatically checks `ROOT\LibreHardwareMonitor` for the CPU Package sensor (retrying every 30 seconds).
- **Stale Data Guard**: If samples become 3 seconds old, stale values and history are cleared (`--` for usage, `Unavailable` for temperature).

---

## 🛠️ Build from Source

### Windows (Primary)

Requires **stable Rust (x64 MSVC)**, **Visual Studio C++ Build Tools** with the Windows SDK, and **Inno Setup 6** (for installer packaging):

```powershell
# Build release binary + System-Pulse-Setup.exe installer
.\build.ps1

# Build only the release binary
.\build.ps1 -AppOnly

# Run the 15-second live smoke test (logs to smoke.log & generates style BMPs)
.\test.ps1
```

### Linux & macOS (Experimental)

An experimental `egui` (`eframe`) frontend is included for Linux and macOS (supports CPU, RAM, optional NVIDIA GPU monitoring, compact/expanded views, pinning, and opacity; CPU temperature is not yet available):

```bash
./build-linux.sh   # Linux
./build-macos.sh   # macOS (untested on Mac hardware)
```

---

<div align="center">

### ⭐ If System Pulse saves your RAM and cleans up your desktop, give it a Star!

[Download Latest Installer](https://github.com/Md-Ehthisham/System-Pulse/releases/latest/download/System-Pulse-Setup.exe) · [View All Releases](https://github.com/Md-Ehthisham/System-Pulse/releases) · [Report an Issue](https://github.com/Md-Ehthisham/System-Pulse/issues)

</div>
