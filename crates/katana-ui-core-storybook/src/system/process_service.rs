use std::ffi::OsStr;
use std::process::Command as StdCommand;

pub(crate) struct ProcessService;

impl ProcessService {
    pub(crate) fn create_command<S>(program: S) -> StdCommand
    where
        S: AsRef<OsStr>,
    {
        let mut command = StdCommand::new(program);
        apply_silent_policy(&mut command);
        command
    }
}

#[cfg(windows)]
fn apply_silent_policy(command: &mut StdCommand) {
    use std::os::windows::process::CommandExt;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn apply_silent_policy(_command: &mut StdCommand) {}
