use std::path::{Path, PathBuf};

use slu_ipc::commands::{LaunchCli, LaunchCustomCli, LaunchTarget};

use crate::{error::Result, platform::shell, state::FULL_STATE};

pub fn process(command: LaunchCli) -> Result<()> {
    let home = env_dir("USERPROFILE");
    let program = env_dir("LOCALAPPDATA")
        .and_then(|local| find_installed(command.target, &local))
        .map(|path| path.to_string_lossy().into_owned())
        .unwrap_or_else(|| bundled_with_windows(command.target).to_owned());

    shell::execute(&program, None, home.as_deref(), false)
}

/// Opens what the user chose for one of their own shortcuts.
pub fn process_custom(command: LaunchCustomCli) -> Result<()> {
    let state = FULL_STATE.load();
    let shortcut = state
        .settings
        .shortcuts
        .custom
        .iter()
        .find(|shortcut| shortcut.id == command.id)
        .ok_or("That shortcut is not in the settings")?;
    if !shortcut.is_launchable() {
        return Err("That shortcut has no program to open".into());
    }

    let args = shortcut.args.trim();
    let home = env_dir("USERPROFILE");
    shell::execute(
        shortcut.program.trim(),
        (!args.is_empty()).then_some(args),
        home.as_deref(),
        false,
    )
}

fn env_dir(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).map(PathBuf::from)
}

/// Where the per-user installers of the suite (and the Microsoft Store) put each app.
fn find_installed(target: LaunchTarget, local_app_data: &Path) -> Option<PathBuf> {
    let candidates: &[&str] = match target {
        LaunchTarget::Terminal => &[
            r"Programs\ScholasTTY\scholastty.exe",
            r"Microsoft\WindowsApps\wt.exe",
        ],
        LaunchTarget::Files => &[r"Programs\ScholastiCommander\scholasticommander.exe"],
        LaunchTarget::Tasks => &[r"Programs\Rustytask\rustytask.exe"],
    };

    candidates
        .iter()
        .map(|path| local_app_data.join(path))
        // store apps are aliases that can't be followed, `exists` is always false for them
        .find(|path| path.symlink_metadata().is_ok())
}

fn bundled_with_windows(target: LaunchTarget) -> &'static str {
    match target {
        LaunchTarget::Terminal => "powershell.exe",
        LaunchTarget::Files => "explorer.exe",
        LaunchTarget::Tasks => "taskmgr.exe",
    }
}
