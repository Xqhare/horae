#[cfg(target_family = "unix")]
mod unix;
use unix as sys;

#[cfg(target_family = "windows")]
mod windows;
#[cfg(target_family = "windows")]
use windows as sys;

pub use sys::detect_local_offset;
