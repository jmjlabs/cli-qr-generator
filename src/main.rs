use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, ValueEnum};
use cli_qr_generator::{ErrorCorrection, encode_qr, render_svg, render_terminal};

#[derive(Copy, Clone, Debug, ValueEnum)]
enum EcArg {
    L,
    M,
    Q,
    H,
}

impl From<EcArg> for ErrorCorrection {
    fn from(e: EcArg) -> Self {
        match e {
            EcArg::L => ErrorCorrection::Low,
            EcArg::M => ErrorCorrection::Medium,
            EcArg::Q => ErrorCorrection::Quartile,
            EcArg::H => ErrorCorrection::High,
        }
    }
}

#[derive(Parser, Debug)]
#[command(
    name = "cli-qr-generator",
    version,
    about = "Encode text or URLs into terminal or SVG QR codes"
)]
struct Cli {
    /// Payload text or URL to encode
    data: String,

    /// Reed-Solomon error correction level (L, M, Q, H)
    #[arg(short = 'e', long = "ec", value_enum, default_value_t = EcArg::M)]
    ec: EcArg,

    /// Write an SVG file instead of printing to terminal
    #[arg(short = 'o', long = "svg")]
    svg_out: Option<PathBuf>,

    /// Pixel size per QR module for SVG output
    #[arg(short = 's', long = "scale", default_value_t = 8)]
    scale: usize,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let qr = match encode_qr(&cli.data, cli.ec.into()) {
        Ok(q) => q,
        Err(msg) => {
            eprintln!("cli-qr-generator: {msg}");
            return ExitCode::FAILURE;
        }
    };

    if let Some(path) = &cli.svg_out {
        let svg = render_svg(&qr, cli.scale);
        if let Err(err) = fs::write(path, svg) {
            eprintln!("cli-qr-generator: {}: {err}", path.display());
            return ExitCode::FAILURE;
        }
        println!(
            "Wrote QR SVG ({}x{} modules) to {}",
            qr.width(),
            qr.width(),
            path.display()
        );
    } else {
        print!("{}", render_terminal(&qr));
    }

    ExitCode::SUCCESS
}
