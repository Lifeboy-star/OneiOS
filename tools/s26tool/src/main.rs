use std::env;
use std::ffi::OsString;
use std::process::{Command, ExitCode};

fn dispatch(program: &str, args: impl IntoIterator<Item = OsString>) -> ExitCode {
    match Command::new(program).args(args).status() {
        Ok(status) => ExitCode::from(status.code().unwrap_or(1) as u8),
        Err(error) => {
            eprintln!("s26tool: could not run {program}: {error}");
            ExitCode::from(127)
        }
    }
}

fn prepend(first: &str, args: impl IntoIterator<Item = OsString>) -> impl Iterator<Item = OsString> {
    std::iter::once(OsString::from(first)).chain(args)
}

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let Some(command) = args.next() else {
        eprintln!("usage: s26tool <hosted|native|phone|boot-log|panic|ctl> [arguments]");
        return ExitCode::from(2);
    };
    let command = command.to_string_lossy();
    let args: Vec<OsString> = args.collect();

    match command.as_ref() {
        "hosted" => dispatch("oneios-tool", args),
        "native" => dispatch("op10tool", args),
        "phone" => dispatch("oneios-tool", prepend("phone", args)),
        "boot-log" => {
            let mut args = args.into_iter();
            let mode = args.next().unwrap_or_else(|| OsString::from("hosted"));
            let rest: Vec<OsString> = args.collect();
            match mode.to_string_lossy().as_ref() {
                "hosted" => dispatch("oneios-tool", prepend("phone", prepend("log", rest))),
                "native" => dispatch("op10tool", prepend("bootlog", rest)),
                _ => {
                    eprintln!("usage: s26tool boot-log <hosted|native> [arguments]");
                    ExitCode::from(2)
                }
            }
        }
        "panic" => dispatch("oneios-tool", prepend("log", prepend("panic", args))),
        "ctl" => dispatch("op10tool", prepend("ctl", args)),
        _ => {
            eprintln!("s26tool: unknown command `{command}`");
            ExitCode::from(2)
        }
    }
}
