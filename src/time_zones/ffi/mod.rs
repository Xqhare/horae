#[cfg(target_family = "unix")]
mod unix;
use unix as sys;

#[cfg(target_family = "windows")]
mod windows;
#[cfg(target_family = "windows")]
use windows as sys;

pub use sys::detect_local_offset;

#[test]
fn basic_local_offset() {
    assert!(detect_local_offset().is_some());
}
