//! `lapis-launcher --install` and the like: one job without a window, then an exit code.

use lapis_launcher_core::updates::CURRENT_VERSION;

use crate::logic::cli::{self, CliCommand};
use crate::logic::{diagnostics_export, maintenance};
use crate::mode::{self, Mode};

/// Lets a release build, which has no console of its own, answer in the one it was typed in.
#[cfg(all(windows, not(debug_assertions)))]
fn borrow_console() {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn AttachConsole(process: u32) -> i32;
    }
    const PARENT: u32 = u32::MAX;
    // SAFETY: takes a number and touches no memory of ours. Without a console it only fails.
    unsafe {
        AttachConsole(PARENT);
    }
}

#[cfg(not(all(windows, not(debug_assertions))))]
fn borrow_console() {}

/// Settles the mode and does what the command line asks. `None` when it asks for the window.
pub fn run() -> Option<i32> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    Mode::from_args(&args).settle();
    let command = match cli::parse_command(&args) {
        Ok(None) => return None,
        Ok(Some(command)) => command,
        Err(error) => {
            borrow_console();
            eprintln!("error: {error}");
            return Some(2);
        }
    };
    borrow_console();
    // These two must answer whatever state the library is in.
    match command {
        CliCommand::Help => print!("{}", cli::USAGE),
        CliCommand::Version => println!("lapis-launcher {CURRENT_VERSION}"),
        command => return Some(with_engine(command)),
    }
    Some(0)
}

fn with_engine(command: CliCommand) -> i32 {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build();
    match runtime {
        Ok(runtime) => runtime.block_on(async {
            let backend = crate::engine::open_backend(mode::now().library).await;
            cli::run_command(command, backend).await
        }),
        Err(error) => {
            eprintln!("error: Lapis could not start: {error}");
            1
        }
    }
}

/// Leaves a report in `<data>/logs` when the program crashes.
pub fn catch_crashes() {
    let data = crate::extensions::data_dir().filter(|_| !mode::mocked());
    let folder = match data {
        Some(dir) => maintenance::crash_logs_dir(&dir),
        None => std::env::temp_dir().join("lapis-launcher-logs"),
    };
    diagnostics_export::install_panic_hook(Some(folder));
}
