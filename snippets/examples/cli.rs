use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1).peekable();
    if args.peek().is_some_and(|a| a == "msg" || a == "list") {
        return shellous::ipc::client::cli(args);
    }
    // ...run the shell
    ExitCode::SUCCESS
}
