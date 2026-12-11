use anyhow::{Context, Result};
use bracket::{render, Mode, Options};
use clap::Parser;
use std::io::Read;
use std::path::PathBuf;

/// Pretty screenshots of code.
#[derive(Parser)]
#[command(version)]
struct Cli {
    /// Source file to screenshot, or `-` for stdin.
    input: String,
    /// Output PNG path.
    #[arg(short, long, default_value = "bracket.png")]
    output: PathBuf,
    /// Use the light (Alucard) variant instead of dark (Dracula).
    #[arg(short, long)]
    light: bool,
    /// Language token (rs, py, js, ...). Defaults to the file extension.
    #[arg(long)]
    lang: Option<String>,
    /// Title shown in the window bar. Defaults to the file name.
    #[arg(short, long)]
    title: Option<String>,
    /// Pixel density multiplier.
    #[arg(long, default_value_t = 2.0)]
    scale: f32,
    /// Padding around the window, in logical px.
    #[arg(long, default_value_t = 80.0)]
    padding: f32,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let (code, name) = if cli.input == "-" {
        let mut s = String::new();
        std::io::stdin().read_to_string(&mut s)?;
        (s, None)
    } else {
        let s = std::fs::read_to_string(&cli.input).with_context(|| format!("reading {}", cli.input))?;
        (s, Some(cli.input.clone()))
    };
    let opts = Options {
        mode: if cli.light { Mode::Light } else { Mode::Dark },
        scale: cli.scale,
        padding: cli.padding,
        filename: cli.title.clone().or(name),
        lang: cli.lang,
    };
    let pm = render(&code, &opts)?;
    pm.save_png(&cli.output)?;
    println!("wrote {} ({}x{})", cli.output.display(), pm.width(), pm.height());
    Ok(())
}
