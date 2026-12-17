//! Windows: the daemon joins a kill-on-close job before it runs a single instruction, so
//! nothing it starts can be outside the job.

use std::io;

use tokio::process::{Child, Command};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const CREATE_SUSPENDED: u32 = 0x0000_0004;

#[link(name = "ntdll")]
extern "system" {
    fn NtResumeProcess(process: isize) -> i32;
}

/// A job whose handle closing kills everything in it.
pub struct Job(#[allow(dead_code)] win32job::Job);

impl Job {
    /// The job needs nothing when the child is reaped: closing it kills what is left.
    pub fn reaped(&mut self) {}
}

/// Creates the process suspended: it cannot start anything before it is in the job.
pub fn prepare(command: &mut Command) {
    command.creation_flags(CREATE_NO_WINDOW | CREATE_SUSPENDED);
}

/// Puts the suspended child in a new job and lets it run. If anything fails the child is
/// killed while it is still suspended, so it can neither leak nor run outside the job.
pub fn contain(child: &mut Child) -> io::Result<Job> {
    match join_and_resume(child) {
        Ok(job) => Ok(job),
        Err(e) => {
            let _ = child.start_kill();
            Err(e)
        }
    }
}

fn join_and_resume(child: &Child) -> io::Result<Job> {
    let other = |e: win32job::JobError| io::Error::other(e.to_string());
    let job = win32job::Job::create().map_err(other)?;
    let mut limits = job.query_extended_limit_info().map_err(other)?;
    limits.limit_kill_on_job_close();
    job.set_extended_limit_info(&limits).map_err(other)?;
    let handle = child
        .raw_handle()
        .ok_or_else(|| io::Error::other("the process has no handle"))?;
    job.assign_process(handle as isize).map_err(other)?;
    resume(handle as isize)?;
    Ok(Job(job))
}

fn resume(handle: isize) -> io::Result<()> {
    // SAFETY: `handle` is the live process handle owned by the `Child` that the caller
    // borrows for the whole call; `NtResumeProcess` only reads it.
    let status = unsafe { NtResumeProcess(handle) };
    if status >= 0 {
        Ok(())
    } else {
        Err(io::Error::other(format!(
            "NtResumeProcess failed: {status:#010x}"
        )))
    }
}
