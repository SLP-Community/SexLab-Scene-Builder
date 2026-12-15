use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Args, CommandFactory, FromArgMatches, Parser, Subcommand, ValueEnum};
use log::{Log, error, info, warn};
use scene_builder_core::behavior_gen;
use scene_builder_core::behavior_gen::hkx;
use scene_builder_core::behavior_gen::hkx::index::{HkxIndex, find_unresolved_events};
use scene_builder_core::project::package::Package;
use scene_builder_core::project::slal::discovery;
use scene_builder_core::project::slal::import::SlalImportOptions;
use scene_builder_core::project::{ExportKind, ExportOptions, ExportReport};

/// Folder name the app uses for unified exports: `{out}/SLSB Conversions`.
const UNIFIED_DIR: &str = "SLSB Conversions";

#[derive(Parser)]
#[command(
    name = "scene_builder_cli",
    about = "CLI for SexLab Scene Builder",
    long_about = "Convert SLAL packs into ready-to-install SLSB packs.\n\n\
                  Every command takes its input as the first argument; `convert` writes to -o/--out.\n\
                  INPUT can be a SLAL .json or a folder with one or more SLAL packs."
)]
struct Cli {
    /// Only print warnings and errors
    #[arg(short, long, global = true)]
    quiet: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Convert SLAL pack(s) into SLSB pack(s) ready to install
    Convert {
        /// SLAL .json, or a folder containing SLAL packs (an .slsb.json project also works)
        input: PathBuf,
        /// Folder to write the pack(s) into (created if missing)
        #[arg(short, long, value_name = "DIR")]
        out: PathBuf,
        #[command(flatten)]
        import: ImportArgs,
        #[command(flatten)]
        output: OutputArgs,
    },
    /// List the SLAL packs found in a folder
    List {
        /// Folder containing SLAL packs
        input: PathBuf,
    },
    /// Generate FNIS_*_Behavior.hkx from the FNIS AnimLists under a folder
    Behaviors {
        /// Root folder containing FNIS_*_List.txt files
        input: PathBuf,
    },
    /// Convert Havok .hkx (SE or LE) to XML; accepts a file or a folder
    #[command(name = "hkx-to-xml")]
    HkxToXml {
        /// .hkx file, or a folder (searched recursively)
        input: PathBuf,
        /// Output file, or output folder for folder input (default: next to the input)
        #[arg(short, long, value_name = "PATH")]
        out: Option<PathBuf>,
    },
    /// Convert Havok XML to SSE .hkx; accepts a file or a folder
    #[command(name = "xml-to-hkx")]
    XmlToHkx {
        /// .xml file, or a folder (searched recursively)
        input: PathBuf,
        /// Output file, or output folder for folder input (default: next to the input)
        #[arg(short, long, value_name = "PATH")]
        out: Option<PathBuf>,
    },
}

/// Top-level help only lists the commands, so append every command's own usage and options.
/// Built from the clap definitions, so it can't drift from the real arguments.
fn command_overview(cmd: &clap::Command) -> String {
    let bin = cmd.get_name().to_string();
    let mut out = String::from("Command options (run `<COMMAND> --help` for details):\n");
    for sub in cmd.get_subcommands().filter(|s| s.get_name() != "help") {
        let mut sub = sub.clone().bin_name(format!("{bin} {}", sub.get_name()));
        let text = sub.render_help().to_string();
        out.push_str(&format!("\n== {} ==\n", sub.get_name()));
        for line in text.trim_end().lines() {
            if line.is_empty() {
                out.push('\n');
            } else {
                out.push_str(&format!("  {line}\n"));
            }
        }
    }
    out
}

fn parse_cli() -> Cli {
    let cmd = Cli::command();
    let overview = command_overview(&cmd);
    let matches = cmd
        .after_help(overview.clone())
        .after_long_help(overview)
        .get_matches();
    Cli::from_arg_matches(&matches).unwrap_or_else(|e| e.exit())
}

/// Options for reading SLAL input. Ignored for `.slsb.json` input.
#[derive(Args)]
struct ImportArgs {
    /// Only use this pack from a folder (name or file name, repeatable; default: all packs)
    #[arg(short, long = "pack", value_name = "NAME")]
    packs: Vec<String>,
    /// Insert tags from the SLATE logs in this folder (repeatable); no logs are read without it
    #[arg(long = "slate-dir", value_name = "DIR")]
    slate_dirs: Vec<PathBuf>,
    /// Skip enforcing official tags (it can change tags the pack author chose)
    #[arg(long)]
    no_enforce_official_tags: bool,
    /// Skip improving action tags (it can add tags the pack doesn't list)
    #[arg(long)]
    no_improve_action_tags: bool,
}

