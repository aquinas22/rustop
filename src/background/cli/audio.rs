use slu_ipc::commands::{AudioAction, AudioCli};

use crate::{error::Result, system_modules::media_devices::MediaDevicesManager};

pub fn process(command: AudioCli) -> Result<()> {
    match command.action {
        AudioAction::MuteMicrophone => mute_microphone(),
        AudioAction::NextOutput => next_output(),
    }
}

fn mute_microphone() -> Result<()> {
    let manager = MediaDevicesManager::instance();
    let inputs = manager.inputs();
    let device = inputs
        .iter()
        .find(|device| device.is_default_multimedia)
        .ok_or("There is no microphone in use")?;
    manager.toggle_mute(&device.id, None)?;

    // calls can have a microphone of their own, both have to end up the same
    for other in inputs.iter().filter(|other| {
        other.is_default_communications && other.id != device.id && other.muted == device.muted
    }) {
        manager.toggle_mute(&other.id, None)?;
    }
    Ok(())
}

fn next_output() -> Result<()> {
    let manager = MediaDevicesManager::instance();
    let mut outputs = manager.outputs();
    // always the same round, no matter how the system lists them
    outputs.sort_by(|a, b| a.id.cmp(&b.id));

    let current = outputs
        .iter()
        .position(|device| device.is_default_multimedia);
    let next = match current {
        Some(_) if outputs.len() < 2 => return Ok(()),
        Some(index) => &outputs[(index + 1) % outputs.len()],
        None => outputs.first().ok_or("There is nothing to play sound on")?,
    };

    manager.set_default_device(&next.id, "multimedia")?;
    manager.set_default_device(&next.id, "console")?;
    // a device chosen only for calls stays where it is
    if current.is_some_and(|index| outputs[index].is_default_communications) {
        manager.set_default_device(&next.id, "communications")?;
    }
    Ok(())
}
