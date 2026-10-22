use std::mem::MaybeUninit;

pub fn detect_local_offset() -> Option<f64> {
    get_active_timezone_offset().ok()
}

#[allow(non_snake_case)]
#[repr(C)]
struct SYSTEMTIME {
    wYear: u16,
    wMonth: u16,
    wDayOfWeek: u16,
    wDay: u16,
    wHour: u16,
    wMinute: u16,
    wSecond: u16,
    wMilliseconds: u16,
}

#[allow(non_snake_case)]
#[repr(C)]
struct TIME_ZONE_INFORMATION {
    Bias: i32,
    StandardName: [u16; 32],
    StandardDate: SYSTEMTIME,
    StandardBias: i32,
    DaylightName: [u16; 32],
    DaylightDate: SYSTEMTIME,
    DaylightBias: i32,
}

const TIME_ZONE_ID_UNKNOWN: u32 = 0;
const TIME_ZONE_ID_STANDARD: u32 = 1;
const TIME_ZONE_ID_DAYLIGHT: u32 = 2;
const TIME_ZONE_ID_INVALID: u32 = 0xFFFFFFFF;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetTimeZoneInformation(lpTimeZoneInformation: *mut TIME_ZONE_INFORMATION) -> u32;
}

fn get_active_timezone_offset() -> Result<f64, &'static str> {
    unsafe {
        let mut tz_info = MaybeUninit::<TIME_ZONE_INFORMATION>::zeroed();

        let result = GetTimeZoneInformation(tz_info.as_mut_ptr());

        if result == TIME_ZONE_ID_INVALID {
            return Err("Failed to query GetTimeZoneInformation");
        }

        let tz_info = tz_info.assume_init();

        // Determine the active bias based on whether DST is currently in effect
        let active_bias = match result {
            TIME_ZONE_ID_DAYLIGHT => tz_info.Bias + tz_info.DaylightBias,
            TIME_ZONE_ID_STANDARD | TIME_ZONE_ID_UNKNOWN => tz_info.Bias + tz_info.StandardBias,
            _ => tz_info.Bias,
        };

        // Windows Bias is in minutes and inverted (UTC = Local + Bias)
        // Negate it and divide by 60.0 to get the standard UTC offset in hours.
        Ok(-(active_bias as f64) / 60.0)
    }
}
