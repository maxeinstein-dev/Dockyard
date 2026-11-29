//! Guard tests: pin the IPC surface (capabilities) and the CSP so that any
//! widening shows up as a visible change to this file (ADR 0006, spec 0002
//! §2.3 item 1).
//!
//! Permissions are compared with set semantics plus an explicit length check:
//! order inside a capability has no meaning to Tauri, so reordering must not
//! fail, but an added, removed or duplicated entry must.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

/// Expected capabilities: (file name, identifier, windows, permissions).
/// Changing a capability requires changing this table.
const EXPECTED_CAPABILITIES: &[(&str, &str, &[&str], &[&str])] = &[
    (
        "panel.json",
        "panel",
        &["panel"],
        &[
            "core:event:allow-listen",
            "core:event:allow-unlisten",
            "allow-hide-panel",
            "allow-panel-ready",
            "allow-panel-mounted",
            "allow-get-settings",
            "allow-update-settings",
            "allow-list-widgets",
            "allow-add-widget",
            "allow-remove-widget",
            "allow-move-widget",
            "allow-update-widget",
            "allow-get-note",
            "allow-save-note",
            "allow-dismiss-storage-notice",
            // The tray panel lists the notification area and clicks its
            // icons (ADR 0009, Fase E); a click names an icon the list gave.
            "allow-list-tray",
            "allow-tray-click",
            // The panels of the system widgets read the processor, the
            // memory and the network (spec 0017 F1); nothing is sent.
            "allow-read-system-activity",
            // The Calendário's panel (spec 0017 F2a): the events the dock
            // read, and opening a meeting or an event's page in Google
            // Agenda, nothing else.
            "allow-calendar-events",
            "allow-open-calendar-link",
            // Ticking off a task the panel shows (F2a-3), and only one of
            // those.
            "allow-complete-calendar-task",
            // The Ciclo's panel (spec 0017 F2b): where the cycle is,
            // computed from the marks, which never reach the page.
            "allow-cycle-status",
            // A test of the Ciclo's neutral Windows notice (F2b-2).
            "allow-cycle-test-notice",
            // The Pomodoro's timer (F2c-2): read it, and start, pause,
            // skip or start over the widget it names.
            "allow-pomodoro-status",
            "allow-pomodoro-act",
            // The Tocando agora (F4): what plays now, and play or pause,
            // the previous and the next.
            "allow-media-status",
            "allow-media-control",
            // The Uso do Claude (F5): the last reading of the plan's
            // limits; the token never reaches the page.
            "allow-claude-usage",
            // "Ver o tour" in Sobre (spec 0019 G2).
            "allow-open-tour",
            // Sobre's updates (spec 0019 G3): what there is, looking now,
            // and Atualizar, which downloads, closes the app as Sair does
            // and runs the signed installer. Never the updater plugin's own
            // commands.
            "allow-update-status",
            "allow-check-for-update",
            "allow-install-update",
            // Opens the Claude Code's own sign-in in a terminal.
            "allow-claude-sign-in",
            // The Clima (F5): the last forecast of a city, and the search
            // for one by its name.
            "allow-weather-reading",
            "allow-weather-search",
            // Dragging a tray icon onto the dock keeps it there; the command
            // names an icon the list gave and a point on the screen.
            "allow-tray-to-dock",
            // The apps list in Configurações: the catalog to choose from,
            // and pin, unpin and reorder (spec 0006).
            "allow-list-apps",
            "allow-list-catalog",
            "allow-app-icon",
            "allow-pin-app",
            "allow-unpin-app",
            "allow-move-app",
            // The menu of a pinned program (spec 0006 §6) shows in the
            // panel: its Jump List, opening it, and showing its file. Each
            // names a pinned item; an entry is run by the key of the menu
            // last shown, never by a path.
            "allow-launch-app",
            "allow-app-menu",
            // A program's icon (spec 0024), from its menu.
            "allow-app-icon-options",
            "allow-set-app-icon",
            "allow-choose-app-icon-image",
            "allow-empty-recycle-bin",
            "allow-list-screenshots",
            "allow-open-screenshot",
            "allow-open-screenshots-folder",
            "allow-drag-screenshot",
            "allow-list-recent-files",
            "allow-open-recent-file",
            "allow-drag-recent-file",
            "allow-run-app-entry",
            "allow-reveal-app",
            "allow-list-open-apps",
            "allow-launch-open",
            "allow-close-app",
            "allow-close-open",
            "allow-pin-open",
            // "Mover para <espaço>" in a program's menu (spec 0013 C3): the
            // workspaces read, and its windows given to another.
            "allow-list-workspaces",
            "allow-move-app-windows",
            "allow-add-spacer-after-app",
            "allow-move-open-windows",
            "allow-list-icon-packs",
            "allow-icon-pack-preview",
            "allow-reload-icon-packs",
            "allow-open-icon-packs-folder",
            "allow-list-folder-skins",
            "allow-open-skins-folder",
            "log:allow-log",
        ],
    ),
    (
        "settings.json",
        "settings",
        &["settings"],
        &[
            "core:event:allow-listen",
            "core:event:allow-unlisten",
            // Esc closes the window, as it closes a panel.
            "core:window:allow-close",
            // The Configurações app (spec 0011 H1): the settings, the dock's
            // items and apps, the icon packs. No panel, menu or tray command.
            "allow-get-settings",
            "allow-update-settings",
            "allow-list-widgets",
            "allow-add-widget",
            "allow-remove-widget",
            "allow-move-widget",
            "allow-dismiss-storage-notice",
            "allow-list-apps",
            "allow-list-catalog",
            "allow-app-icon",
            "allow-pin-app",
            "allow-browse-app",
            "allow-unpin-app",
            "allow-move-app",
            "allow-list-icon-packs",
            "allow-icon-pack-preview",
            "allow-reload-icon-packs",
            "allow-open-icon-packs-folder",
            "allow-list-folder-skins",
            "allow-open-skins-folder",
            // Which tray icons the dock shows itself: the list to choose from.
            "allow-list-tray",
            // The launcher (spec 0012): whether its hotkey is held by another
            // program, forgetting what it opened, and a new hotkey, tried
            // before it is saved (with the current one let go meanwhile).
            "allow-launcher-status",
            "allow-clear-launcher-history",
            "allow-set-launcher-hotkey",
            "allow-capture-launcher-hotkey",
            // The dock's hotkey (M14), which takes the keyboard to it: captured
            // and saved the same way.
            "allow-set-dock-hotkey",
            "allow-capture-dock-hotkey",
            // The workspaces (spec 0013): Configurações reads them and makes,
            // renames, recolors, moves and deletes them. Their programs and
            // widgets go through the apps and widgets commands above.
            "allow-list-workspaces",
            "allow-create-workspace",
            "allow-duplicate-workspace",
            "allow-rename-workspace",
            "allow-recolor-workspace",
            "allow-move-workspace",
            "allow-delete-workspace",
            // The monitors (spec 0030): each one's workspace and hold.
            "allow-list-monitors",
            "allow-set-monitor-workspace",
            "allow-set-monitor-fixed",
            // Its spacers (spec 0022): removed and moved in Itens do dock.
            "allow-remove-spacer",
            "allow-move-spacer",
            // Its stacks (spec 0023): moved and undone in Itens do dock.
            "allow-move-stack",
            "allow-dissolve-stack",
            // A widget shown in another workspace too (spec 0013 C3).
            "allow-share-widget",
            // Configurações › Contas (spec 0017 F2a, ADR 0012): the OAuth
            // client, connecting and disconnecting Google accounts and
            // their calendars. Never the panel or the dock.
            "allow-google-status",
            "allow-set-google-client",
            "allow-connect-google-account",
            "allow-cancel-google-sign-in",
            "allow-google-calendars",
            "allow-disconnect-google-account",
            // "Ver o tour" in Sobre (spec 0019 G2).
            "allow-open-tour",
            // Sobre's updates (spec 0019 G3): what there is, looking now,
            // and Atualizar, which downloads, closes the app as Sair does
            // and runs the signed installer. Never the updater plugin's own
            // commands.
            "allow-update-status",
            "allow-check-for-update",
            "allow-install-update",
            // Exporting and importing the dock (spec 0026): Rust shows the
            // dialogs and reads and writes the files.
            "allow-export-copy",
            "allow-choose-import",
            "allow-confirm-import",
            "allow-cancel-import",
            "log:allow-log",
        ],
    ),
    (
        "e2e.json",
        "e2e",
        // The hidden window of the test build only (`tauri.e2e.conf.json`);
        // the released app never makes a window with this label.
        &["e2e"],
        &[
            "allow-e2e-dock-view",
            "allow-e2e-press-dock",
            "allow-e2e-dock-panic",
            "allow-e2e-launcher-view",
            "allow-e2e-launcher-toggle",
            "allow-e2e-launcher-type",
            "allow-e2e-launcher-key",
            "allow-e2e-memory",
        ],
    ),
    (
        "tour.json",
        "tour",
        &["tour"],
        &[
            "core:event:allow-listen",
            "core:event:allow-unlisten",
            // The theme and the language, and the hotkey the tour names.
            "allow-get-settings",
            // Its last step: close, and open Configurações if asked.
            "allow-finish-tour",
            "log:allow-log",
        ],
    ),
];

