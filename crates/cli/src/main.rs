use clap::{Parser, Subcommand, ValueEnum};
use serde::Serialize;
use snipcensor_core::scan::DEFAULT_TIMEOUT;
use snipcensor_core::{
    encode_png, redact, scan, verify, CancelToken, Category, Detector, ImageFrame, Mask, MaskStyle,
    Profile, Rect, ScanReport, ScanWarning,
};
use snipcensor_ocr::BundledOcr;
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

/// Find and cover secrets in screenshots. Runs offline.
///
/// Recognised text is never printed. Exit codes: 0 done, 1 error,
/// 2 review needed (nothing was written), 3 matches found (scan --fail-on-match).
#[derive(Parser)]
#[command(name = "snipcensor", version)]
struct Args {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Write a redacted PNG copy of INPUT.
    Redact {
        input: PathBuf,
        #[arg(short, long)]
        output: PathBuf,
        #[command(flatten)]
        rules: Rules,
        /// Confirm that you accept output nobody has looked at.
        #[arg(long)]
        no_review: bool,
        /// Write the file even if the scan was uncertain or found nothing.
        #[arg(long, requires = "no_review")]
        accept_uncertain: bool,
        /// Plain boxes without a category name.
        #[arg(long)]
        no_labels: bool,
        /// Skip the second scan of the redacted image.
        #[arg(long)]
        no_verify: bool,
        #[arg(long)]
        json: bool,
    },
    /// Report what would be covered, without writing an image.
    Scan {
        inputs: Vec<PathBuf>,
        #[command(flatten)]
        rules: Rules,
        /// Exit with code 3 if anything matches. For CI and git hooks.
        #[arg(long)]
        fail_on_match: bool,
        #[arg(long)]
        json: bool,
    },
}

#[derive(clap::Args)]
struct Rules {
    #[arg(short, long, value_enum, default_value_t = Preset::Everything)]
    profile: Preset,
    /// A profile exported from the desktop app (JSON). Overrides --profile.
    #[arg(long)]
    profile_file: Option<PathBuf>,
}

#[derive(Clone, Copy, ValueEnum)]
enum Preset {
    Everything,
    Developer,
    Personal,
    Support,
}

#[derive(Serialize)]
struct Summary<'a> {
    input: &'a Path,
    #[serde(flatten)]
    report: &'a ScanReport,
    #[serde(skip_serializing_if = "Option::is_none")]
    output: Option<&'a Path>,
    #[serde(skip_serializing_if = "Option::is_none")]
    still_readable: Option<usize>,
}

type Result<T> = std::result::Result<T, String>;

fn main() -> ExitCode {
    match run(Args::parse()) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(1)
        }
    }
}

