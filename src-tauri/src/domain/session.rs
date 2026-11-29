//! What the log says when Windows ends the session or the computer sleeps:
//! with the crash at the end gone, a session that ends closes the app
//! without a trace, so the log keeps why and who may have asked.

/// `ENDSESSION_CLOSEAPP`: the Restart Manager (an installer, an update)
/// closes the app.
pub const CLOSEAPP: u32 = 0x0000_0001;
/// `ENDSESSION_CRITICAL`: the end is forced.
pub const CRITICAL: u32 = 0x4000_0000;
/// `ENDSESSION_LOGOFF`: the user signs out.
pub const LOGOFF: u32 = 0x8000_0000;

/// Why the session ends, from the `lparam` of `WM_QUERYENDSESSION` or
/// `WM_ENDSESSION`.
pub fn end_reason(lparam: u32) -> String {
    let base = if lparam & CLOSEAPP != 0 {
        "an installer or update closes the app (Restart Manager)"
    } else if lparam & LOGOFF != 0 {
        "logoff"
    } else {
        "shutdown or restart"
    };
    if lparam & CRITICAL != 0 {
        format!("{base}, forced")
    } else {
        base.to_owned()
    }
}

/// The power event of `WM_POWERBROADCAST` (`wparam`) worth a line in the
/// log; `None` for the frequent ones (the battery's status).
pub fn power_event(wparam: u32) -> Option<&'static str> {
    match wparam {
        // PBT_APMSUSPEND
        0x4 => Some("the computer is going to sleep"),
        // PBT_APMRESUMESUSPEND
        0x7 => Some("the computer woke up (by the user)"),
        // PBT_APMRESUMEAUTOMATIC
        0x12 => Some("the computer woke up"),
        _ => None,
    }
}

/// The names of the processes started within `within` seconds before `now`
/// (`processes`: name and start, in seconds), newest first, each once, at
/// most `cap`: who may have asked the session to end.
pub fn started_lately(
    processes: &[(String, i64)],
    now: i64,
    within: i64,
    cap: usize,
) -> Vec<String> {
    let mut recent: Vec<&(String, i64)> = processes
        .iter()
        .filter(|(_, start)| *start <= now && now - *start <= within)
        .collect();
    recent.sort_by_key(|(_, start)| std::cmp::Reverse(*start));
    let mut names: Vec<String> = Vec::new();
    for (name, _) in recent {
        if names.len() == cap {
            break;
        }
        if !names.contains(name) {
            names.push(name.clone());
        }
    }
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reason_names_a_shutdown_a_logoff_or_an_installer() {
        assert_eq!(end_reason(0), "shutdown or restart");
        assert_eq!(end_reason(LOGOFF), "logoff");
        assert_eq!(
            end_reason(CLOSEAPP),
            "an installer or update closes the app (Restart Manager)"
        );
        assert_eq!(end_reason(LOGOFF | CRITICAL), "logoff, forced");
        assert_eq!(end_reason(CRITICAL), "shutdown or restart, forced");
    }

    #[test]
    fn only_sleep_and_wake_are_power_events_worth_logging() {
        assert_eq!(power_event(0x4), Some("the computer is going to sleep"));
        assert_eq!(power_event(0x7), Some("the computer woke up (by the user)"));
        assert_eq!(power_event(0x12), Some("the computer woke up"));
        // The battery's status changes often: not logged.
        assert_eq!(power_event(0xA), None);
    }

    #[test]
    fn the_processes_started_lately_come_newest_first_each_once() {
        let processes = vec![
            ("old.exe".to_owned(), 100),
            ("setup.exe".to_owned(), 950),
            ("msiexec.exe".to_owned(), 980),
            ("setup.exe".to_owned(), 990),
            ("svchost.exe".to_owned(), 999),
        ];
        assert_eq!(
            started_lately(&processes, 1000, 120, 10),
            ["svchost.exe", "setup.exe", "msiexec.exe"]
        );
        assert_eq!(
            started_lately(&processes, 1000, 120, 2),
            ["svchost.exe", "setup.exe"]
        );
        assert!(started_lately(&processes, 5000, 120, 10).is_empty());
    }
}