/// Top-level keys a capability file may have. Anything else (`remote`,
/// `platforms`, `webviews`, `local`...) changes the scope of the capability.
const ALLOWED_CAPABILITY_KEYS: &[&str] = &[
    "$schema",
    "identifier",
    "description",
    "windows",
    "permissions",
];

fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read_json(path: &Path) -> Value {
    let text =
        fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    serde_json::from_str(&text)
        .unwrap_or_else(|e| panic!("{} is not valid JSON: {e}", path.display()))
}

fn string_list(value: &Value, file: &str, key: &str) -> Vec<String> {
    let array = value
        .get(key)
        .and_then(Value::as_array)
        .unwrap_or_else(|| panic!("{file}: `{key}` must be an array"));
    array
        .iter()
        .map(|item| {
            item.as_str()
                .unwrap_or_else(|| {
                    panic!("{file}: every entry of `{key}` must be a string, found {item}")
                })
                .to_owned()
        })
        .collect()
}

fn as_set<S: AsRef<str>>(items: &[S]) -> BTreeSet<String> {
    items.iter().map(|s| s.as_ref().to_owned()).collect()
}

/// Whether `c` can be part of an identifier (so an `r` after it is not the
/// start of a raw string).
fn is_ident_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// `source` without its `//` and `/* */` comments (nested ones included),
/// so the guards that look for a call in the code are not satisfied by a
/// commented-out one. String, raw string and character literals are copied
/// as they are: the `//` of `"https://..."` is not a comment. A block comment
/// becomes a space, so the tokens around it stay apart.
fn strip_comments(source: &str) -> String {
    let chars: Vec<char> = source.chars().collect();
    let at = |i: usize| chars.get(i).copied();
    let mut out = String::with_capacity(source.len());
    let mut i = 0;
    while let Some(c) = at(i) {
        match (c, at(i + 1)) {
            ('/', Some('/')) => {
                while at(i).is_some_and(|c| c != '\n') {
                    i += 1;
                }
            }
            ('/', Some('*')) => {
                let mut depth = 0usize;
                while let Some(c) = at(i) {
                    if c == '/' && at(i + 1) == Some('*') {
                        depth += 1;
                        i += 2;
                    } else if c == '*' && at(i + 1) == Some('/') {
                        depth -= 1;
                        i += 2;
                        if depth == 0 {
                            break;
                        }
                    } else {
                        i += 1;
                    }
                }
                out.push(' ');
            }
            ('"', _) => {
                out.push('"');
                i += 1;
                while let Some(c) = at(i) {
                    out.push(c);
                    i += 1;
                    if c == '\\' {
                        if let Some(escaped) = at(i) {
                            out.push(escaped);
                            i += 1;
                        }
                    } else if c == '"' {
                        break;
                    }
                }
            }
            ('r', Some('"' | '#'))
                if i == 0 || !is_ident_char(chars[i - 1]) || chars[i - 1] == 'b' =>
            {
                let hashes = chars[i + 1..].iter().take_while(|&&c| c == '#').count();
                if at(i + 1 + hashes) != Some('"') {
                    // `r#ident`, a raw identifier.
                    out.push(c);
                    i += 1;
                    continue;
                }
                let start = i;
                i += hashes + 2;
                while let Some(c) = at(i) {
                    i += 1;
                    if c == '"' && chars[i..].iter().take_while(|&&c| c == '#').count() >= hashes {
                        i += hashes;
                        break;
                    }
                }
                out.extend(&chars[start..i.min(chars.len())]);
            }
            ('\'', Some('\\')) => {
                // An escaped character literal: `'\''`, `'\n'`, `'\u{..}'`.
                let start = i;
                i += 3;
                while at(i).is_some_and(|c| c != '\'') {
                    i += 1;
                }
                i += 1;
                out.extend(&chars[start..i.min(chars.len())]);
            }
            ('\'', Some(_)) if at(i + 2) == Some('\'') => {
                // A plain character literal, such as `'"'`.
                out.extend(&chars[i..i + 3]);
                i += 3;
            }
            _ => {
                // Code, or the `'` of a lifetime.
                out.push(c);
                i += 1;
            }
        }
    }
    out
}

