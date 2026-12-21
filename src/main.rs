use std::process::ExitCode;

use anyhow::Result;
use clap::Parser as _;
use clap_verbosity_flag::log::Level;
use hugr::llvm::inkwell;
use hugr_qir::cli::Cli;
use hugr_qir::compilation_error::{COMPILATION_FAILURE_HEADING, CompilationError};

fn main_impl(mut args: Cli) -> Result<()> {
    let context = inkwell::context::Context::create();
    let module = args.run(&context)?;
    args.write_module(&module)?;
    Ok(())
}

fn main() -> ExitCode {
    let args = Cli::parse();
    let report_err = args.verbosity(Level::Error);
    let debug = args.debug > 0;
    match main_impl(args) {
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => {
            if report_err {
                if let Some(expected) = e.downcast_ref::<CompilationError>() {
                    eprintln!("{COMPILATION_FAILURE_HEADING}: {expected}");
                } else {
                    eprintln!(
                        "{COMPILATION_FAILURE_HEADING} unexpectedly: {e}\nThis may be a compiler bug. Please report it with a reproducing example."
                    );
                }
                if debug {
                    eprintln!("Diagnostic details: {e:?}");
                }
            }
            ExitCode::FAILURE
        }
    }
}
