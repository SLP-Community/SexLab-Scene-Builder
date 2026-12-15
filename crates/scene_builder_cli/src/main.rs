use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use log::{Log, info, warn};
use scene_builder_core::behavior_gen;
use scene_builder_core::behavior_gen::hkx;
use scene_builder_core::behavior_gen::hkx::index::{HkxIndex, find_unresolved_events};
use scene_builder_core::project::ExportOptions;
use scene_builder_core::project::package::Package;
use scene_builder_core::project::slal::import::SlalImportOptions;

#[derive(Parser)]
#[command(
    name = "scene_builder_cli",
    about = "CLI for SLSB",
    long_about = "Can convert and serialize traditional SLAL packs to SLSB."
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Convert a SLAL JSON pack to an SLSB project
    Convert {
        #[arg(short = 'i', long = "in")]
        in_path: PathBuf,
        #[arg(short = 'o', long = "out")]
        out_dir: PathBuf,
        #[arg(long = "slate-dir")]
        slate_dirs: Vec<PathBuf>,
    },
    /// Build/compile an SLSB project
    Build {
        #[arg(short = 'i', long = "in")]
        in_path: PathBuf,
        #[arg(short = 'o', long = "out")]
        out_dir: PathBuf,
        /// Also write SLAnims/json SLAL registration (linear scenes only)
        #[arg(long)]
        slal: bool,
        /// Folder (searched recursively) holding the animation .hkx files; may be repeated.
        /// When given, events with no matching .hkx are reported as warnings.
        #[arg(long = "hkx-root")]
        hkx_roots: Vec<PathBuf>,
        #[arg(long = "include-hkx", requires = "hkx_roots")]
        include_hkx: bool,
        #[arg(long = "include-slsb-json")]
        include_slsb_json: bool,
    },
    /// Export classic SLAL JSON from an SLSB project (refuses branching scenes)
    #[command(name = "export-slal")]
    ExportSLAL {
        #[arg(short = 'i', long = "in")]
        in_path: PathBuf,
        #[arg(short = 'o', long = "out")]
        out_dir: PathBuf,
        /// Folder (searched recursively) holding the animation .hkx files; may be repeated.
        /// When given, events with no matching .hkx are reported as warnings.
        #[arg(long = "hkx-root")]
        hkx_roots: Vec<PathBuf>,
        #[arg(long = "include-hkx", requires = "hkx_roots")]
        include_hkx: bool,
    },
    /// Generate FNIS_*_Behavior.hkx from FNIS AnimLists under a folder
    #[command(name = "generate-behaviors")]
    GenerateBehaviors {
        /// Root folder containing FNIS_*_List.txt files
        #[arg(short = 'i', long = "in")]
        in_path: PathBuf,
    },
    /// Convert a Havok XML file to an SSE .hkx
    #[command(name = "xml-to-hkx")]
    XmlToHkx {
        /// Input .xml file
        #[arg(short = 'i', long = "in")]
        in_path: PathBuf,
        /// Output .hkx file (default: next to the input, same name)
        #[arg(short = 'o', long = "out")]
        out_path: Option<PathBuf>,
    },
    /// Convert a .hkx file (SE or LE) to Havok XML
    #[command(name = "hkx-to-xml")]
    HkxToXml {
        /// Input .hkx file
        #[arg(short = 'i', long = "in")]
        in_path: PathBuf,
        /// Output .xml file (default: next to the input, same name)
        #[arg(short = 'o', long = "out")]
        out_path: Option<PathBuf>,
    },
}

/// Check that `in_path` is an existing `.json` file and `out_dir` an existing directory.
fn validate_io(in_path: &Path, out_dir: &Path, what: &str) -> Result<(), String> {
    if !in_path.is_file() || in_path.extension().unwrap_or_default() != "json" {
        return Err(format!("{what} is invalid"));
    }
    if !out_dir.is_dir() {
        return Err("output dir is invalid".to_string());
    }
    Ok(())
}

fn convert(in_path: PathBuf, out_dir: PathBuf, slate_dirs: Vec<PathBuf>) -> Result<(), String> {
    validate_io(&in_path, &out_dir, "input slal file")?;

    let mut out_path = out_dir;
    out_path.push(in_path.file_stem().unwrap());
    out_path.set_extension("slsb.json");
    println!("Converting {} to {}", in_path.display(), out_path.display());

    let options = SlalImportOptions {
        extra_slate_dirs: slate_dirs,
        fix_tags: true,
        apply_slate: true,
    };
    let mut project = Package::import_slal_pack_with(in_path, None, &options)?;
    project.write(out_path)
}

fn index_hkx_roots(hkx_roots: &[PathBuf]) -> Result<Option<HkxIndex>, String> {
    if hkx_roots.is_empty() {
        return Ok(None);
    }
    let index = HkxIndex::new();
    for root in hkx_roots {
        if !root.is_dir() {
            return Err(format!("--hkx-root {} is not a directory", root.display()));
        }
        let n = index.add_dir_blocking(root, true);
        info!("Indexed {n} .hkx file(s) under {}", root.display());
    }
    Ok(Some(index))
}