/// The Rust source at `relative` (from the crate root), without comments.
fn rust_code(relative: &str) -> String {
    let path = manifest_dir().join(relative);
    let source =
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    strip_comments(&source)
}

#[test]
fn strip_comments_keeps_code_and_literals() {
    let source = r##"let a = 1; // gone::setup(app);
/* gone /* nested */ still gone */call(b);
let url = "https://x/*y*/"; let q = '"'; let s = '\''; fn f<'a>(x: &'a str) {}
let raw = r#"// kept"#; /// doc gone
"##;
    let expected = "let a = 1; \n call(b);
let url = \"https://x/*y*/\"; let q = '\"'; let s = '\\''; fn f<'a>(x: &'a str) {}
let raw = r#\"// kept\"#; \n";
    assert_eq!(strip_comments(source), expected);
}

#[test]
fn capability_files_are_exactly_the_expected_ones() {
    let dir = manifest_dir().join("capabilities");
    let found: BTreeSet<String> = fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("cannot list {}: {e}", dir.display()))
        .map(|entry| {
            entry
                .expect("cannot read directory entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    let expected: BTreeSet<String> = EXPECTED_CAPABILITIES
        .iter()
        .map(|(file, ..)| (*file).to_owned())
        .collect();

    let unexpected: Vec<_> = found.difference(&expected).collect();
    let missing: Vec<_> = expected.difference(&found).collect();
    assert!(
        unexpected.is_empty() && missing.is_empty(),
        "capabilities/ must contain exactly {expected:?}; unexpected files: {unexpected:?}, missing files: {missing:?}"
    );
}

#[test]
fn capability_contents_are_pinned() {
    let dir = manifest_dir().join("capabilities");
    for (file, identifier, windows, permissions) in EXPECTED_CAPABILITIES {
        let json = read_json(&dir.join(file));
        let object = json
            .as_object()
            .unwrap_or_else(|| panic!("{file}: top level must be a JSON object"));

        for key in object.keys() {
            assert!(
                ALLOWED_CAPABILITY_KEYS.contains(&key.as_str()),
                "{file}: unexpected top-level key `{key}` (allowed: {ALLOWED_CAPABILITY_KEYS:?})"
            );
        }

        assert_eq!(
            json.get("identifier").and_then(Value::as_str),
            Some(*identifier),
            "{file}: `identifier` must be {identifier:?}"
        );

        let actual_windows = string_list(&json, file, "windows");
        assert_eq!(
            actual_windows,
            windows.to_vec(),
            "{file}: `windows` must be exactly {windows:?}"
        );

        let actual = string_list(&json, file, "permissions");
        let actual_set = as_set(&actual);
        let expected_set = as_set(permissions);
        let unexpected: Vec<_> = actual_set.difference(&expected_set).collect();
        let missing: Vec<_> = expected_set.difference(&actual_set).collect();
        assert!(
            unexpected.is_empty() && missing.is_empty(),
            "{file}: permissions changed; unexpected: {unexpected:?}, missing: {missing:?}. \
             Update EXPECTED_CAPABILITIES in tests/guards.rs only if the change is intended (ADR 0006)."
        );
        assert_eq!(
            actual.len(),
            permissions.len(),
            "{file}: `permissions` has duplicate entries: {actual:?}"
        );
    }
}

#[test]
fn no_blanket_default_permissions() {
    let dir = manifest_dir().join("capabilities");
    let entries =
        fs::read_dir(&dir).unwrap_or_else(|e| panic!("cannot list {}: {e}", dir.display()));
    for entry in entries {
        let path = entry.expect("cannot read directory entry").path();
        let file = path.file_name().unwrap().to_string_lossy().into_owned();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue; // non-JSON files are rejected by the file-set guard
        }
        let json = read_json(&path);
        for permission in string_list(&json, &file, "permissions") {
            assert!(
                permission != "core:default" && !permission.ends_with(":default"),
                "{file}: blanket default permission `{permission}` is banned (ADR 0006); grant the specific permission instead"
            );
        }
    }
}

fn check_csp(key: &str, value: Option<&Value>) {
    let csp = value.and_then(Value::as_str).unwrap_or_else(|| {
        panic!("tauri.conf.json: `app.security.{key}` must be a non-null string, found {value:?}")
    });

    for banned in ["unsafe-eval", "unsafe-inline"] {
        assert!(
            !csp.contains(banned),
            "tauri.conf.json: `app.security.{key}` must not contain `{banned}`: {csp}"
        );
    }

    for directive in csp.split(';') {
        for source in directive.split_whitespace().skip(1) {
            assert!(
                !source.contains('*'),
                "tauri.conf.json: `app.security.{key}` has wildcard source `{source}` in `{}`",
                directive.trim()
            );
        }
    }

    let has_default_self = csp.split(';').any(|directive| {
        let mut parts = directive.split_whitespace();
        parts.next() == Some("default-src") && parts.any(|source| source == "'self'")
    });
    assert!(
        has_default_self,
        "tauri.conf.json: `app.security.{key}` must include `default-src 'self'`: {csp}"
    );
}

#[test]
fn csp_is_strict() {
    let conf = read_json(&manifest_dir().join("tauri.conf.json"));
    let security = conf
        .pointer("/app/security")
        .unwrap_or_else(|| panic!("tauri.conf.json: `app.security` is missing"));

    check_csp("csp", security.get("csp"));
    if let Some(dev) = security.get("devCsp") {
        check_csp("devCsp", Some(dev));
    }
}

#[test]
fn no_inline_capabilities_in_config() {
    let conf = read_json(&manifest_dir().join("tauri.conf.json"));
    assert!(
        conf.pointer("/app/security/capabilities").is_none(),
        "tauri.conf.json: `app.security.capabilities` must not be set; capabilities live only in capabilities/*.json"
    );
}

#[test]
fn log_plugin_cannot_fail_startup() {
    // The plugin is registered for its `log` command only; the logger, which
    // opens the log file and can fail, is attached in `logging::setup` with a
    // fallback (ADR 0007). Building the plugin with its logger again would let
    // a locked log file abort the app.
    let source = rust_code("src/logging.rs");
    let body = source
        .split("pub fn plugin")
        .nth(1)
        .and_then(|rest| {
            rest.split(
                "
}
",
            )
            .next()
        })
        .unwrap_or_else(|| panic!("src/logging.rs: `pub fn plugin` not found"));
    assert!(
        body.contains(".skip_logger()"),
        "src/logging.rs: `logging::plugin` must build the log plugin with `.skip_logger()`; the logger is attached in `logging::setup`"
    );
}

