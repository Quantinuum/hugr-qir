use std::{
    io::Write,
    path::{Path, PathBuf},
};

use anyhow::Result;
use clap::Parser;
use clap_verbosity_flag::log::Level;
use hugr::llvm::inkwell;
use hugr::package::PackageValidationError;

use crate::{CompileArgs, DEFAULT_MAX_LOOP_UNROLL};

use clap_verbosity_flag::InfoLevel;
use clap_verbosity_flag::Verbosity;
use hugr_cli::hugr_io::HugrInputArgs;

use crate::target::CompileTarget;
use hugr_cli::CliError;
use inkwell::OptimizationLevel;
/// Main command line interface
///
/// # Examples
///
/// Set the compilation target, optimization level, and output format programmatically.
///
/// ```
/// use clap::Parser;
/// use hugr_qir::{Cli, CliOptimizationLevel, CompileTarget, OutputFormat};
///
/// let mut cli = Cli::try_parse_from(["hugr-qir"])?;
/// cli.target = Some(CompileTarget::Native);
/// cli.optimization_level = Some(CliOptimizationLevel::Default);
/// cli.output_format = Some(OutputFormat::LlvmIr);
/// # Ok::<(), clap::Error>(())
/// ```
#[derive(Parser, Debug)]
#[clap(author, version, about, long_about = None)]
pub struct Cli {
    /// Hugr input.
    #[command(flatten)]
    pub input_args: HugrInputArgs,
    /// Verbosity.
    #[command(flatten)]
    pub verbose: Verbosity<InfoLevel>,

    #[clap(
        value_parser,
        default_value = "-",
        short,
        long,
        help = "Output file, or - for stdout"
    )]
    pub output: clio::Output,

    #[arg(short, long, action = clap::ArgAction::Count, help = "Turn debugging information on")]
    pub debug: u8,

    #[clap(value_parser, short = 'f', long)]
    pub output_format: Option<OutputFormat>,

    #[clap(long, help = "Validate hugr before and after each pass")]
    pub validate: bool,

    #[arg(long, help = "Run QSystemPass", default_value_t = true)]
    pub qsystem_pass: bool,

    #[arg(value_parser, short, long, help = "Target machine")]
    pub target: Option<CompileTarget>,

    #[arg(value_parser, short = 'l', long, help = "LLVM optimization level")]
    pub optimization_level: Option<CliOptimizationLevel>,

    #[arg(
        long,
        value_parser = parse_positive_usize,
        default_value_t = DEFAULT_MAX_LOOP_UNROLL,
        help = "Maximum statically-known loop trip count to fully unroll"
    )]
    pub max_loop_unroll: usize,

    #[arg(long, help = "Optional path to WASM binary file")]
    pub wasm_file: Option<String>,

    /// Trusted directory for diagnostic source excerpts. May be repeated.
    #[arg(long = "source-root")]
    pub source_roots: Vec<PathBuf>,
}

#[derive(clap::ValueEnum, Clone, Debug, Copy)]
pub enum OutputFormat {
    Bitcode,
    LlvmIr,
}

#[derive(clap::ValueEnum, Clone, Debug, Copy)]
pub enum CliOptimizationLevel {
    Default,
    Aggressive,
}

fn parse_positive_usize(value: &str) -> std::result::Result<usize, String> {
    let value = value
        .parse::<usize>()
        .map_err(|_| "must be a positive integer".to_string())?;
    if value == 0 {
        return Err("must be greater than zero".to_string());
    }
    Ok(value)
}

impl From<CliOptimizationLevel> for OptimizationLevel {
    fn from(cli_level: CliOptimizationLevel) -> Self {
        match cli_level {
            CliOptimizationLevel::Default => OptimizationLevel::Default,
            CliOptimizationLevel::Aggressive => OptimizationLevel::Aggressive,
        }
    }
}

impl Cli {
    pub fn verbosity(&self, level: Level) -> bool {
        self.verbose.log_level_filter() >= level
    }

    pub fn run<'c>(
        &mut self,
        context: &'c inkwell::context::Context,
    ) -> Result<inkwell::module::Module<'c>> {
        let (desc, package) = self.input_args.get_described_package()?;
        let generator = desc.generator();

        package
            .validate()
            .map_err(|val_err| Self::wrap_generator(generator, val_err))?;
        let mut hugr = package.modules[0].clone();
        let args = self.compile_args();
        args.compile(&mut hugr, context)
    }

    pub fn write_module(&mut self, module: &inkwell::module::Module<'_>) -> Result<()> {
        match self.output_format() {
            OutputFormat::Bitcode => {
                // LLVM's in-memory bitcode writer appends an implicit trailing NUL
                // byte. That terminator is required for some in-process LLVM APIs but
                // must not be exposed in the public bitcode payload.
                let memory = module.write_bitcode_to_memory();
                let bytes = memory.as_slice();
                let bytes = match bytes.last() {
                    Some(0) => bytes[..bytes.len() - 1].to_vec(),
                    _ => bytes.to_vec(),
                };
                self.output.write_all(&bytes)?;
            }
            OutputFormat::LlvmIr => {
                let str = module.print_to_string();
                self.output.write_all(str.to_bytes())?;
            }
        }
        Ok(())
    }

    pub fn output_format(&self) -> OutputFormat {
        self.output_format.unwrap_or_else(|| {
            if self.output.is_tty() {
                return OutputFormat::LlvmIr;
            } else if let Some(extension) = self
                .output
                .path()
                .file_name()
                .and_then(|x| Path::new(x).extension()?.to_str())
                && ["ll", "asm"].contains(&extension)
            {
                return OutputFormat::LlvmIr;
            }
            OutputFormat::Bitcode
        })
    }

    pub fn compile_args(&self) -> CompileArgs {
        let default_args = CompileArgs::default();
        CompileArgs {
            debug: self.debug,
            verbosity: self.verbose.log_level(),
            validate: self.validate,
            qsystem_pass: self.qsystem_pass,
            target: self.target.unwrap_or(default_args.target),
            opt_level: self.optimization_level.unwrap_or(default_args.opt_level),
            max_loop_unroll: self.max_loop_unroll,
            wasm_file: self.wasm_file.clone(),
            source_roots: self.source_roots.clone(),
        }
    }

    // TODO: Replace with `CliError::validation` in `hugr-cli >= 0.22.2`.
    fn wrap_generator(generator: Option<String>, val_err: PackageValidationError) -> CliError {
        if let Some(g) = generator {
            CliError::ValidateKnownGenerator {
                inner: val_err,
                generator: Box::new(g.to_string()),
            }
        } else {
            CliError::Validate(val_err)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::ValueEnum;

    #[test]
    fn exposes_only_supported_optimization_levels() {
        let choices = CliOptimizationLevel::value_variants()
            .iter()
            .filter_map(|level| level.to_possible_value())
            .map(|value| value.get_name().to_string())
            .collect::<Vec<_>>();

        assert_eq!(choices, ["default", "aggressive"]);
        assert!(CliOptimizationLevel::from_str("none", true).is_err());
        assert!(CliOptimizationLevel::from_str("less", true).is_err());
    }
}