/// Warns about each position event with no `.hkx` in the index. Never fails the export.
fn warn_unresolved_hkx(project: &Package, index: Option<&HkxIndex>) {
    let Some(index) = index else {
        return;
    };

    // One line per distinct stem, not per use.
    let mut missing: BTreeMap<String, (String, usize, String)> = BTreeMap::new();
    for u in find_unresolved_events(project, index) {
        let place = format!("{} / {} / position {}", u.scene, u.stage, u.position + 1);
        missing
            .entry(u.key)
            .and_modify(|(_, count, _)| *count += 1)
            .or_insert((u.event, 1, place));
    }
    if missing.is_empty() {
        info!("All position events resolve to an .hkx file");
        return;
    }
    warn!(
        "Warning: {} event(s) have no matching .hkx under the --hkx-root folder(s):",
        missing.len()
    );
    for (event, count, first_at) in missing.values() {
        warn!("  {event}  ({count}x, first: {first_at})");
    }
}

fn build(
    in_path: PathBuf,
    out_dir: PathBuf,
    with_slal: bool,
    hkx_roots: &[PathBuf],
    include_hkx: bool,
    include_slsb_json: bool,
) -> Result<(), String> {
    validate_io(&in_path, &out_dir, "input project file")?;

    let file = std::fs::File::open(&in_path).map_err(|e| e.to_string())?;
    let project = Package::from_file(file)?;
    let index = index_hkx_roots(hkx_roots)?;
    warn_unresolved_hkx(&project, index.as_ref());
    let opts = ExportOptions {
        include_hkx: if include_hkx { index } else { None },
        include_slsb_json,
    };
    project.build(out_dir.clone(), &opts).map_err(|e| e.to_string())?;
    if with_slal {
        project.write_slal_pack(&out_dir.join("SLAL"), &opts)?;
    }
    Ok(())
}

fn export_slal(
    in_path: PathBuf,
    out_dir: PathBuf,
    hkx_roots: &[PathBuf],
    include_hkx: bool,
) -> Result<(), String> {
    validate_io(&in_path, &out_dir, "input project file")?;

    let file = std::fs::File::open(&in_path).map_err(|e| e.to_string())?;
    let project = Package::from_file(file)?;
    let index = index_hkx_roots(hkx_roots)?;
    warn_unresolved_hkx(&project, index.as_ref());
    let opts = ExportOptions {
        include_hkx: if include_hkx { index } else { None },
        ..Default::default()
    };
    project.write_slal_pack(&out_dir, &opts).map(|_| ())
}

fn generate_behaviors(in_path: PathBuf) -> Result<(), String> {
    if !in_path.is_dir() {
        return Err("input dir is invalid".to_string());
    }
    let paths = behavior_gen::generate_behaviors_under(&in_path).map_err(|e| e.to_string())?;
    println!("Generated {} behavior file(s)", paths.len());
    for p in paths {
        println!("  {}", p.display());
    }
    Ok(())
}

fn hkx_to_xml(in_path: PathBuf, out_path: Option<PathBuf>) -> Result<(), String> {
    if !in_path.is_file() || !in_path.extension().is_some_and(|e| e.eq_ignore_ascii_case("hkx")) {
        return Err("input is not an existing .hkx file".to_string());
    }
    let out = out_path.unwrap_or_else(|| in_path.with_extension("xml"));
    hkx::conv::hkx_file_to_xml(&in_path, &out).map_err(|e| e.to_string())?;
    println!("Wrote {}", out.display());
    Ok(())
}

fn xml_to_hkx(in_path: PathBuf, out_path: Option<PathBuf>) -> Result<(), String> {
    if !in_path.is_file() || !in_path.extension().is_some_and(|e| e.eq_ignore_ascii_case("xml")) {
        return Err("input is not an existing .xml file".to_string());
    }
    let out = out_path.unwrap_or_else(|| in_path.with_extension("hkx"));
    hkx::conv::xml_file_to_hkx(&in_path, &out).map_err(|e| e.to_string())?;
    println!("Wrote {}", out.display());
    Ok(())
}

/// Print library `log` records to stdout so CLI users see similar progress output.
struct StdoutLogger;

impl Log for StdoutLogger {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        metadata.level() <= log::Level::Info
    }

    fn log(&self, record: &log::Record) {
        if self.enabled(record.metadata()) {
            println!("{}", record.args());
        }
    }

    fn flush(&self) {}
}

fn init_logging() {
    static LOGGER: StdoutLogger = StdoutLogger;
    let _ = log::set_logger(&LOGGER);
    log::set_max_level(log::LevelFilter::Info);
}

fn main() -> ExitCode {
    init_logging();
    let cli = Cli::parse();
    let result = match cli.command {
        Commands::Convert {
            in_path,
            out_dir,
            slate_dirs,
        } => convert(in_path, out_dir, slate_dirs),
        Commands::Build {
            in_path,
            out_dir,
            slal,
            hkx_roots,
            include_hkx,
            include_slsb_json,
        } => build(
            in_path,
            out_dir,
            slal,
            &hkx_roots,
            include_hkx,
            include_slsb_json,
        ),
        Commands::ExportSLAL {
            in_path,
            out_dir,
            hkx_roots,
            include_hkx,
        } => export_slal(in_path, out_dir, &hkx_roots, include_hkx),
        Commands::GenerateBehaviors { in_path } => generate_behaviors(in_path),
        Commands::HkxToXml { in_path, out_path } => hkx_to_xml(in_path, out_path),
        Commands::XmlToHkx { in_path, out_path } => xml_to_hkx(in_path, out_path),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Error: {e}");
            ExitCode::FAILURE
        }
    }
}