#[test]
fn logger_settings_and_widgets_start_before_the_windows() {
    // Tauri creates the windows of tauri.conf.json before the app's `setup`
    // runs, but initializes plugins earlier, in `Builder::build`. Loading the
    // settings (or attaching the logger) in `setup` let the dock call
    // `get_settings` before the state existed, so it never got its theme; the
    // widget database has the same need for `list_widgets`.
    // Without comments: a commented-out call must not count.
    let source = rust_code("src/lib.rs");
    let app_setup = source
        .split(".setup(|app|")
        .nth(1)
        .and_then(|rest| rest.split(".invoke_handler(").next())
        .unwrap_or_else(|| panic!("src/lib.rs: the app's `.setup(|app| ...)` was not found"));
    // In this order: the logger first, so the others can log; the settings
    // before the widgets, so a broken database never keeps them from loading.
    let calls = [
        "logging::setup",
        "commands::settings::setup",
        "commands::widgets::setup",
    ];
    for call in calls {
        assert!(
            !app_setup.contains(call),
            "src/lib.rs: `{call}` must run in the `startup` plugin, not in the app's `setup` (the windows already exist there)"
        );
    }
    let startup = source
        .split("fn startup()")
        .nth(1)
        .and_then(|rest| rest.split(".build()").next())
        .unwrap_or_else(|| panic!("src/lib.rs: `fn startup()` was not found"));
    let positions: Vec<usize> = calls
        .iter()
        .map(|call| {
            startup
                .find(call)
                .unwrap_or_else(|| panic!("src/lib.rs: `startup` must call `{call}`"))
        })
        .collect();
    assert!(
        positions.is_sorted(),
        "src/lib.rs: `startup` must call {calls:?} in this order"
    );
    assert!(
        source.contains(".plugin(startup())"),
        "src/lib.rs: the `startup` plugin, which attaches the logger, loads the settings and opens the widget database, must be registered"
    );
}