impl ImportArgs {
    fn options(&self) -> Result<SlalImportOptions, String> {
        for d in &self.slate_dirs {
            if !d.is_dir() {
                return Err(format!("--slate-dir {} is not a directory", d.display()));
            }
        }
        Ok(SlalImportOptions {
            extra_slate_dirs: self.slate_dirs.clone(),
            enforce_official_tags: !self.no_enforce_official_tags,
            apply_slate: !self.slate_dirs.is_empty(),
            improve_action_tags: !self.no_improve_action_tags,
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Format {
    /// SexLab P+ project (default)
    Slsb,
    /// Legacy SLAL (linear scenes only)
    Slal,
    /// Both; written to {pack}/SLSB and {pack}/SLAL
    Both,
}

impl From<Format> for ExportKind {
    fn from(f: Format) -> Self {
        match f {
            Format::Slsb => ExportKind::SLSB,
            Format::Slal => ExportKind::SLAL,
            Format::Both => ExportKind::Both,
        }
    }
}

#[derive(Args)]
struct OutputArgs {
    /// Pack type to write
    #[arg(short, long, value_enum, default_value_t = Format::Slsb)]
    format: Format,
    /// Put every pack in one shared "SLSB Conversions" folder instead of one folder each
    #[arg(short, long)]
    unified: bool,
    /// Copy each event's animation .hkx into the pack
    #[arg(long)]
    include_hkx: bool,
    /// Extra folder to search for .hkx files (repeatable). A SLAL input's own folder is
    /// always searched. Events with no .hkx are reported as warnings.
    #[arg(long = "hkx-dir", value_name = "DIR")]
    hkx_dirs: Vec<PathBuf>,
    /// Also write the project .json (SKSE/SexLab/Registry/Source) into SLSB packs
    #[arg(long)]
    project_json: bool,
}

struct PackRef {
    path: PathBuf,
    name: String,
}

impl PackRef {
    fn new(path: PathBuf) -> Self {
        let stem = file_stem(&path);
        let name = discovery::slal_pack_display_name(&path).unwrap_or(stem);
        PackRef { path, name }
    }
}

enum Source {
    Slal {
        packs: Vec<PackRef>,
        hkx_roots: Vec<PathBuf>,
    },
    Project(PackRef),
}

fn file_stem(path: &Path) -> String {
    path.file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn has_ext(path: &Path, ext: &str) -> bool {
    path.extension().is_some_and(|e| e.eq_ignore_ascii_case(ext))
}

fn is_slal_json(path: &Path) -> bool {
    let Ok(file) = fs::File::open(path) else {
        return false;
    };
    serde_json::from_reader::<_, serde_json::Value>(std::io::BufReader::new(file))
        .ok()
        .is_some_and(|v| v.get("animations").is_some_and(|a| a.is_array()))
}

fn classify(input: &Path, wanted: &[String]) -> Result<Source, String> {
    if input.is_dir() {
        let paths = discovery::find_all_slal_jsons(input)?;
        let packs: Vec<PackRef> = paths.into_iter().map(PackRef::new).collect();
        return Ok(Source::Slal {
            packs: select_packs(packs, wanted)?,
            hkx_roots: vec![input.to_path_buf()],
        });
    }
    if !input.is_file() {
        return Err(format!("{} does not exist", input.display()));
    }
    if !has_ext(input, "json") {
        return Err(format!(
            "{} is not a .json file or a folder",
            input.display()
        ));
    }
    let is_project_name = input
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.to_ascii_lowercase().ends_with(".slsb.json"));
    if !is_project_name && is_slal_json(input) {
        return Ok(Source::Slal {
            packs: vec![PackRef::new(input.to_path_buf())],
            hkx_roots: discovery::resolve_pack_root(input).into_iter().collect(),
        });
    }
    Ok(Source::Project(PackRef::new(input.to_path_buf())))
}

fn select_packs(packs: Vec<PackRef>, wanted: &[String]) -> Result<Vec<PackRef>, String> {
    if wanted.is_empty() {
        return Ok(packs);
    }
    for w in wanted {
        let hit = packs
            .iter()
            .any(|p| p.name.eq_ignore_ascii_case(w) || file_stem(&p.path).eq_ignore_ascii_case(w));
        if !hit {
            let known: Vec<&str> = packs.iter().map(|p| p.name.as_str()).collect();
            return Err(format!("no pack named `{w}`. Found: {}", known.join(", ")));
        }
    }
    Ok(packs
        .into_iter()
        .filter(|p| {
            wanted.iter().any(|w| {
                p.name.eq_ignore_ascii_case(w) || file_stem(&p.path).eq_ignore_ascii_case(w)
            })
        })
        .collect())
}

/// A failing pack doesn't stop the others; the final error lists all failures.
fn each_package(
    source: &Source,
    import: &ImportArgs,
    mut f: impl FnMut(&PackRef, Package) -> Result<(), String>,
) -> Result<(), String> {
    let options = import.options()?;
    let refs: Vec<&PackRef> = match source {
        Source::Slal { packs, .. } => packs.iter().collect(),
        Source::Project(p) => vec![p],
    };
    let total = refs.len();
    let mut failures: Vec<String> = Vec::new();

    for (i, r) in refs.iter().enumerate() {
        if total > 1 {
            info!("[{}/{}] {}", i + 1, total, r.name);
        }
        let loaded = match source {
            Source::Slal { .. } => Package::import_slal_pack_with(r.path.clone(), None, &options),
            Source::Project(_) => fs::File::open(&r.path)
                .map_err(|e| e.to_string())
                .and_then(Package::from_file),
        };
        if let Err(e) = loaded.and_then(|pkg| f(r, pkg)) {
            error!("{}: {e}", r.name);
            failures.push(format!("{}: {e}", r.name));
        }
    }

    if failures.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "{} of {} pack(s) failed:\n  {}",
            failures.len(),
            total,
            failures.join("\n  ")
        ))
    }
}

fn index_hkx_roots(roots: &[PathBuf]) -> Result<HkxIndex, String> {
    let index = HkxIndex::new();
    for root in roots {
        if !root.is_dir() {
            return Err(format!("{} is not a directory", root.display()));
        }
        let n = index.add_dir_blocking(root, true);
        info!("Indexed {n} .hkx file(s) under {}", root.display());
    }
    Ok(index)
}

fn warn_unresolved_hkx(project: &Package, index: &HkxIndex) {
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
        "Warning: {} event(s) have no matching .hkx in the searched folder(s):",
        missing.len()
    );
    for (event, count, first_at) in missing.values() {
        warn!("  {event}  ({count}x, first: {first_at})");
    }
}

