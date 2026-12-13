//! The one `unsafe` block of the crate: a Linux daemon dies with the launcher.

use std::io;

/// Asks the kernel to send SIGKILL to the child when its parent (the launcher) exits.
pub fn set_parent_death_signal(command: &mut tokio::process::Command) {
    // SAFETY: the closure runs between fork and exec and calls only `prctl`, which is
    // async-signal-safe and touches no memory of this process.
    unsafe {
        command.pre_exec(|| {
            if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL as libc::c_ulong) == -1 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }
}