/// The `{ ... }` block that follows the first `marker` of `code` not
/// followed by an identifier character (`RunEvent::Exit`, not
/// `RunEvent::ExitRequested`), without its braces.
fn block_after<'a>(code: &'a str, marker: &str, file: &str) -> &'a str {
    let start = code
        .match_indices(marker)
        .map(|(index, _)| index + marker.len())
        .find(|&end| !code[end..].starts_with(is_ident_char))
        .unwrap_or_else(|| panic!("{file}: `{marker}` not found"));
    let rest = &code[start..];
    let open = rest
        .find('{')
        .unwrap_or_else(|| panic!("{file}: no block after `{marker}`"));
    let mut depth = 0usize;
    for (index, c) in rest[open..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return &rest[open + 1..open + index];
                }
            }
            _ => {}
        }
    }
    panic!("{file}: the block after `{marker}` is not closed");
}

#[test]
fn exit_checkpoints_the_widget_database() {
    // The process ends without closing the widget database: without the
    // checkpoint on the way out, the last changes stay only in the `-wal`
    // (spec 0003 §2.4). The way out is `release_on_exit`, which
    // `RunEvent::Exit` and the updater's installer (spec 0019 G3) both run.
    // Without comments: a commented-out call must not count.
    let source = rust_code("src/lib.rs");
    let exit = block_after(&source, "RunEvent::Exit", "src/lib.rs");
    assert!(
        exit.contains("release_on_exit(app)"),
        "src/lib.rs: `RunEvent::Exit` must call `release_on_exit(app)`"
    );
    let release = block_after(&source, "fn release_on_exit", "src/lib.rs");
    let checkpoint = release.find(".checkpoint()").unwrap_or_else(|| {
        panic!("src/lib.rs: `release_on_exit` must call `.checkpoint()` on the widget storage")
    });
    assert!(
        release[..checkpoint].contains("persistence::database::Storage"),
        "src/lib.rs: the `.checkpoint()` of `release_on_exit` must be the widget storage's (`persistence::database::Storage`)"
    );
    for call in ["taskbar::release()", "native_dock::shutdown()"] {
        assert!(
            release.contains(call),
            "src/lib.rs: `release_on_exit` must call `{call}`"
        );
    }
}

/// What draws with Direct2D and keeps it in the main thread's storage
/// (`thread_local!`) must let go of it in `release_on_exit`. Left there, it
/// is dropped inside `ExitProcess`, after Windows has ended the other
/// threads, and Direct2D crashes the process: DXGI refuses the call (the
/// dock, before `1b8f34c`) or WARP, the software rasterizer, raises
/// `STATUS_INVALID_PARAMETER` (the previews and the Agenda's card, at every
/// shutdown, logoff or installer that closed the app). A module is a folder
/// of `src/windows` or a file directly in it.
#[test]
fn what_draws_with_direct2d_lets_go_of_it_on_exit() {
    let windows = manifest_dir().join("src/windows");
    let mut files = Vec::new();
    rust_files(&windows, &mut files);
    // Module name → (draws with Direct2D, keeps a thread_local).
    let mut modules: std::collections::BTreeMap<String, (bool, bool)> = Default::default();
    for file in &files {
        let inside = file.trim_start_matches("src/windows/");
        let module = inside
            .split_once('/')
            .map_or_else(|| inside.trim_end_matches(".rs"), |(folder, _)| folder);
        let code = rust_code(file);
        let entry = modules.entry(module.to_owned()).or_default();
        entry.0 |=
            code.contains("CreateHwndRenderTarget(") || code.contains("CreateDCRenderTarget(");
        entry.1 |= code.contains("thread_local!");
    }
    let drawing: Vec<&String> = modules
        .iter()
        .filter(|(_, (draws, keeps))| *draws && *keeps)
        .map(|(module, _)| module)
        .collect();
    assert!(
        drawing.len() >= 5,
        "found only {drawing:?} drawing with Direct2D from a thread_local"
    );
    let source = rust_code("src/lib.rs");
    let release = block_after(&source, "fn release_on_exit", "src/lib.rs");
    let missing: Vec<String> = drawing
        .iter()
        .map(|module| format!("windows::{module}::shutdown()"))
        .filter(|call| !release.contains(call.as_str()))
        .collect();
    assert!(
        missing.is_empty(),
        "src/lib.rs: `release_on_exit` must let go of Direct2D before the process ends: \
         it must call {missing:?}"
    );
}

