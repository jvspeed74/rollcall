//! The composition root.

use std::process::ExitCode;

#[cfg(windows)]
fn main() -> ExitCode {
    use std::ffi::OsString;

    use rollcall::{HostEnvironment, Outcome, SystemClock, SystemNetwork, present, run};

    let outcome = match HostEnvironment::read() {
        Ok(environment) => {
            let args: Vec<OsString> = std::env::args_os().collect();
            run(&args, &environment, &SystemClock, &mut SystemNetwork)
        }
        Err(error) => Outcome { result: Err(error) },
    };
    present(&outcome)
}

#[cfg(not(windows))]
fn main() -> ExitCode {
    eprintln!("rollcall runs on Windows only");
    ExitCode::FAILURE
}
