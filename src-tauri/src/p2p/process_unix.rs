//! Unix: the daemon leads its own process group, and the group is killed with the guard.

use std::io;

use tokio::process::Child;

/// The process group of a daemon. Killing it (or dropping it) kills every member.
pub struct Group(Option<libc::pid_t>);

/// The child was started with `process_group(0)`, so its pid is its group id.
pub fn contain(child: &mut Child) -> io::Result<Group> {
    let pgid = child.id().and_then(|pid| libc::pid_t::try_from(pid).ok());
    Ok(Group(pgid))
}

impl Group {
    /// Sends SIGKILL to the whole group, once.
    pub fn kill(&mut self) {
        let Some(pgid) = self.0.take() else { return };
        // SAFETY: `kill` only takes two integers; a negative pid addresses the group.
        unsafe {
            libc::kill(-pgid, libc::SIGKILL);
        }
    }
}

impl Group {
    /// To be called right after the child has been reaped: kills what the daemon left behind
    /// and disarms the group, so no later drop can signal a recycled group id.
    pub fn reaped(&mut self) {
        // The kernel keeps a group id reserved while any member is alive, so this signal
        // cannot reach another group; the only exposure is the instant after an already
        // empty group's last member was reaped. Disarming makes it the last signal.
        self.kill();
    }
}

impl Drop for Group {
    fn drop(&mut self) {
        self.kill();
    }
}