#[test]
fn the_updater_installs_only_after_the_app_lets_go() {
    // On Windows the updater's `install` ends the process without
    // `RunEvent::Exit`: its `on_before_exit` must give the taskbar back and
    // stop the dock first (spec 0019 G3), and the install must run on the
    // main thread, where the docks live.
    let source = rust_code("src/windows/update.rs");
    let hook = block_after(&source, ".on_before_exit(move ||", "src/windows/update.rs");
    assert!(
        hook.contains("crate::release_on_exit(&handle)"),
        "src/windows/update.rs: the updater must run `release_on_exit` before the installer"
    );
    assert_eq!(
        source.matches("updater_builder()").count(),
        1,
        "src/windows/update.rs: every updater must be built in `find`, with the `on_before_exit`"
    );
    let main_thread = source
        .split("run_on_main_thread(")
        .nth(1)
        .unwrap_or_else(|| {
            panic!("src/windows/update.rs: the install must run on the main thread")
        });
    assert!(
        main_thread.contains(".install(bytes)"),
        "src/windows/update.rs: `install` must be called inside `run_on_main_thread`"
    );
}

/// The comma-separated items between `open` and the next `]` of `code`,
/// which must appear exactly once.
fn bracket_items<'a>(code: &'a str, open: &str, file: &str) -> Vec<&'a str> {
    let found = code.matches(open).count();
    assert_eq!(
        found, 1,
        "{file}: expected exactly one `{open}`, found {found}"
    );
    nth_bracket_items(code, open, 1, file)
}

/// The comma-separated items between the `nth` `open` of `code` (from 1) and
/// the next `]`.
fn nth_bracket_items<'a>(code: &'a str, open: &str, nth: usize, file: &str) -> Vec<&'a str> {
    code.split(open)
        .nth(nth)
        .and_then(|rest| rest.split(']').next())
        .unwrap_or_else(|| panic!("{file}: `{open}` is not closed by `]`"))
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .collect()
}

#[test]
fn every_declared_command_is_registered_and_vice_versa() {
    // `build.rs` declares the commands that get an `allow-<command>`
    // permission; `generate_handler!` in `lib.rs` is what the app answers.
    // A command only on the first list has a permission and no handler; one
    // only on the second has a handler no capability can grant, so it fails
    // at runtime instead of here.
    let manifest = rust_code("build.rs");
    let declared: Vec<&str> = bracket_items(&manifest, ".commands(&[", "build.rs")
        .into_iter()
        .map(|item| {
            item.strip_prefix('"')
                .and_then(|item| item.strip_suffix('"'))
                .unwrap_or_else(|| {
                    panic!("build.rs: every command in `AppManifest::commands` must be a string literal, found `{item}`")
                })
        })
        .collect();
    // `lib.rs` has two lists: the app's, and the test build's, which adds the
    // E2E suite's commands (`src/e2e.rs`) and nothing else.
    let lib = rust_code("src/lib.rs");
    let found = lib.matches("generate_handler![").count();
    assert_eq!(
        found, 2,
        "src/lib.rs: expected the app's and the test build's `generate_handler!`, found {found}"
    );
    let names = |nth: usize| -> Vec<&str> {
        nth_bracket_items(&lib, "generate_handler![", nth, "src/lib.rs")
            .into_iter()
            .map(|path| path.rsplit("::").next().unwrap_or(path).trim())
            .collect()
    };
    let (app_only, registered) = (names(1), names(2));
    let added: Vec<_> = as_set(&registered)
        .difference(&as_set(&app_only))
        .cloned()
        .collect();
    assert_eq!(
        added,
        [
            "e2e_dock_panic",
            "e2e_dock_view",
            "e2e_launcher_key",
            "e2e_launcher_toggle",
            "e2e_launcher_type",
            "e2e_launcher_view",
            "e2e_memory",
            "e2e_press_dock",
        ]
        .map(String::from),
        "src/lib.rs: the test build's commands must be the app's plus the E2E suite's"
    );
    assert!(
        as_set(&app_only).is_subset(&as_set(&registered)),
        "src/lib.rs: the test build must answer every command of the app"
    );

    let declared_set = as_set(&declared);
    let registered_set = as_set(&registered);
    let only_declared: Vec<_> = declared_set.difference(&registered_set).collect();
    let only_registered: Vec<_> = registered_set.difference(&declared_set).collect();
    assert!(
        only_declared.is_empty() && only_registered.is_empty(),
        "the commands of `AppManifest` (build.rs) and `generate_handler!` (src/lib.rs) differ; \
         only in build.rs: {only_declared:?}, only in lib.rs: {only_registered:?}"
    );
    assert_eq!(
        declared.len(),
        declared_set.len(),
        "build.rs: `AppManifest::commands` has duplicate entries: {declared:?}"
    );
    assert_eq!(
        registered.len(),
        registered_set.len(),
        "src/lib.rs: `generate_handler!` has duplicate entries: {registered:?}"
    );
}

