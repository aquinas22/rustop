use std::collections::HashMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::resource::Widget;

/// Declaration for a system-level shortcut (not attached to any specific widget definition).
/// Hardcoded in Rust; exposed to the frontend via the `StateGetSystemShortcuts` command.
/// The user can override keys via `SluShortcutsSettings.shortcuts`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(all(feature = "gen-binds", not(feature = "salvo")), derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
#[cfg_attr(all(feature = "gen-binds", not(feature = "salvo")), ts(export))]
pub struct SystemShortcutDeclaration {
    pub id: String,
    pub command: Vec<String>,
    pub label: String,
    pub default_keys: Vec<String>,
    /// If true, user cannot change the keys for this shortcut.
    pub readonly: bool,
}

/// Minimal struct sent to the service after the background has resolved all shortcut overrides.
/// Contains only what the service needs to register hotkeys — no widget info, no enums.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(all(feature = "gen-binds", not(feature = "salvo")), derive(ts_rs::TS))]
#[cfg_attr(all(feature = "gen-binds", not(feature = "salvo")), ts(export))]
pub struct ResolvedShortcut {
    pub command: Vec<String>,
    pub keys: Vec<String>,
}

/// A shortcut made by the user, that opens a program, file or folder.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(all(feature = "gen-binds", not(feature = "salvo")), derive(ts_rs::TS))]
#[serde(default, rename_all = "camelCase")]
#[cfg_attr(all(feature = "gen-binds", not(feature = "salvo")), ts(export))]
pub struct CustomShortcut {
    pub id: String,
    pub name: String,
    pub keys: Vec<String>,
    /// Path of a program, file or folder, or the name of a program Windows can find by itself.
    pub program: String,
    pub args: String,
}

impl CustomShortcut {
    /// Web addresses and other links are not programs: they are never opened.
    pub fn is_launchable(&self) -> bool {
        let program = self.program.trim();
        // the scheme of a link, a drive letter is a single character
        let is_link = program
            .split_once(':')
            .is_some_and(|(scheme, _)| scheme.chars().count() > 1);
        let is_link_file = program.to_lowercase().ends_with(".url");
        !program.is_empty() && !is_link && !is_link_file
    }
}

/// User-facing shortcut settings.
/// - `enabled`: global on/off toggle.
/// - `custom`: shortcuts made by the user, for their own programs.
/// - `shortcuts`: key overrides for **system-level** shortcut declarations (`id -> keys`).
///   Widget shortcut overrides live inside each widget's `$shortcuts` in `SettingsByWidget`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(all(feature = "gen-binds", not(feature = "salvo")), derive(ts_rs::TS))]
#[serde(default, rename_all = "camelCase")]
#[cfg_attr(all(feature = "gen-binds", not(feature = "salvo")), ts(export))]
pub struct SluShortcutsSettings {
    pub enabled: bool,
    pub shortcuts: HashMap<String, Vec<String>>,
    pub custom: Vec<CustomShortcut>,
}

impl Default for SluShortcutsSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            shortcuts: HashMap::new(),
            custom: Vec::new(),
        }
    }
}

// =====================================================================
// Helpers
// =====================================================================

macro_rules! cmd {
    ($($arg:expr),+ $(,)?) => {
        vec![$($arg.to_string()),+]
    };
}

macro_rules! decl {
    ($id:expr, $label:expr, $command:expr, $default_keys:expr, readonly) => {
        SystemShortcutDeclaration {
            id: $id.to_string(),
            label: $label.to_string(),
            command: $command,
            default_keys: $default_keys,
            readonly: true,
        }
    };
    ($id:expr, $label:expr, $command:expr, $default_keys:expr) => {
        SystemShortcutDeclaration {
            id: $id.to_string(),
            label: $label.to_string(),
            command: $command,
            default_keys: $default_keys,
            readonly: false,
        }
    };
}

// =====================================================================
// System shortcut declarations (hardcoded defaults)
// =====================================================================

