//! Lines in the log when Windows ends the session or the computer sleeps
//! (`domain::session`): the dock's window hears `WM_QUERYENDSESSION`,
//! `WM_ENDSESSION` and `WM_POWERBROADCAST`. An end of the session closes
//! the app (`tao` ends the process on `WM_ENDSESSION`), so the log keeps
//! why, and the processes started just before: who may have asked.

use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use windows::Win32::Foundation::{CloseHandle, FILETIME};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Threading::{
    GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
};

use crate::domain::session;

/// How far back a process counts as started just before.
const LATELY: i64 = 120;
/// The most names on the line.
const NAMES: usize = 12;

/// Whether the message `message` with `param` was not logged just before:
/// every dock (one a monitor) hears it, and the log says it once.
fn first(message: u32, param: usize) -> bool {
    static LAST: Mutex<Option<(u32, usize, Instant)>> = Mutex::new(None);
    let mut last = LAST.lock().unwrap_or_else(PoisonError::into_inner);
    let now = Instant::now();
    let repeated = last.is_some_and(|(seen, seen_param, at)| {
        seen == message && seen_param == param && now.duration_since(at) < Duration::from_secs(3)
    });
    *last = Some((message, param, now));
    !repeated
}

/// `WM_QUERYENDSESSION`: Windows asks whether the session may end. It
/// comes before the end, to every window, so this line is always written.
pub fn asked(lparam: isize) {
    if !first(0x11, lparam as usize) {
        return;
    }
    let lately = session::started_lately(&processes(), now(), LATELY, NAMES);
    log::warn!(
        "session: Windows asks to end the session: {}; started in the last {LATELY} s: {}",
        session::end_reason(lparam as u32),
        if lately.is_empty() {
            "none".to_owned()
        } else {
            lately.join(", ")
        }
    );
}

/// `WM_ENDSESSION`: the end goes on (`ending`) or was called off. The app
/// may be gone before this window hears it.
pub fn ended(ending: bool, lparam: isize) {
    if !first(0x16, lparam as usize ^ usize::from(ending)) {
        return;
    }
    if ending {
        log::warn!(
            "session: the session ends now ({}): the app closes",
            session::end_reason(lparam as u32)
        );
    } else {
        log::info!("session: the end of the session was called off");
    }
}

/// `WM_POWERBROADCAST`: sleep and wake, not the battery's status.
pub fn power(wparam: usize) {
    if let Some(event) = session::power_event(wparam as u32)
        && first(0x218, wparam)
    {
        log::info!("power: {event}");
    }
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs() as i64)
}

/// Every process with its name and start (Unix seconds); those whose start
/// cannot be read are left out.
fn processes() -> Vec<(String, i64)> {
    let mut found = Vec::new();
    let Ok(snapshot) = (unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }) else {
        return found;
    };
    let mut entry = PROCESSENTRY32W {
        dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    let mut more = unsafe { Process32FirstW(snapshot, &mut entry) }.is_ok();
    while more {
        let length = entry
            .szExeFile
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(entry.szExeFile.len());
        let name = String::from_utf16_lossy(&entry.szExeFile[..length]);
        if let Some(start) = started(entry.th32ProcessID) {
            found.push((name, start));
        }
        more = unsafe { Process32NextW(snapshot, &mut entry) }.is_ok();
    }
    let _ = unsafe { CloseHandle(snapshot) };
    found
}

/// When the process `pid` started, in Unix seconds.
fn started(pid: u32) -> Option<i64> {
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.ok()?;
    let (mut created, mut exited, mut kernel, mut user) = (
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
    );
    let read =
        unsafe { GetProcessTimes(process, &mut created, &mut exited, &mut kernel, &mut user) };
    let _ = unsafe { CloseHandle(process) };
    read.ok()?;
    // 100 ns ticks since 1601-01-01.
    let ticks = (u64::from(created.dwHighDateTime) << 32) | u64::from(created.dwLowDateTime);
    Some((ticks / 10_000_000) as i64 - 11_644_473_600)
}