/// The Tauri config files Tauri can read from the crate root. Any other one
/// (`tauri.windows.conf.json`, `Tauri.toml`...) is merged into every build of
/// that platform, past the CSP and capability guards above.
const EXPECTED_TAURI_CONFIGS: &[&str] = &["tauri.conf.json", "tauri.e2e.conf.json"];

#[test]
fn tauri_config_files_are_exactly_the_expected_ones() {
    let dir = manifest_dir();
    let found: BTreeSet<String> = fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("cannot list {}: {e}", dir.display()))
        .map(|entry| {
            entry
                .expect("cannot read directory entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .filter(|name| {
            let lower = name.to_lowercase();
            lower.starts_with("tauri")
                && [".json", ".json5", ".toml"]
                    .iter()
                    .any(|ext| lower.ends_with(ext))
        })
        .collect();
    assert_eq!(
        found,
        as_set(EXPECTED_TAURI_CONFIGS),
        "src-tauri/ must hold exactly these Tauri config files"
    );
}

#[test]
fn e2e_config_only_renames_the_app() {
    // `pnpm test:e2e:build` merges this file over tauri.conf.json. It may
    // only give the test build its own identifier and binary name, and the
    // hidden window the suite drives the native dock through (spec 0011 H3):
    // a CSP, a capability or another window here would make the tested app
    // differ from the released one without tripping any other guard.
    let file = "tauri.e2e.conf.json";
    let json = read_json(&manifest_dir().join(file));
    let object = json
        .as_object()
        .unwrap_or_else(|| panic!("{file}: top level must be a JSON object"));
    let keys: BTreeSet<String> = object.keys().cloned().collect();
    assert_eq!(
        keys,
        as_set(&["$schema", "identifier", "mainBinaryName", "app"]),
        "{file}: must set exactly `$schema`, `identifier`, `mainBinaryName` and `app`"
    );
    assert_eq!(
        json["app"],
        serde_json::json!({
            "windows": [{
                "label": "e2e",
                "url": "e2e.html",
                "visible": false,
                "skipTaskbar": true,
                "additionalBrowserArgs": "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --process-per-site --in-process-gpu --disable-component-update"
            }]
        }),
        "{file}: `app` may only add the hidden `e2e` window"
    );

    let base = read_json(&manifest_dir().join("tauri.conf.json"));
    let base_identifier = base
        .get("identifier")
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("tauri.conf.json: `identifier` must be a string"));
    let identifier = json.get("identifier").and_then(Value::as_str);
    assert_eq!(
        identifier,
        Some(format!("{base_identifier}.e2e").as_str()),
        "{file}: `identifier` must be the app's own followed by `.e2e` (src/e2e.rs refuses any other)"
    );
    let binary = json.get("mainBinaryName").and_then(Value::as_str);
    assert!(
        binary.is_some_and(|name| !name.is_empty()),
        "{file}: `mainBinaryName` must be a non-empty string, found {binary:?}"
    );
}

#[test]
fn the_app_builder_registers_its_state_through_with_state() {
    // `tests/managed_state.rs` proves `with_state` manages the state before
    // any setup; this keeps `run` from skipping it, and keeps the state from
    // being managed anywhere else (after the plugins that read it).
    let source = rust_code("src/lib.rs");
    let run = source
        .split("pub fn run()")
        .nth(1)
        .unwrap_or_else(|| panic!("src/lib.rs: `pub fn run()` was not found"));
    assert!(
        run.contains("with_state(builder)"),
        "src/lib.rs: `run` must register the state with `with_state(builder)`"
    );
    assert!(
        !run.contains(".manage("),
        "src/lib.rs: `run` must not `.manage(...)` by itself; add it to `with_state`"
    );
    let with_state = block_after(&source, "fn with_state", "src/lib.rs");
    assert!(
        with_state.contains("PanelState"),
        "src/lib.rs: `with_state` must manage the PanelState state"
    );
}

/// Every `.rs` file under `dir`, relative to the crate root.
fn rust_files(dir: &Path, found: &mut Vec<String>) {
    let entries =
        fs::read_dir(dir).unwrap_or_else(|e| panic!("cannot list {}: {e}", dir.display()));
    for entry in entries {
        let path = entry.expect("cannot read directory entry").path();
        if path.is_dir() {
            rust_files(&path, found);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            let relative = path.strip_prefix(manifest_dir()).unwrap_or(&path);
            found.push(relative.to_string_lossy().replace('\\', "/"));
        }
    }
}

