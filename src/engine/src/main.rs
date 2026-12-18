use std::process::ExitCode;

fn main() -> ExitCode {
    match yaker::config::Config::from_env() {
        Ok(_) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("refusing to start: {err}");
            ExitCode::FAILURE
        }
    }
}