/// Returns all hardcoded system-level shortcut declarations.
/// These are shortcuts that are either:
/// - Not tied to any single widget (VD system, misc), or
/// - System overrides that must not be freely editable (dock Win+N).
pub fn system_shortcut_declarations() -> Vec<SystemShortcutDeclaration> {
    // ---- Virtual Desktop system overrides (readonly) ----
    let mut decls = vec![
        decl!(
            "vd-create-workspace",
            "t:shortcuts.labels.create_new_workspace",
            cmd!["vd", "create-new-workspace"],
            cmd!["Ctrl", "Win", "D"],
            readonly
        ),
        decl!(
            "vd-create-workspace-row",
            "t:shortcuts.labels.create_new_workspace_row",
            cmd!["vd", "create-new-workspace-row"],
            cmd!["Ctrl", "Win", "Shift", "D"],
            readonly
        ),
        decl!(
            "vd-destroy-workspace",
            "t:shortcuts.labels.destroy_current_workspace",
            cmd!["vd", "destroy-current-workspace"],
            cmd!["Ctrl", "Win", "F4"],
            readonly
        ),
        decl!(
            "vd-switch-to-next",
            "t:shortcuts.labels.switch_to_next_workspace",
            cmd!["vd", "switch-to", "right"],
            cmd!["Ctrl", "Win", "Right"],
            readonly
        ),
        decl!(
            "vd-switch-to-prev",
            "t:shortcuts.labels.switch_to_previous_workspace",
            cmd!["vd", "switch-to", "left"],
            cmd!["Ctrl", "Win", "Left"],
            readonly
        ),
        decl!(
            "vd-switch-to-up",
            "t:shortcuts.labels.switch_to_workspace_up",
            cmd!["vd", "switch-to", "up"],
            cmd!["Ctrl", "Win", "Up"],
            readonly
        ),
        decl!(
            "vd-switch-to-down",
            "t:shortcuts.labels.switch_to_workspace_down",
            cmd!["vd", "switch-to", "down"],
            cmd!["Ctrl", "Win", "Down"],
            readonly
        ),
        decl!(
            "vd-send-to-next",
            "t:shortcuts.labels.send_to_next_workspace",
            cmd!["vd", "send-to", "right"],
            cmd!["Shift", "Win", "Right"],
            readonly
        ),
        decl!(
            "vd-send-to-prev",
            "t:shortcuts.labels.send_to_previous_workspace",
            cmd!["vd", "send-to", "left"],
            cmd!["Shift", "Win", "Left"],
            readonly
        ),
        decl!(
            "vd-send-to-up",
            "t:shortcuts.labels.send_to_workspace_up",
            cmd!["vd", "send-to", "up"],
            cmd!["Shift", "Win", "Up"],
            readonly
        ),
        decl!(
            "vd-send-to-down",
            "t:shortcuts.labels.send_to_workspace_down",
            cmd!["vd", "send-to", "down"],
            cmd!["Shift", "Win", "Down"],
            readonly
        ),
    ];

    // ---- Workspace switch/move/send (user-configurable) ----
    for index in 0..10usize {
        let digit = if index == 9 {
            "0".to_string()
        } else {
            format!("{}", index + 1)
        };
        decls.push(SystemShortcutDeclaration {
            id: format!("vd-switch-to-{}", index),
            label: format!("t:shortcuts.labels.switch_workspace:{}", index + 1),
            command: cmd!["vd", "switch-to", index],
            default_keys: vec!["Alt".to_string(), digit.clone()],
            readonly: false,
        });
        decls.push(SystemShortcutDeclaration {
            id: format!("vd-move-to-{}", index),
            label: format!("t:shortcuts.labels.move_to_workspace:{}", index + 1),
            command: cmd!["vd", "move-to", index],
            default_keys: vec!["Alt".to_string(), "Shift".to_string(), digit.clone()],
            readonly: false,
        });
        decls.push(SystemShortcutDeclaration {
            id: format!("vd-send-to-{}", index),
            label: format!("t:shortcuts.labels.send_to_workspace:{}", index + 1),
            command: cmd!["vd", "send-to", index],
            default_keys: vec!["Win".to_string(), "Shift".to_string(), digit],
            readonly: false,
        });
    }

    // ---- Everyday apps (user-configurable) ----
    decls.push(decl!(
        "launch-terminal",
        "t:shortcuts.labels.launch_terminal",
        cmd!["launch", "terminal"],
        cmd!["Win", "Return"]
    ));
    decls.push(decl!(
        "launch-files",
        "t:shortcuts.labels.launch_files",
        cmd!["launch", "files"],
        cmd!["Win", "E"]
    ));
    decls.push(decl!(
        "launch-tasks",
        "t:shortcuts.labels.launch_tasks",
        cmd!["launch", "tasks"],
        cmd!["Win", "Shift", "T"]
    ));

    // ---- Sound (user-configurable) ----
    decls.push(decl!(
        "audio-mute-microphone",
        "t:shortcuts.labels.audio_mute_microphone",
        cmd!["audio", "mute-microphone"],
        cmd!["Win", "Shift", "M"]
    ));
    decls.push(decl!(
        "audio-next-output",
        "t:shortcuts.labels.audio_next_output",
        cmd!["audio", "next-output"],
        cmd!["Win", "Shift", "A"]
    ));

    // ---- Misc (readonly) ----
    decls.push(decl!(
        "service-force-restart",
        "t:shortcuts.labels.misc_force_restart",
        cmd!["service", "force-restart"],
        cmd!["Ctrl", "Win", "Alt", "R"],
        readonly
    ));
    decls.push(decl!(
        "service-force-quit",
        "t:shortcuts.labels.misc_force_quit",
        cmd!["service", "force-quit"],
        cmd!["Ctrl", "Win", "Alt", "K"],
        readonly
    ));
    decls.push(decl!(
        "shortcuts-pause-toggle",
        "t:shortcuts.labels.pause_toggle",
        cmd!["toggle-shortcuts-pause"],
        cmd!["Ctrl", "Win", "Alt", "P"]
    ));

    decls
}

// =====================================================================
// Resolution
// =====================================================================

use super::Settings;

