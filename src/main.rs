#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
#[cfg(not(target_os = "windows"))]
#[path = "unix.rs"]
mod unix;
#[cfg(not(target_os = "windows"))]
fn main() { unix::run(); }
#[cfg(target_os = "windows")]
mod gpu;

#[cfg(target_os = "windows")]
mod draw;
#[cfg(target_os = "windows")]
mod panes;
#[cfg(target_os = "windows")]
mod sensors;
#[cfg(target_os = "windows")]
use sensors::Sample;
#[cfg(target_os = "windows")]
use std::{
    cell::{Cell, RefCell},
    fs,
    mem::{size_of, zeroed},
    path::PathBuf,
    ptr::{null, null_mut},
};
#[cfg(target_os = "windows")]
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::{LibraryLoader::GetModuleHandleW, Registry::*, Threading::CreateMutexW},
    UI::{HiDpi::*, Shell::*, WindowsAndMessaging::*},
};
#[cfg(target_os = "windows")]
include!("windows_app.rs");
#[cfg(target_os = "windows")]
fn main() { run(); }
#[cfg(target_os = "windows")]
fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain(Some(0)).collect() }
