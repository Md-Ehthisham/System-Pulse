use eframe::egui::{self, Color32, RichText};
use std::time::{Duration, Instant};
use sysinfo::System;

struct Pulse {
    sys: System,
    gpu: Option<nvml_wrapper::Nvml>,
    cpu: Option<f32>,
    gpu_load: Option<f32>,
    gpu_temp: Option<f32>,
    ram: Option<(f32, f64, f64)>,
    last: Instant,
    expanded: bool,
    pin: bool,
    opacity: f32,
}
impl Pulse {
    fn new() -> Self {
        let mut sys = System::new().unwrap_or_else(|_| panic!("Unable to initialize system monitoring"));
        sys.refresh_cpu_usage();
        Self { sys, gpu: nvml_wrapper::Nvml::init().ok(), cpu: None, gpu_load: None,
            gpu_temp: None, ram: None, last: Instant::now(), expanded: true,
            pin: true, opacity: 0.96 }
    }
    fn sample(&mut self) {
        self.sys.refresh_cpu_usage();
        self.sys.refresh_memory();
        self.cpu = Some(self.sys.global_cpu_usage());
        let total = self.sys.total_memory() as f64;
        let used = self.sys.used_memory() as f64;
        self.ram = (total > 0.0).then_some(((100.0 * used / total) as f32, used / 1073741824.0, total / 1073741824.0));
        if self.gpu.is_none() { self.gpu = nvml_wrapper::Nvml::init().ok(); }
        if let Some(dev) = self.gpu.as_ref().and_then(|n| n.device_by_index(0).ok()) {
            self.gpu_load = dev.utilization_rates().ok().map(|v| v.gpu as f32);
            self.gpu_temp = dev.temperature(nvml_wrapper::enum_wrappers::device::TemperatureSensor::Gpu).ok().map(|v| v as f32);
        } else { self.gpu_load = None; self.gpu_temp = None; }
        self.last = Instant::now();
    }
}
fn shade(usage: Option<f32>, temp: Option<f32>, cpu: bool) -> Color32 {
    if usage.is_some_and(|x| x >= 90.0) || temp.is_some_and(|x| x >= if cpu {90.0} else {85.0}) { Color32::from_rgb(239,69,74) }
    else if usage.is_some_and(|x| x >= 75.0) || temp.is_some_and(|x| x >= if cpu {80.0} else {75.0}) { Color32::from_rgb(242,169,54) }
    else { Color32::from_rgb(120,232,181) }
}
impl eframe::App for Pulse {
    fn ui(&mut self, root: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = root.ctx().clone();
        if self.last.elapsed() >= Duration::from_secs(1) { self.sample(); }
        ctx.request_repaint_after(Duration::from_millis(250));
        let fill = Color32::from_rgba_unmultiplied(18,21,28,(255.0*self.opacity) as u8);
        egui::Frame::NONE.fill(fill).corner_radius(18.0).inner_margin(16.0).show(root, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("SYSTEM PULSE").strong().size(16.0));
                if ui.button(if self.expanded {"−"} else {"+"}).clicked() { self.expanded = !self.expanded; }
            });
            ui.horizontal(|ui| {
                for (name,value,temp,cpu) in [
                    ("CPU",self.cpu,None,true),
                    ("GPU",self.gpu_load,self.gpu_temp,false),
                    ("RAM",self.ram.map(|r|r.0),None,false),
                ] {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(name).color(Color32::LIGHT_GRAY).size(12.0));
                        ui.label(RichText::new(value.map(|v|format!("{v:.0}%")).unwrap_or("--".into())).color(shade(value,temp,cpu)).strong().size(23.0));
                        if self.expanded {
                            ui.add(egui::ProgressBar::new(value.unwrap_or(0.0)/100.0).fill(shade(value,temp,cpu)).desired_width(90.0));
                            ui.label(if name=="RAM"{self.ram.map(|(_,u,t)|format!("{u:.1}/{t:.1} GB")).unwrap_or("--".into())}
                                else {temp.map(|v|format!("{v:.0} °C")).unwrap_or("Unavailable".into())});
                        }
                    });
                    ui.add_space(9.0);
                }
            });
            if self.expanded { ui.separator(); ui.horizontal(|ui| {
                ui.checkbox(&mut self.pin,"Always on top");
                ui.add(egui::Slider::new(&mut self.opacity,0.55..=1.0).text("Opacity"));
            });}
        });
        ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(if self.pin {egui::WindowLevel::AlwaysOnTop} else {egui::WindowLevel::Normal}));
    }
}
pub fn run() {
    let opts=eframe::NativeOptions{viewport:egui::ViewportBuilder::default()
        .with_title("System Pulse").with_inner_size([390.0,190.0]).with_transparent(true)
        .with_decorations(false).with_resizable(false),..Default::default()};
    let _=eframe::run_native("System Pulse",opts,Box::new(|_|Ok(Box::new(Pulse::new()))));
}
