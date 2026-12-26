use nvml_wrapper::{enum_wrappers::device::TemperatureSensor, Nvml};
use std::{
    sync::mpsc::Receiver,
    time::{Duration, Instant},
};
#[derive(Default, Clone, Debug)]
pub struct Sample {
    pub load: [Option<f32>; 3],
    pub temp: [Option<f32>; 2],
    pub memory: String,
}
#[derive(serde::Deserialize)]
struct Sensor {
    #[serde(rename = "Name")]
    name: String,
    #[serde(rename = "Value")]
    value: Option<f32>,
    #[serde(rename = "Identifier")]
    id: String,
}
fn package(w: &wmi::WMIConnection) -> Option<f32> {
    let rows: Vec<Sensor> = w
        .raw_query("SELECT Name, Value, Identifier FROM Sensor WHERE SensorType='Temperature'")
        .ok()?;
    rows.into_iter()
        .filter(|s| s.name == "CPU Package" && s.id.contains("cpu"))
        .filter_map(|s| s.value)
        .filter(|v| (1.0..=125.0).contains(v))
        .reduce(f32::max)
}
use windows_sys::Win32::{
    Foundation::*,
    System::{Diagnostics::ToolHelp::*, SystemInformation::*, Threading::GetSystemTimes},
};
fn provider_running() -> bool {
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE {
            return false;
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of_val(&entry) as _;
        let mut ok = Process32FirstW(snap, &mut entry);
        let mut found = false;
        while ok != 0 {
            let name = "LibreHardwareMonitor.exe";
            if entry.szExeFile[name.len()] == 0
                && entry
                    .szExeFile
                    .iter()
                    .zip(name.bytes())
                    .all(|(&a, b)| a < 128 && (a as u8).eq_ignore_ascii_case(&b))
            {
                found = true;
                break;
            }
            ok = Process32NextW(snap, &mut entry);
        }
        CloseHandle(snap);
        found
    }
}
fn times() -> Option<(u64, u64)> {
    unsafe {
        let (mut idle, mut kernel, mut user) =
            (std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        if GetSystemTimes(&mut idle, &mut kernel, &mut user) == 0 {
            return None;
        }
        let ticks = |t: FILETIME| ((t.dwHighDateTime as u64) << 32) | t.dwLowDateTime as u64;
        Some((ticks(kernel) + ticks(user), ticks(idle)))
    }
}
fn cpu((prev, idle0): (u64, u64), (total, idle): (u64, u64)) -> Option<f32> {
    let elapsed = total.checked_sub(prev)?;
    let busy = elapsed.checked_sub(idle.checked_sub(idle0)?)?;
    (elapsed > 0).then(|| 100. * busy as f32 / elapsed as f32)
}
#[test]
fn cpu_delta() {
    assert_eq!(cpu((20, 5), (120, 80)), Some(25.));
    assert_eq!(cpu((1, 1), (1, 1)), None);
}
pub fn start() -> Receiver<(Instant, Sample)> {
    let (tx, rx) = std::sync::mpsc::sync_channel(2);
    std::thread::spawn(move || {
        let mut last = None;
        let mut gpu = crate::gpu::Gpu::open();
        let mut nv = None;
        let mut retry = 0;
        let mut w = None;
        for tick in 0u64.. {
            let now = Instant::now();
            if tick % 30 == 0 {
                if w.is_none() && provider_running() {
                    w = wmi::WMIConnection::with_namespace_path(r"ROOT\LibreHardwareMonitor").ok()
                }
            }
            let mut s = Sample::default();
            let mut ram: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
            ram.dwLength = std::mem::size_of_val(&ram) as _;
            if unsafe { GlobalMemoryStatusEx(&mut ram) } != 0 && ram.ullTotalPhys > 0 {
                let total = ram.ullTotalPhys as f64;
                let used = total - ram.ullAvailPhys as f64;
                s.memory = format!("{:.1} / {:.1} GB", used / 1073741824., total / 1073741824.);
                s.load[2] = Some((100. * used / total) as f32);
            }
            let t = times();
            s.load[0] = last.zip(t).and_then(|(a, b)| cpu(a, b));
            last = t;
            if let Some((load, temp)) = gpu.as_mut().map(|adapter| adapter.read()) {
                if tick > 0 {
                    s.load[1] = load;
                }
                s.temp[1] = temp;
                if load.is_none() {
                    // WDDM usage failed: switch to NVML for this session's usage reading.
                    gpu = None;
                }
            }
            if gpu.is_none() || s.temp[1].is_none() {
                if nv.is_none() && tick >= retry {
                    nv = Nvml::init().ok();
                    retry = tick + 30;
                }
                if let Some(g) = nv.as_ref().and_then(|n| n.device_by_index(0).ok()) {
                    if gpu.is_none() {
                        s.load[1] = g.utilization_rates().ok().map(|u| u.gpu as f32);
                    }
                    s.temp[1] = s.temp[1]
                        .or_else(|| g.temperature(TemperatureSensor::Gpu).ok().map(|t| t as f32));
                }
            } else {
                nv = None;
                retry = 0;
            }
            s.temp[0] = w.as_ref().and_then(package);
            if s.temp[0].is_none() {
                w = None
            }
            if let Err(std::sync::mpsc::TrySendError::Disconnected(_)) = tx.try_send((now, s)) {
                break;
            }
            std::thread::sleep(Duration::from_secs(1).saturating_sub(now.elapsed()))
        }
    });
    rx
}
