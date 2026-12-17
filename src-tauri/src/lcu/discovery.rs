use std::path::PathBuf;

/// Ask Windows for the executable path only. Never inspect arguments or memory.
#[cfg(windows)]
fn running() -> Vec<PathBuf> {
    use std::{ffi::OsString, os::windows::ffi::OsStringExt};
    use windows_sys::Win32::{
        Foundation::{CloseHandle, INVALID_HANDLE_VALUE},
        System::{Diagnostics::ToolHelp::*, Threading::*},
    };
    let mut result = vec![];
    // SAFETY: the snapshot and process handles are checked and closed in this
    // block. Both writable buffers remain allocated for each Win32 call.
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return result;
        }
        let mut entry = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut more = Process32FirstW(snapshot, &mut entry);
        while more != 0 {
            let size = entry
                .szExeFile
                .iter()
                .position(|x| *x == 0)
                .unwrap_or(entry.szExeFile.len());
            let name = String::from_utf16_lossy(&entry.szExeFile[..size]);
            if name.eq_ignore_ascii_case("LeagueClient.exe")
                || name.eq_ignore_ascii_case("LeagueClientUx.exe")
            {
                let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, entry.th32ProcessID);
                if !handle.is_null() {
                    let mut path = vec![0u16; 32768];
                    let mut len = path.len() as u32;
                    if QueryFullProcessImageNameW(
                        handle,
                        PROCESS_NAME_WIN32,
                        path.as_mut_ptr(),
                        &mut len,
                    ) != 0
                    {
                        let mut dir = PathBuf::from(OsString::from_wide(&path[..len as usize]));
                        dir.pop();
                        if !result.contains(&dir) {
                            result.push(dir)
                        }
                    }
                    CloseHandle(handle);
                }
            }
            more = Process32NextW(snapshot, &mut entry);
        }
        CloseHandle(snapshot);
    }
    result
}
#[cfg(not(windows))]
fn running() -> Vec<PathBuf> {
    vec![]
}

pub struct Discovery {
    pub running: bool,
    pub path: Option<PathBuf>,
}
pub fn discover(custom: &str) -> Discovery {
    let mut paths = running();
    let running = !paths.is_empty();
    if !custom.trim().is_empty() {
        let mut explicit = PathBuf::from(custom.trim().trim_matches('"'));
        if explicit
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"))
        {
            explicit.pop();
        }
        paths.insert(0, explicit);
    }
    if let Some(root) = std::env::var_os("ProgramData") {
        if let Ok(data) =
            std::fs::read(PathBuf::from(root).join("Riot Games/RiotClientInstalls.json"))
        {
            if let Ok(v) = serde_json::from_slice::<serde_json::Value>(&data) {
                if let Some(map) = v["associated_client"].as_object() {
                    paths.extend(map.keys().map(PathBuf::from))
                }
            }
        }
    }
    for key in ["ProgramFiles", "ProgramFiles(x86)"] {
        if let Some(p) = std::env::var_os(key) {
            paths.push(PathBuf::from(p).join("Riot Games/League of Legends"))
        }
    }
    for disk in 'C'..='Z' {
        paths.push(format!("{disk}:/Riot Games/League of Legends").into())
    }
    let mut first = None;
    for path in paths {
        if !path.is_absolute() || !path.join("LeagueClient.exe").is_file() {
            continue;
        }
        if path.join("lockfile").is_file() {
            return Discovery {
                running,
                path: Some(path),
            };
        }
        first.get_or_insert(path);
    }
    Discovery {
        running,
        path: first,
    }
}