fn run(args: Args) -> Result<ExitCode> {
    match args.command {
        Command::Redact {
            input,
            output,
            rules,
            no_review,
            accept_uncertain,
            no_labels,
            no_verify,
            json,
        } => {
            if !no_review {
                return Err("the command line cannot show you a preview. Pass --no-review to \
                            confirm that you will check the result yourself, or use the desktop app"
                    .into());
            }
            if output.exists() {
                return Err("the output file already exists; SnipCensor never overwrites".into());
            }
            let detector = rules.detector()?;
            let engine = Arc::new(BundledOcr::new().map_err(|e| e.to_string())?);
            let frame = load(&input)?;
            let report = scan(
                engine.clone(),
                frame.clone(),
                &detector,
                CancelToken::default(),
                DEFAULT_TIMEOUT,
            )
            .map_err(|e| e.to_string())?;
            let uncertain = report.regions.is_empty() || !report.warnings.is_empty();
            if uncertain && !accept_uncertain {
                print(
                    &Summary {
                        input: &input,
                        report: &report,
                        output: None,
                        still_readable: None,
                    },
                    json,
                );
                eprintln!("Nothing written: this image needs a human look. Use --accept-uncertain to override.");
                return Ok(ExitCode::from(2));
            }
            let masks: Vec<Mask> = report
                .regions
                .iter()
                .flat_map(|r| {
                    r.rects.iter().map(|rect| Mask {
                        rect: *rect,
                        category: Some(r.category),
                    })
                })
                .collect();
            let style = MaskStyle {
                labels: !no_labels,
                ..Default::default()
            };
            let clean = redact(&frame, &masks, style);
            let png = encode_png(&clean).map_err(|e| e.to_string())?;
            let mut still_readable = None;
            if !no_verify {
                let rects: Vec<Rect> = masks.iter().map(|m| m.rect).collect();
                let left = verify(
                    engine,
                    Arc::new(ImageFrame::from_rgb(clean)),
                    &rects,
                    &detector,
                    CancelToken::default(),
                    DEFAULT_TIMEOUT,
                )
                .map_err(|e| format!("the verification scan failed: {e}"))?;
                if !left.is_empty() && !accept_uncertain {
                    eprintln!(
                        "Nothing written: {} match(es) were still readable after redaction.",
                        left.len()
                    );
                    return Ok(ExitCode::from(2));
                }
                still_readable = Some(left.len());
            }
            write_new(&output, &png)?;
            print(
                &Summary {
                    input: &input,
                    report: &report,
                    output: Some(&output),
                    still_readable,
                },
                json,
            );
            Ok(ExitCode::SUCCESS)
        }
        Command::Scan {
            inputs,
            rules,
            fail_on_match,
            json,
        } => {
            if inputs.is_empty() {
                return Err("no input files".into());
            }
            let detector = rules.detector()?;
            let engine = Arc::new(BundledOcr::new().map_err(|e| e.to_string())?);
            let mut matched = false;
            for input in &inputs {
                let report = scan(
                    engine.clone(),
                    load(input)?,
                    &detector,
                    CancelToken::default(),
                    DEFAULT_TIMEOUT,
                )
                .map_err(|e| format!("{}: {e}", input.display()))?;
                matched |= !report.regions.is_empty();
                print(
                    &Summary {
                        input,
                        report: &report,
                        output: None,
                        still_readable: None,
                    },
                    json,
                );
            }
            Ok(ExitCode::from(if matched && fail_on_match { 3 } else { 0 }))
        }
    }
}

impl Rules {
    fn detector(&self) -> Result<Detector> {
        let profile = match &self.profile_file {
            Some(path) => {
                let text = std::fs::read_to_string(path)
                    .map_err(|_| "the profile file could not be read")?;
                serde_json::from_str(&text).map_err(|_| "the profile file is not valid")?
            }
            None => match self.profile {
                Preset::Everything => Profile::everything(),
                Preset::Developer => Profile::developer(),
                Preset::Personal => Profile::personal(),
                Preset::Support => Profile::support(),
            },
        };
        Detector::new(&profile).map_err(|e| e.to_string())
    }
}

fn load(path: &Path) -> Result<Arc<ImageFrame>> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {}", path.display(), e.kind()))?;
    let frame = ImageFrame::decode(&bytes).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(Arc::new(frame))
}

/// Write next to the target and move into place without replacing anything.
fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
    let dir = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut tmp = tempfile::NamedTempFile::new_in(dir)
        .map_err(|e| format!("cannot write there: {}", e.kind()))?;
    tmp.write_all(bytes)
        .map_err(|e| format!("cannot write there: {}", e.kind()))?;
    tmp.persist_noclobber(path)
        .map_err(|e| format!("cannot write there: {}", e.error.kind()))?;
    Ok(())
}

fn print(s: &Summary, json: bool) {
    if json {
        println!("{}", serde_json::to_string(s).expect("plain data"));
        return;
    }
    let mut counts: BTreeMap<Category, usize> = BTreeMap::new();
    for r in &s.report.regions {
        *counts.entry(r.category).or_default() += 1;
    }
    let list: Vec<String> = counts
        .iter()
        .map(|(c, n)| format!("{} {}", n, c.id()))
        .collect();
    let found = if list.is_empty() {
        "no configured matches detected".to_string()
    } else {
        format!("{} suggested: {}", s.report.regions.len(), list.join(", "))
    };
    println!(
        "{}: {} ({} ms)",
        s.input.display(),
        found,
        s.report.elapsed_ms
    );
    for w in &s.report.warnings {
        println!(
            "  warning: {}",
            match w {
                ScanWarning::NoText => "no text was recognised, so nothing could be checked",
                ScanWarning::LowConfidence => "text was hard to read, some items may be missing",
                ScanWarning::TinyText => "text is very small, some items may be missing",
            }
        );
    }
    if let Some(out) = s.output {
        println!("  wrote {}", out.display());
    }
    match s.still_readable {
        Some(0) => println!("  re-scan of the result: no configured matches detected"),
        Some(n) => {
            println!("  re-scan of the result: {n} match(es) still readable, check the image")
        }
        None => {}
    }
}