/// Resolves all shortcut declarations (widget-declared + system-hardcoded) against
/// user-configured overrides, respecting widget enabled state.
///
/// Returns a flat list of `ResolvedShortcut` ready to be sent to the service, and a
/// boolean that is `true` when at least two entries share the same key combination.
/// Returns an empty `Vec` (and `false`) if `settings.shortcuts.enabled` is false.
pub fn resolve_shortcuts(
    settings: &Settings,
    widgets: &[&Widget],
) -> (Vec<ResolvedShortcut>, bool) {
    if !settings.shortcuts.enabled {
        return (vec![], false);
    }

    let mut resolved = Vec::new();

    // 1. Widget-declared shortcuts
    for widget in widgets {
        if !settings.is_widget_enabled(&widget.id) {
            continue;
        }

        let overrides = settings.by_widget.get_shortcut_overrides(&widget.id);
        for decl in &widget.shortcuts {
            let keys = if decl.readonly {
                decl.default_keys.clone()
            } else {
                overrides
                    .get(&decl.id)
                    .cloned()
                    .unwrap_or_else(|| decl.default_keys.clone())
            };
            if keys.is_empty() {
                continue;
            }
            resolved.push(ResolvedShortcut {
                command: decl.command.clone(),
                keys,
            });
        }
    }

    // 2. System-level declarations
    let system_overrides = &settings.shortcuts.shortcuts;
    for decl in system_shortcut_declarations() {
        let keys = system_overrides
            .get(&decl.id)
            .cloned()
            .unwrap_or_else(|| decl.default_keys.clone());

        if keys.is_empty() {
            continue;
        }

        resolved.push(ResolvedShortcut {
            command: decl.command.clone(),
            keys,
        });
    }

    // 3. Shortcuts of the user. Only the id travels: what to open is read from the settings.
    for custom in &settings.shortcuts.custom {
        if custom.keys.is_empty() || !custom.is_launchable() {
            continue;
        }
        resolved.push(ResolvedShortcut {
            command: cmd!["launch-custom", custom.id],
            keys: custom.keys.clone(),
        });
    }

    // Detect duplicate key combinations across all resolved entries.
    let has_conflicts = {
        use std::collections::HashSet;
        let mut seen = HashSet::new();
        resolved.iter().any(|r| {
            let normalized = r
                .keys
                .iter()
                .map(|k| k.to_lowercase())
                .collect::<Vec<_>>()
                .join("+");
            !seen.insert(normalized)
        })
    };

    (resolved, has_conflicts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_keys_of_system_shortcuts_are_unique() {
        let (resolved, has_conflicts) = resolve_shortcuts(&Settings::default(), &[]);
        assert!(!resolved.is_empty());
        assert!(!has_conflicts);
    }

    fn custom(program: &str, keys: &[&str]) -> CustomShortcut {
        CustomShortcut {
            id: "a1".to_string(),
            program: program.to_string(),
            keys: keys.iter().map(|k| k.to_string()).collect(),
            ..Default::default()
        }
    }

    fn resolve_custom(shortcut: CustomShortcut) -> (Vec<ResolvedShortcut>, bool) {
        let mut settings = Settings::default();
        settings.shortcuts.custom.push(shortcut);
        let (mut resolved, has_conflicts) = resolve_shortcuts(&settings, &[]);
        resolved.retain(|r| r.command[0] == "launch-custom");
        (resolved, has_conflicts)
    }

    #[test]
    fn custom_shortcuts_send_only_their_id() {
        let (resolved, has_conflicts) =
            resolve_custom(custom(r"C:\Tools\app.exe", &["Win", "Shift", "X"]));
        assert_eq!(resolved.len(), 1);
        assert_eq!(resolved[0].command, ["launch-custom", "a1"]);
        assert!(!has_conflicts);
    }

    #[test]
    fn custom_shortcuts_count_for_conflicts() {
        let (_, has_conflicts) = resolve_custom(custom("notepad.exe", &["win", "e"]));
        assert!(has_conflicts);
    }

    #[test]
    fn unfinished_custom_shortcuts_are_left_out() {
        assert!(resolve_custom(custom("notepad.exe", &[])).0.is_empty());
        assert!(resolve_custom(custom("  ", &["Win", "X"])).0.is_empty());
    }

    #[test]
    fn links_are_not_programs() {
        for link in [
            "https://example.com",
            "HTTP:example.com",
            "ms-settings:display",
            r"C:\a\b.URL",
        ] {
            assert!(!custom(link, &[]).is_launchable(), "{link}");
        }
        for program in [
            "notepad.exe",
            r"C:\Tools\app.exe",
            r"D:\Music",
            r"\\server\share",
        ] {
            assert!(custom(program, &[]).is_launchable(), "{program}");
        }
    }

    #[test]
    fn settings_saved_before_custom_shortcuts_still_load() {
        let old = r#"{"enabled":true,"shortcuts":{"launch-files":["Win","F"]}}"#;
        let settings: SluShortcutsSettings = serde_json::from_str(old).unwrap();
        assert!(settings.custom.is_empty());
        assert_eq!(settings.shortcuts["launch-files"], ["Win", "F"]);
    }
}