fn convert(
    input: PathBuf,
    out: PathBuf,
    import: ImportArgs,
    args: OutputArgs,
) -> Result<(), String> {
    let source = classify(&input, &import.packs)?;
    let kind: ExportKind = args.format.into();
    if args.project_json && args.format == Format::Slal {
        warn!("--project-json only applies to SLSB packs; ignoring it");
    }

    // A SLAL input's own folder is always searched, like in the app.
    let mut roots = args.hkx_dirs.clone();
    if let Source::Slal { hkx_roots, .. } = &source {
        roots.extend(hkx_roots.iter().cloned());
    }
    if args.include_hkx && roots.is_empty() {
        return Err("--include-hkx needs a folder with .hkx files: add --hkx-dir <DIR>".into());
    }
    let wants_index = args.include_hkx || !args.hkx_dirs.is_empty();
    let index = if wants_index {
        Some(index_hkx_roots(&roots)?)
    } else {
        None
    };

    let opts = ExportOptions {
        include_hkx: if args.include_hkx {
            index.clone()
        } else {
            None
        },
        include_slsb_json: args.project_json,
    };

    fs::create_dir_all(&out).map_err(|e| format!("cannot create {}: {e}", out.display()))?;
    let shared_root = args.unified.then(|| out.join(UNIFIED_DIR));
    let mut report = ExportReport::default();
    let mut exported = 0usize;

    let result = each_package(&source, &import, |_, pkg| {
        if let Some(index) = &index {
            warn_unresolved_hkx(&pkg, index);
        }
        let root = match &shared_root {
            Some(shared) => shared.clone(),
            None => pkg.resolve_export_paths(&out, kind).0,
        };
        report.merge(pkg.export_into(&root, kind, &opts)?);
        exported += 1;
        println!("Converted {} -> {}", pkg.pack_name, root.display());
        Ok(())
    });

    if args.include_hkx {
        println!("Included {} animation .hkx file(s)", report.hkx_copied);
        if !report.hkx_missing.is_empty() {
            println!("No .hkx found for {} event(s)", report.hkx_missing.len());
        }
    }
    if exported > 1 {
        println!(
            "Converted {exported} pack(s) to {}",
            shared_root.as_deref().unwrap_or(&out).display()
        );
    }
    result
}

