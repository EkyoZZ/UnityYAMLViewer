## Batch PNG optimization

`pngopt [-all] <file-or-directory> [...]`

Scans only direct folder entries and processes duplicate paths once. Removes iTXt in place. Alpha is removed only from static 32-bit RGBA PNGs whose pixels all have alpha 255.

| Options | |
| --- | --- |
| `-all` | Include subdirectories, skipping symbolic links and junctions |
| `-h, --help` | Show help |
| `--` | Treat remaining arguments as paths |

### PowerShell examples

```powershell
.\unity_yaml_viewer.exe pngopt "a.png" "b.png" "Assets\UI"
```

```powershell
.\unity_yaml_viewer.exe pngopt -all "Assets\UI"
```

Result status: `alpha`, `itxt`, `both`, `unchanged`, `failed`.

## Batch nine-slice compaction

`slice9 <file-or-directory> [...] [options]`

Supports PNG, TGA, BMP and static WebP. Smaller results replace originals without backups. Supported single-Sprite .meta files can be updated. Use `--dry-run` to inspect plans first.

| Options | |
| --- | --- |
| `-r, --recursive` | Include subdirectories |
| `--preview` | Open up to 10 editable previews without automatic writes |
| `--dry-run` | Plan without writing files |
| `--center WxH` | Retained Stretch center, default 4x4 |
| `--repeat-count XxY` | Retained Repeat cycles, default 1x1 |
| `--direction auto / both / horizontal / vertical` | Compaction direction |
| `--mode auto / stretch / repeat` | Compaction treatment |
| `--no-preserve-edges` | Allow trimming transparent margins |
| `--no-align4` | Disable alignment to multiples of four |
| `--report FILE` | Save an additional JSON report to a new file |
| `-h, --help` | Show help |
| `--` | Treat remaining arguments as paths |

### PowerShell examples

```powershell
.\unity_yaml_viewer.exe slice9 "Assets\UI" -r --dry-run
```

```powershell
.\unity_yaml_viewer.exe slice9 "a.png" "b.png" --preview
```

## Opening files

Quote each path containing spaces or special characters.

```powershell
.\unity_yaml_viewer.exe "a.png" "Project Assets\b.prefab"
```

## Results and exit codes

`pngopt` and `slice9` print per-file JSON. Exit codes are 0 for no failures, 1 for file failures and 2 for argument or report errors. In PowerShell, use `Start-Process -Wait -PassThru` to wait and read the exit code.

## Batch Clip keyframe optimization

Overwrites in place by default, without backups. Accepts single files, multiple files and directories together. --recursive includes subdirectories; paths are deduplicated and links skipped. Optional --report-dir must be a new directory; default is a timestamped reports folder in the working directory. --output is a reports-only alias and no longer exports asset copies. Optional --in-place spells out the default. Tolerance defaults to 0.001, finite range 0–1000; input limit is 64 MiB.

Uses existing supported .anim position/scale and binary FBX optimization for all Takes with split-Clip statistics. Shared/unsupported curves remain unchanged. Writes and verifies a sibling temporary file, then rechecks source and metadata before replacement. All metadata and GUIDs remain unchanged; no reduction means no rewrite. Continues after individual failures without rolling back completed replacements.

report.json and UTF-8 BOM report.csv contain file/Clip key counts before/after, removed keys, errors, byte sizes and saved bytes (negative means growth). Do not sum overlapping Take/Clip rows or repeated CSV file metrics. Sizes exclude metadata. Stdout is a count summary. Exit codes: 0 success, 1 file failures with reports written, 2 argument/discovery/report error. In PowerShell wait with Start-Process -Wait -PassThru. Full limits: docs/command-line.md.

`clipopt <file-or-directory> [...] [--recursive] [--tolerance <number>] [--report-dir <new-directory>] [--export-dir <directory>]`

```powershell
.\unity_yaml_viewer.exe clipopt "Walk.anim"
```

```powershell
.\unity_yaml_viewer.exe clipopt "Walk.anim" "Hero.fbx" "Enemy.fbx"
```

```powershell
.\unity_yaml_viewer.exe clipopt "Assets\Animations" --recursive --tolerance 0.001 --report-dir "Reports\new-run"
```

Use --export-dir DIRECTORY to write copies and preserve source assets/sidecars. It conflicts with --in-place. The destination may exist; numbered filenames are never overwritten. Copied metadata omits its GUID for Unity to regenerate. --output still selects reports only.
