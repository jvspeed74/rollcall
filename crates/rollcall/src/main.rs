//! The composition root.

use std::process::ExitCode;

#[cfg(windows)]
fn main() -> ExitCode {
    use std::ffi::OsString;

    use rollcall::{HostEnvironment, SystemClock, SystemNetwork, present, run};

    let environment = match HostEnvironment::read() {
        Ok(environment) => environment,
        Err(error) => {
            eprintln!("cannot read the host directories: {error}");
            return ExitCode::FAILURE;
        }
    };
    let args: Vec<OsString> = std::env::args_os().collect();
    let outcome = run(&args, &environment, &SystemClock, &mut SystemNetwork);
    present(&outcome)
}

#[cfg(not(windows))]
fn main() -> ExitCode {
    eprintln!("rollcall runs on Windows only");
    ExitCode::FAILURE
}
