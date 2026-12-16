# scene_builder_cli

Command-line tool for SexLab Scene Builder: convert SLAL packs into ready-to-install SLSB
packs, generate FNIS behavior files, and convert Havok `.hkx` / XML. Everything the app does on
import and export is available here, so it is easy to script.

Run `scene_builder_cli --help` for every command and option, or `scene_builder_cli <COMMAND> --help`
for one command.

```text
scene_builder_cli [-q] <COMMAND>
```

| Command | What it does |
|---------|--------------|
| [`convert`](#convert) | Convert SLAL pack(s) into SLSB (or SLAL) packs |
| [`list`](#list) | List the SLAL packs found in a folder |
| [`behaviors`](#behaviors) | Generate `FNIS_*_Behavior.hkx` from FNIS AnimLists |
| [`hkx-to-xml`](#hkx-to-xml--xml-to-hkx) | Havok `.hkx` (SE or LE) to XML |
| [`xml-to-hkx`](#hkx-to-xml--xml-to-hkx) | Havok XML to SSE `.hkx` |

Global option: `-q, --quiet` prints only warnings and errors. Warnings and errors go to stderr,
everything else to stdout. The exit code is non-zero if anything failed.

## convert

```text
scene_builder_cli convert <INPUT> -o <DIR> [OPTIONS]
```

`INPUT` is a SLAL `.json`, a folder containing one or more SLAL packs, or an `.slsb.json`
project. A pack that fails does not stop the others; all failures are listed at the end.

| Option | Description |
|--------|-------------|
| `-o, --out <DIR>` | Folder to write the pack(s) into (created if missing). Required |
| `-f, --format <FORMAT>` | `slsb` (default), `slal` (legacy, linear scenes only) or `both` (written to `{pack}/SLSB` and `{pack}/SLAL`) |
| `-u, --unified` | Put every pack in one shared `SLSB Conversions` folder instead of one folder each |
| `-p, --pack <NAME>` | Only convert this pack from a folder. Name or file name; repeatable. Default: all |
| `--include-hkx` | Copy each event's animation `.hkx` into the pack. Needs a folder with `.hkx` files |
| `--hkx-dir <DIR>` | Extra folder to search for `.hkx` files (repeatable). A SLAL input's own folder is always searched. Events with no `.hkx` are reported as warnings |
| `--project-json` | Also write the project `.json` (SKSE/SexLab/Registry/Source) into SLSB packs |
| `--slate-dir <DIR>` | Insert tags from the SLATE logs in this folder (repeatable). No logs are read without it |
| `--no-enforce-official-tags` | Skip enforcing official tags (it can change tags the pack author chose) |
| `--no-improve-action-tags` | Skip improving action tags (it can add tags the pack doesn't list) |

The SLAL import options (`-p`, `--slate-dir`, `--no-*`) are ignored for `.slsb.json` input, and
`--project-json` is ignored with `-f slal`. The tag options are independent of each other.

```bash
# SLAL folder -> ready-to-install SLSB packs (one folder per pack)
scene_builder_cli convert ./packs -o ./out

# One shared folder, animations bundled, project .json included
scene_builder_cli convert ./packs -o ./out --unified --include-hkx --project-json

# Only some packs, with SLATE logs applied
scene_builder_cli convert ./packs -o ./out -p MyPack --slate-dir ./slate_logs

# Legacy SLAL output instead (linear scenes only)
scene_builder_cli convert MyPack.json -o ./out -f slal

# Skip tag improvement
scene_builder_cli convert ./packs -o ./out --no-improve-action-tags
```

## list

```text
scene_builder_cli list <INPUT>
```

Prints the SLAL packs found in a folder (use the names with `convert -p`). Given an
`.slsb.json`, it reports that it is an SLSB project.

## behaviors

```text
scene_builder_cli behaviors <INPUT>
```

Generates `FNIS_*_Behavior.hkx` for every `FNIS_*_List.txt` found under the folder `INPUT`, and
prints each file written.

## hkx-to-xml / xml-to-hkx

```text
scene_builder_cli hkx-to-xml <INPUT> [-o <PATH>]
scene_builder_cli xml-to-hkx <INPUT> [-o <PATH>]
```

`INPUT` is a single file or a folder (searched recursively). `hkx-to-xml` reads SE or LE `.hkx`;
`xml-to-hkx` writes SSE `.hkx`.

`-o, --out <PATH>` is the output file, or the output folder for folder input (the relative
layout is kept). Without it, each result is written next to its input.

```bash
scene_builder_cli hkx-to-xml ./animations -o ./xml
scene_builder_cli xml-to-hkx ./xml -o ./hkx
```

## Building

```bash
cargo run -p scene_builder_cli -- --help
./build-release.sh   # CLI ends up in target/dist/
```

See the [main README](../../README.md) for build requirements.