/// A panic cannot leave a function Windows calls (`extern "system"`): the
/// process aborts there, whatever `panic` the profile says, and the dock,
/// the tray and the taskbar's band go with it (M4). So every such function
/// runs its body through `panics::window_message`, which catches the panic
/// and answers the call as Windows would.
#[test]
fn every_function_windows_calls_catches_panics() {
    let mut files = Vec::new();
    rust_files(&manifest_dir().join("src"), &mut files);
    let marker = "extern \"system\" fn ";
    let mut checked = 0;
    let mut missing = Vec::new();
    for file in &files {
        let code = rust_code(file);
        for (index, _) in code.match_indices(marker) {
            let rest = &code[index + marker.len()..];
            // `extern "system" fn(` is a type (a pointer), not a function.
            let Some(name) = rest.split('(').next().filter(|name| {
                !name.is_empty() && name.chars().all(|c| c == '_' || c.is_alphanumeric())
            }) else {
                continue;
            };
            let body = block_after(rest, name, file);
            checked += 1;
            if !body.contains("window_message(") {
                missing.push(format!("{file}: {name}"));
            }
        }
    }
    assert!(
        checked >= 15,
        "found only {checked} functions Windows calls"
    );
    assert!(
        missing.is_empty(),
        "these functions Windows calls must run their body through \
         `panics::window_message`: {missing:?}"
    );
}

/// The methods of our COM objects (`#[implement]`: the screen reader's view
/// of the dock and the menus, the drop target, the badges' events) are
/// called by Windows through `extern "system"` shims the `windows` crate
/// makes, which do not catch a panic either. So every method of an
/// `impl …_Impl for …_Impl` block runs its body through `panics::com_call`.
#[test]
fn every_method_of_our_com_objects_catches_panics() {
    let mut files = Vec::new();
    rust_files(&manifest_dir().join("src"), &mut files);
    let mut checked = 0;
    let mut missing = Vec::new();
    for file in &files {
        let code = rust_code(file);
        for (index, _) in code.match_indices("impl ") {
            let header = code[index..].split('{').next().unwrap_or_default();
            let is_com = header
                .split_whitespace()
                .nth(1)
                .is_some_and(|name| name.ends_with("_Impl"))
                && header.trim_end().ends_with("_Impl")
                && header.contains(" for ");
            if !is_com {
                continue;
            }
            let block = block_after(&code[index..], "impl", file);
            for (at, _) in block.match_indices("fn ") {
                // Only the block's own methods (outside every brace of it),
                // not a function inside one.
                let depth = block[..at].matches('{').count() - block[..at].matches('}').count();
                if depth != 0 || block[..at].ends_with(is_ident_char) {
                    continue;
                }
                let rest = &block[at + "fn ".len()..];
                let Some(name) = rest.split('(').next().filter(|name| {
                    !name.is_empty() && name.chars().all(|c| c == '_' || c.is_alphanumeric())
                }) else {
                    continue;
                };
                checked += 1;
                if !block_after(rest, name, file).contains("com_call(") {
                    missing.push(format!("{file}: {name}"));
                }
            }
        }
    }
    assert!(checked >= 80, "found only {checked} methods of COM objects");
    assert!(
        missing.is_empty(),
        "these methods Windows calls must run their body through \
         `panics::com_call`: {missing:?}"
    );
}

/// The text of the call whose `(` is at `open` in `code`, parentheses
/// included.
fn call_at<'a>(code: &'a str, open: usize, file: &str) -> &'a str {
    let mut depth = 0usize;
    for (index, c) in code[open..].char_indices() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return &code[open..=open + index];
                }
            }
            _ => {}
        }
    }
    panic!("{file}: a call is not closed");
}

/// Tauri runs the callbacks the app gives it (a page loaded, a window's
/// event, the tray icon, an event between windows, the app's own) inside
/// its window procedure, catches a panic there and raises it again on the
/// main thread, which ends the app. So each runs its body through
/// `panics::window_message`. Not `setup`: a panic while the app starts
/// means it can not run, and ending is right.
#[test]
fn every_callback_tauri_runs_catches_panics() {
    let mut files = Vec::new();
    rust_files(&manifest_dir().join("src"), &mut files);
    let markers = [
        ".on_page_load(",
        ".on_window_event(",
        ".on_tray_icon_event(",
        ".on_menu_event(",
        ".listen(",
        ".listen_any(",
        ".run(|",
    ];
    let mut checked = 0;
    let mut missing = Vec::new();
    for file in &files {
        let code = rust_code(file);
        for marker in markers {
            for (index, _) in code.match_indices(marker) {
                let open = index + marker.find('(').unwrap_or_default();
                checked += 1;
                if !call_at(&code, open, file).contains("window_message(") {
                    let line = code[..index].lines().count();
                    missing.push(format!("{file}:{line}: {marker}"));
                }
            }
        }
    }
    assert!(checked >= 8, "found only {checked} callbacks Tauri runs");
    assert!(
        missing.is_empty(),
        "these callbacks Tauri runs must run their body through \
         `panics::window_message`: {missing:?}"
    );
}
