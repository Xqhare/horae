use std::fs::File;
use std::io::{Read as _, Seek as _, SeekFrom};

/// Detects the current local UTC offset by reading /etc/localtime.
#[must_use]
pub fn detect_local_offset() -> Option<f64> {
    let mut file = File::open("/etc/localtime").ok()?;
    parse_tzif(&mut file)
}

fn parse_tzif(file: &mut File) -> Option<f64> {
    let mut header = [0u8; 44];
    file.read_exact(&mut header).ok()?;

    if &header[0..4] != b"TZif" {
        return None;
    }

    let tzh_timecnt = i32::from_be_bytes(header[32..36].try_into().unwrap()) as usize;
    let mut transition_times = parse_transition_times(file, &mut header, tzh_timecnt)?;

    let mut type_indices = vec![0u8; tzh_timecnt];
    file.read_exact(&mut type_indices).ok()?;

    let mut type_idx = 0;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs() as i64;

    for t in transition_times.iter_mut().take(tzh_timecnt) {
        if *t > now {
            break;
        }
        type_idx += 1;
    }

    // Read ttinfo
    file.seek(SeekFrom::Current(i64::from(type_idx * 6))).ok()?;
    let mut ttinfo = [0u8; 6];
    file.read_exact(&mut ttinfo).ok()?;

    let utoff = i32::from_be_bytes(ttinfo[0..4].try_into().unwrap());
    Some(f64::from(utoff) / 3600.0)
}

fn parse_transition_times(
    file: &mut File,
    header: &mut [u8; 44],
    tzh_timecnt: usize,
) -> Option<Vec<i64>> {
    let version = header[4];
    let tzh_typecnt = i32::from_be_bytes(header[36..40].try_into().unwrap()) as usize;
    let tzh_charcnt = i32::from_be_bytes(header[40..44].try_into().unwrap()) as usize;

    // If version 2 or 3, skip version 1 data and read version 2 header
    if version == b'2' || version == b'3' {
        let skip = tzh_timecnt
            .saturating_mul(5)
            .saturating_add(tzh_typecnt.saturating_mul(6))
            .saturating_add(tzh_charcnt);
        // Also skip leap seconds (8 bytes each), and indicators (1 byte each)
        let tzh_ttisutcnt = i32::from_be_bytes(header[20..24].try_into().unwrap()) as usize;
        let tzh_ttisstdcnt = i32::from_be_bytes(header[24..28].try_into().unwrap()) as usize;
        let tzh_leapcnt = i32::from_be_bytes(header[28..32].try_into().unwrap()) as usize;

        let total_skip = skip + tzh_leapcnt * 8 + tzh_ttisutcnt + tzh_ttisstdcnt;
        file.seek(SeekFrom::Current(total_skip as i64)).ok()?;

        // Read version 2 header
        file.read_exact(header).ok()?;
        if &header[0..4] != b"TZif" {
            return None;
        }
        // Read 64-bit transitions
        let mut transition_times = vec![0i64; tzh_timecnt];
        for t in transition_times.iter_mut().take(tzh_timecnt) {
            let mut buf = [0u8; 8];
            file.read_exact(&mut buf).ok()?;
            *t = i64::from_be_bytes(buf);
        }
        Some(transition_times)
    } else {
        let mut transition_times = vec![0i64; tzh_timecnt];
        for t in transition_times.iter_mut().take(tzh_timecnt) {
            let mut buf = [0u8; 4];
            file.read_exact(&mut buf).ok()?;
            *t = i64::from(i32::from_be_bytes(buf));
        }
        Some(transition_times)
    }
}