fn list(input: PathBuf) -> Result<(), String> {
    match classify(&input, &[])? {
        Source::Slal { packs, .. } => {
            println!("{} pack(s) found:", packs.len());
            for p in &packs {
                println!("  {}  ({})", p.name, p.path.display());
            }
        }
        Source::Project(p) => println!("{} is an SLSB project ({})", p.path.display(), p.name),
    }
    Ok(())
}

fn behaviors(input: PathBuf) -> Result<(), String> {
    if !input.is_dir() {
        return Err(format!("{} is not a directory", input.display()));
    }
    let paths = behavior_gen::generate_behaviors_under(&input).map_err(|e| e.to_string())?;
    println!("Generated {} behavior file(s)", paths.len());
    for p in paths {
        println!("  {}", p.display());
    }
    Ok(())
}

fn collect_with_ext(dir: &Path, ext: &str, acc: &mut Vec<PathBuf>) -> Result<(), String> {
    for entry in fs::read_dir(dir).map_err(|e| e.to_string())? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.is_dir() {
            collect_with_ext(&path, ext, acc)?;
        } else if has_ext(&path, ext) {
            acc.push(path);
        }
    }
    Ok(())
}

fn convert_files(
    input: PathBuf,
    out: Option<PathBuf>,
    from_ext: &str,
    to_ext: &str,
    convert_one: impl Fn(&Path, &Path) -> Result<(), String>,
) -> Result<(), String> {
    if input.is_dir() {
        let mut files = Vec::new();
        collect_with_ext(&input, from_ext, &mut files)?;
        files.sort();
        if files.is_empty() {
            return Err(format!("no .{from_ext} files under {}", input.display()));
        }
        let mut failed = 0usize;
        for f in &files {
            let target = match &out {
                Some(dir) => {
                    let rel = f.strip_prefix(&input).unwrap_or(f);
                    let t = dir.join(rel).with_extension(to_ext);
                    if let Some(parent) = t.parent() {
                        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
                    }
                    t
                }
                None => f.with_extension(to_ext),
            };
            match convert_one(f, &target) {
                Ok(()) => println!("Wrote {}", target.display()),
                Err(e) => {
                    failed += 1;
                    error!("{}: {e}", f.display());
                }
            }
        }
        return if failed == 0 {
            Ok(())
        } else {
            Err(format!("{failed} of {} file(s) failed", files.len()))
        };
    }

    if !input.is_file() || !has_ext(&input, from_ext) {
        return Err(format!(
            "{} is not an existing .{from_ext} file",
            input.display()
        ));
    }
    let target = match out {
        Some(o) if o.is_dir() => {
            o.join(input.file_name().unwrap_or_default()).with_extension(to_ext)
        }
        Some(o) => o,
        None => input.with_extension(to_ext),
    };
    convert_one(&input, &target)?;
    println!("Wrote {}", target.display());
    Ok(())
}

/// Warnings and errors go to stderr, everything else to stdout.
struct StdoutLogger;

impl Log for StdoutLogger {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        metadata.level() <= log::max_level()
    }

    fn log(&self, record: &log::Record) {
        if !self.enabled(record.metadata()) {
            return;
        }
        if record.level() <= log::Level::Warn {
            eprintln!("{}", record.args());
        } else {
            println!("{}", record.args());
        }
    }

    fn flush(&self) {}
}

fn init_logging(quiet: bool) {
    static LOGGER: StdoutLogger = StdoutLogger;
    let _ = log::set_logger(&LOGGER);
    log::set_max_level(if quiet {
        log::LevelFilter::Warn
    } else {
        log::LevelFilter::Info
    });
}

fn main() -> ExitCode {
    let cli = parse_cli();
    init_logging(cli.quiet);

    let result = match cli.command {
        Commands::Convert {
            input,
            out,
            import,
            output,
        } => convert(input, out, import, output),
        Commands::List { input } => list(input),
        Commands::Behaviors { input } => behaviors(input),
        Commands::HkxToXml { input, out } => convert_files(input, out, "hkx", "xml", |i, o| {
            hkx::conv::hkx_file_to_xml(i, o)
                .map(|_| ())
                .map_err(|e| e.to_string())
        }),
        Commands::XmlToHkx { input, out } => convert_files(input, out, "xml", "hkx", |i, o| {
            hkx::conv::xml_file_to_hkx(i, o)
                .map(|_| ())
                .map_err(|e| e.to_string())
        }),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Error: {e}");
            ExitCode::FAILURE
        }
    }
}
