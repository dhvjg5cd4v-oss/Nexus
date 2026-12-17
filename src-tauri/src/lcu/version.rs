// Only accept a build from a known field or a version-shaped value. Never
// display raw response data, and never infer a local version from a public CDN.
use serde_json::Value;
pub(super) fn parse(body: &str) -> Option<String> {
    let body = body.trim().trim_start_matches('\u{feff}').trim();
    let json = serde_json::from_str::<Value>(body).ok();
    let text = match &json {
        Some(Value::Object(map)) => ["gameVersion", "version", "game_version"]
            .iter()
            .find_map(|key| map.get(*key)?.as_str())?,
        Some(Value::String(s)) => s,
        None | Some(Value::Number(_)) => body,
        _ => return None,
    };
    let lower = text.trim().to_ascii_lowercase();
    let version = ["version ", "game version ", "releases/", "v"]
        .iter()
        .find_map(|prefix| lower.strip_prefix(prefix))
        .unwrap_or(&lower)
        .trim();
    let n = version
        .bytes()
        .take_while(|b| b.is_ascii_digit() || *b == b'.')
        .count();
    let (numbers, suffix) = version.split_at(n);
    if !suffix.is_empty() && !suffix.starts_with([' ', '+', '-', '_', '(']) {
        return None;
    }
    let fields = numbers
        .split('.')
        .map(str::parse::<u32>)
        .collect::<std::result::Result<Vec<_>, _>>()
        .ok()?;
    if !(2..=4).contains(&fields.len()) || fields[0] == 0 || numbers.len() > 48 {
        return None;
    }
    Some(numbers.to_owned())
}

#[cfg(windows)]
pub(super) fn installed(dir: &std::path::Path) -> Option<String> {
    use std::{os::windows::ffi::OsStrExt, ptr};
    use windows_sys::Win32::Storage::FileSystem::*;
    [
        "Game/League of Legends.exe",
        "LeagueClient.exe",
        "LeagueClientUx.exe",
    ]
    .iter()
    .find_map(|file| {
        let path: Vec<u16> = dir
            .join(file)
            .as_os_str()
            .encode_wide()
            .chain([0])
            .collect();
        // SAFETY: only read version resources, never load or execute the PE.
        // The query buffer is aligned and alive until the fixed structure is copied.
        unsafe {
            let size = GetFileVersionInfoSizeW(path.as_ptr(), ptr::null_mut());
            if size == 0 || size > 4 * 1024 * 1024 {
                return None;
            }
            let mut buf = vec![0u32; (size as usize).div_ceil(4)];
            if GetFileVersionInfoW(path.as_ptr(), 0, size, buf.as_mut_ptr().cast()) == 0 {
                return None;
            }
            let mut data = ptr::null_mut();
            let mut len = 0;
            if VerQueryValueW(
                buf.as_ptr().cast(),
                [92u16, 0].as_ptr(),
                &mut data,
                &mut len,
            ) == 0
                || data.is_null()
                || (len as usize) < std::mem::size_of::<VS_FIXEDFILEINFO>()
            {
                return None;
            }
            let info = data.cast::<VS_FIXEDFILEINFO>().read_unaligned();
            if info.dwSignature != 0xFEEF04BD {
                return None;
            }
            let (hi, lo) = (info.dwFileVersionMS, info.dwFileVersionLS);
            if hi >> 16 < 2 || lo == 0 {
                return None;
            }
            Some(format!(
                "{}.{}.{}.{}",
                hi >> 16,
                hi & 65535,
                lo >> 16,
                lo & 65535
            ))
        }
    })
}
#[cfg(not(windows))]
pub(super) fn installed(_: &std::path::Path) -> Option<String> {
    None
}

#[test]
fn known_formats_only() {
    for body in [
        r#"{"gameVersion":"16.24.123.45"}"#,
        r#""Version 16.24.123.45 (Dec 2026)""#,
        "v16.24.123.45",
        "16.24.123.45 [PUBLIC]",
    ] {
        assert_eq!(parse(body).as_deref(), Some("16.24.123.45"))
    }
    for body in [
        "",
        "0.0.0.0",
        "bad 123.4",
        "1.x",
        r#"{"error":"16.2"}"#,
        "16..2",
    ] {
        assert!(parse(body).is_none())
    }
}
