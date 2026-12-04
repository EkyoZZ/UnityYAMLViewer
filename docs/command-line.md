# 命令行参考 / Command-line reference

[返回首页 / Back to README](../README.md) · [使用指南 / User guide](user-guide.md)

## PNG 批量优化 / Batch PNG optimization

`pngopt [-all] <file-or-directory> [...]`

```powershell
.\unity_yaml_viewer.exe pngopt "a.png" "b.png" "D:\Project\Assets\UI"
.\unity_yaml_viewer.exe pngopt -all "D:\Project\Assets\UI"
.\unity_yaml_viewer.exe pngopt --help
```

`pngopt` 支持混传多个 PNG 和目录，默认只扫描目录这一层并对重复路径去重。加 `-all` 可扫描子目录，跳过符号链接和目录联接。原位移除 iTXt 元信息。只有所有像素 Alpha 均为 255 的静态 32 位 RGBA PNG 才会移除 Alpha。批量写入无备份，单个路径失败后继续处理其余路径。

`pngopt` accepts multiple PNG files and folders together. It scans direct folder entries by default and deduplicates paths. Add `-all` to include subdirectories. Symbolic links and junctions are skipped. It removes iTXt in place and strips Alpha only from static 32-bit RGBA PNGs whose pixels all have alpha 255. It writes without backups and continues after individual path failures.

标准输出为 JSON，`summary` 是分类计数，`files` 是逐文件记录。状态为 `alpha`、`itxt`、`both`、`unchanged` 或 `failed`，失败记录包含 `reason`。退出码为 0（无失败）、1（有失败）或 2（参数错误）。

Stdout contains JSON with counts in `summary` and per-file results in `files`. Status values are `alpha`, `itxt`, `both`, `unchanged` and `failed`. Failures include a `reason`. Exit codes are 0 for no failures, 1 for path failures and 2 for argument errors.

## 命令行图片精简 / Command-line image compaction

`slice9 <file-or-directory> [...] [options]`

主窗口顶部“格式支持”右侧的“指令查看”打开独立用法窗口，以 Markdown 显示，可逐个复制代码块或复制英文指令说明；文件菜单不重复提供入口。也可使用 `--help` 或 `slice9 --help`。默认命令行无窗口执行，不转发给已打开的 GUI；--preview 则打开或转发到 GUI。

The **Commands** button beside **Format Support** opens a separate Markdown reference window with individually copyable code blocks and a button to copy the English command help. It is not duplicated in the File menu. `--help` and `slice9 --help` show the same reference. CLI jobs run headlessly, independently of the GUI instance, except --preview which opens or forwards to the GUI.

```powershell
# 单张 / Single image
.\unity_yaml_viewer.exe slice9 "button.png"
# 多张 / Multiple images
.\unity_yaml_viewer.exe slice9 "a.png" "b.png"
# 当前目录层 / Directory, immediate files
.\unity_yaml_viewer.exe slice9 "D:\Project\Assets\UI"
# 子目录 / Recursive
.\unity_yaml_viewer.exe slice9 "D:\Project\Assets\UI" -r
# 只计算，不修改 / Plan only
.\unity_yaml_viewer.exe slice9 "D:\Project\Assets\UI" -r --dry-run
# 自定义中心、报告 / Custom center and report
.\unity_yaml_viewer.exe slice9 "button.png" --center 8x4 --report "result.json"
```

默认会**原位覆盖，不创建备份**：精确 RGBA 自动比较方向和 Stretch / Repeat，中心 4×4，循环倍数 1×1，保留透明边缘并对齐 4 倍数。仅输出面积减少时替换；无收益保持图片和 meta 不变。有可读受支持的单 Sprite `.meta` 时同步 Border / Full Rect 并保留 GUID；缺失 / 不可读时仅处理图片且不创建 meta，可读但不支持则该图片失败。补白按两侧分配、奇数多加右 / 下，不计入 Border。单张失败继续批次，路径去重，跳过符号链接和不支持文件。仅支持 PNG / TGA / BMP / 静态 WebP，动画报错。

Defaults **overwrite in place without backups**: exact RGBA automatic axis and Stretch / Repeat selection, retained center 4×4, cycle multiples 1×1, transparent-edge preservation and alignment to four. Only smaller output areas are written; no savings leaves image and meta unchanged. Readable supported single-Sprite metadata gets Border / Full Rect updates preserving GUID. Missing/unreadable metadata is not created; readable unsupported metadata fails that image. Balanced padding, with odd extras right/bottom, is excluded from Border. Processing continues after individual failures, deduplicates paths and skips symbolic links/unsupported files. Supported formats: PNG / TGA / BMP / static WebP; animations fail.

| 参数 / Option | 用途 / Behavior |
|---|---|
| `-r`, `--recursive` | 包含子目录 / Include subdirectories |
| `--dry-run` | 不写图片或 meta / No image or meta writes |
| `--center WxH` | 拉伸中心尺寸 / Stretch retained center |
| `--repeat-count XxY` | 重复保留倍数 / Repeat retained cycles |
| `--direction auto\|both\|horizontal\|vertical` | 指定方向 / Axis constraint |
| `--mode auto\|stretch\|repeat` | 指定处理方式 / Treatment constraint |
| `--no-preserve-edges` | 允许裁透明外圈 / Allow transparent-margin trimming |
| `--no-align4` | 取消 4 倍数对齐 / Disable alignment |
| `--report FILE` | 另写 JSON 报告，仅新文件 / Also write JSON; refuses existing files |
| `--` | 后续参数均按路径 / Remaining arguments are paths |

JSON 标准输出包含逐文件结果、原因、尺寸、节省面积、补白、Border、meta 写入状态与分类计数；退出码 0 无失败，1 文件失败，2 参数或报告错误。报告不会覆盖已有文件，写入失败可能发生在部分资源已处理之后，批次不提供整体回滚。Windows GUI EXE 在 PowerShell 中需要可靠等待 / 获取退出码时使用：

JSON stdout includes per-file results, reasons, sizes, saved area, padding, Border, metadata status and summary counts. Exit codes: 0 no failures, 1 file failures, 2 argument/report errors. Reports never overwrite existing files; report writes can fail after some assets were processed. Batches are not atomic. To reliably wait for the Windows GUI executable and retrieve its exit code in PowerShell:

```powershell
$p = Start-Process -FilePath ".\unity_yaml_viewer.exe" -ArgumentList 'slice9 "D:\Project\Assets\UI" -r --dry-run' -Wait -PassThru -NoNewWindow -RedirectStandardOutput "slice9-result.json" -RedirectStandardError "slice9-errors.txt"
$p.ExitCode
```
### 打开文件与路径引号 / Opening files and quoting paths

```powershell
# 单个 / Single
.\unity_yaml_viewer.exe a.png
# 批量 / Multiple
.\unity_yaml_viewer.exe a.png b.prefab c.mat
# 有空格：每个路径分别加引号 / Quote each path with spaces
.\unity_yaml_viewer.exe "D:\UI Images\a.png" "D:\My Assets\b.prefab"
```

路径不含空格或命令行特殊字符时，可不加引号；包含空格或 shell 特殊字符时应加引号。示例统一使用双引号方便复制，但转义规则由调用的 shell 决定；PowerShell 路径包含字面量 `$` 或反引号时，优先使用单引号，避免双引号内插值。

Quotes are optional for simple paths without spaces or shell-special characters. Quote each path containing such characters separately. Examples use double quotes for copying, but escaping is shell-specific; in PowerShell, prefer single quotes for literal paths containing `$` or backticks to avoid interpolation.

### 自动裁剪预览 / Automatic compaction preview

```powershell
.\unity_yaml_viewer.exe slice9 "a.png" "b.png" --preview
.\unity_yaml_viewer.exe slice9 "D:\Project\Assets\UI" -r --preview
```

`--preview` 打开 GUI 页签和独立九宫格窗口，并执行自动识别，**不自动修改图片或 meta**。用户可修改所有原有设置、重新识别、另存为、确认原位替换或直接关闭；原本对不支持格式 / meta / 尚未完成计算的限制仍保留。

每次请求按路径去重，最多取前 10 张（规范化路径排序）；当前进程的预览总数最多 10 个，包括手动打开的窗口。已打开的预览直接唤醒，不重置用户设置；超出的图片不排队、不自动修改，提示未打开数量。关闭窗口后可再次调用打开更多。已有主窗口时转发到该窗口，主界面用多个页签，预览之间相互独立，切换页签不停止其他预览。

预览支持 `-r`、`--center`、`--repeat-count`、透明边缘和对齐选项，但启动时统一自动选择方向与处理方式；不能与 `--dry-run`、`--report` 或显式 `--direction` / `--mode` 一起使用，打开后仍可在窗口手动切换方向与处理方式。十张大图可能占用较多内存。

`--preview` opens GUI tabs and native nine-slice windows with automatic detection, **without automatically changing images or metadata**. All editor controls remain available: adjust settings, detect again, save as, confirm replacement or close without changes. Existing format/metadata and calculation-state restrictions still apply.

Paths are deduplicated and sorted; each request selects at most the first 10. A process can have at most 10 preview windows, including manually opened ones. Existing previews are focused without resetting edits. Excess images are reported and neither queued nor modified; close windows and invoke again to open more. Requests forward to an existing main window. Files use tabs in the main window; their independent previews keep updating across tab switches.

Preview supports recursion, retained center/cycles, edge and alignment options, but initially chooses axes and treatment automatically. It cannot combine with `--dry-run`, `--report` or explicit `--direction` / `--mode`; those controls remain editable inside the window. Ten large images can consume substantial memory.

九宫格 4 倍数对齐：精简方向在中心循环区保留或补齐像素；未精简方向只在外侧补透明，Border 为 0。外补奇数像素多出部分放右 / 下，保留透明边缘选项继续生效。

Nine-slice alignment to 4 retains or repeats pixels in the compacted center. Inactive axes receive transparent outer padding with zero Border. Odd extra pixels go right / bottom; the preserve-transparent-edges option still applies.

Stretch 中心仅补齐所差的 1 / 2 / 3 像素；Repeat 仅补完整周期，若无法与固定边框共同对齐则外补透明。

Stretch adds only the missing 1 / 2 / 3 center pixels. Repeat adds whole cycles; if fixed borders prevent alignment, transparent outer padding is used.

Repeat 对齐后该方向尺寸必须小于原尺寸；否则保留该方向原像素与尺寸，不强制对齐到 4 的倍数。

After Repeat alignment, each compacted axis must be smaller than its original size. Otherwise its original pixels and size are retained, without forcing alignment to 4.

Stretch 为 4 倍数对齐多保留的 1～3 像素计入右 / 下 Border，可拉伸中心仍为设定值（默认 4 像素）。

Stretch assigns the extra 1–3 alignment pixels to the right / bottom Border; the stretchable center stays at its configured size (4 pixels by default).

## Clip 关键帧批量优化 / Batch Clip keyframe optimization

`clipopt <file-or-directory> [...] [--recursive] [--tolerance <number>] [--report-dir <new-directory>] [--export-dir <directory>]`

**默认原位替换，不创建备份。** 支持单文件、多文件和目录三种输入，可混传多个 `.anim`、多个 FBX 和目录；无窗口执行，不转发到已有 GUI。文件菜单批量入口使用相同流程，执行前显示左侧“取消”、右侧“确定”的覆盖确认。

**Overwrites in place by default, without backups.** Accepts a single file, multiple files or directories, including mixed `.anim`, FBX and directory paths. Runs headlessly without forwarding to an existing GUI. The File menu batch tool uses the same pipeline and asks for overwrite confirmation, with Cancel on the left and Confirm on the right.

```powershell
# 单文件 / Single file
.\unity_yaml_viewer.exe clipopt "Assets\Walk.anim"
# 多文件，含多个 FBX / Multiple files including multiple FBX files
.\unity_yaml_viewer.exe clipopt "Assets\Walk.anim" "Assets\Hero.fbx" "Assets\Enemy.FBX"
# 目录当前层 / Immediate directory entries
.\unity_yaml_viewer.exe clipopt "D:\Project\Assets\Animations"
# 递归并指定报告目录 / Recursive, with a custom report directory
.\unity_yaml_viewer.exe clipopt "D:\Project\Assets\Animations" --recursive --tolerance 0.001 --report-dir "D:\Reports\animations-new"
.\unity_yaml_viewer.exe clipopt --help
```

| 参数 / Option | 说明 / Meaning |
| --- | --- |
| `--recursive` | 扫描子目录；默认只扫描当前层。Scan subdirectories; default is direct entries only. |
| `--tolerance <number>` | 默认 `0.001`，有限范围 `0–1000`。Default `0.001`, finite range `0–1000`. |
| `--report-dir <new-directory>` | 可选，报告目录必须尚不存在；默认当前工作目录下新建 `clipopt-report-<时间戳>`。Optional, must not exist; defaults to a new timestamped report folder under the working directory. |
| `--output <new-directory>` | `--report-dir` 的兼容别名，仅指定报告位置，不再导出资源副本。Alias for `--report-dir`; selects reports only, not asset copies. |
| `--in-place` | 可选，显式说明原位替换；不指定时也是原位替换。Optional explicit spelling of the default in-place behavior. |
| `--` | 后续所有参数按路径处理。Treat remaining arguments as paths. |
| `-h`, `--help` | 从现有英文 Markdown 读取用法。Show usage from the English Markdown reference. |

路径规范化去重，扩展名不区分大小写；目录仅选取 `.anim`／`.fbx`，跳过符号链接和目录联接。每个输入最多 64 MiB，逐文件优化。先创建报告目录，再开始修改资源。每个有收益的文件先写同目录临时文件、同步及读回校验，确认源文件和 `.meta` 仍与读取时一致后再替换；发生外部修改则该文件失败。原位模式的 `.meta` 和 GUID 保持原样，没有减键收益的文件不重写。单个文件失败后继续，不回滚已替换文件；报告写入失败也不回滚已完成修改。需要撤销时使用版本控制或自行保留的备份。

Paths are normalized and deduplicated; extensions are case insensitive. Directories supply only `.anim` / `.fbx` files, skipping symlinks and junctions. Each input is limited to 64 MiB and processed sequentially. The report directory is created before any asset changes. Changed assets are written to a sibling temporary file, flushed and read back; source and sidecar bytes are checked again before replacement. External changes fail that file. In-place mode preserves all metadata and GUIDs and does not rewrite files with no key reduction. Individual failures do not stop remaining files or roll back earlier replacements. Report-writing errors also leave completed changes in place. Restore through version control or your own backups.

### 支持与限制 / Support and limits

- `.anim`：UTF-8 Unity 文本序列化，保留 BOM、换行及其他对象。沿用现有位置／缩放标量曲线减键，不支持的旋转、加权等曲线保留。多个 AnimationClip 分别统计。
- FBX：沿用二进制写入器（7100–7700）与插值误差约束，每个 Take 累积优化并重新导入核对对象 ID／关键帧数。旋转误差为每轴欧拉角度（°），位移按 Unity 导入缩放；没有 `.meta` 时按文件单位。共享曲线、不支持旋转模式及超过 4096 键曲线保守跳过。ASCII／不支持布局在需要重写时失败，不转换格式。
- 同 FBX 内所有 Take 都处理；有 `.meta` 拆分 Clip 时分别统计帧范围内实际存储的键，不新增边界采样。拆分 Clip 使用对应 Take 的误差上界，共用 Take 曲线，不拆成多个文件。

- `.anim`: UTF-8 Unity text serialization, preserving BOM, line endings and other objects. Uses existing position/scale scalar-curve reduction; unsupported rotation, weighted and other curves remain unchanged. Each AnimationClip is reported separately.
- FBX: existing binary writer (7100–7700) and interpolation error bounds, reducing all Takes sequentially with object-ID/key-count reimport checks. Rotation tolerance is Euler degrees per axis; translation uses Unity importer scale, or file units without metadata. Shared curves, unsupported rotation modes and curves exceeding 4096 keys are conservatively skipped. ASCII/unsupported layouts fail when a rewrite is needed; no format conversion.
- All Takes in each FBX are processed. Metadata split Clips get counts of stored keys inside their frame ranges without inserted boundary samples. They use the enclosing Take's error bound and share Take curves within the same file.

### 报告与退出码 / Reports and exit codes

报告目录生成 `report.json`（UTF-8）和 `report.csv`（UTF-8 BOM），记录源路径、实际输出路径（原位模式与源相同）、`optimized`／`unchanged`／`failed`、错误、逐文件／Clip 前后关键帧数、删除数量、最大误差、前后文件字节数及 `saved_bytes = before_bytes - after_bytes`（负数为变大）。大小不含 `.meta`，不保证减键后文件必然变小。失败时未知字段和输出路径留空。

Reports are `report.json` (UTF-8) and `report.csv` (UTF-8 BOM). Fields include source and output paths (the same path for in-place mode), `optimized` / `unchanged` / `failed`, errors, file/Clip key counts before/after, removed counts, maximum error, byte sizes and `saved_bytes = before_bytes - after_bytes` (negative means growth). Sizes exclude metadata; reduction does not guarantee smaller files. Unknown failure metrics and output paths are empty.

JSON `files[]` 为逐文件记录，`clips[].kind` 为 `clip`／`take`／`split_clip`。FBX 文件总数按唯一 AnimationCurve 计算，Take 和拆分 Clip 可重叠，不相加；`.anim` 统计实际序列化键，包括运行／编辑器副本。CSV 每 Clip 一行，重复的文件指标不可逐行相加。标准输出仅为计数摘要，结构化数据读取报告。

JSON `files[]` contains per-file records; `clips[].kind` is `clip`, `take` or `split_clip`. FBX file totals count unique AnimationCurve objects; Take and split-Clip counts can overlap and must not be summed. `.anim` counts serialized keys, including runtime/editor copies. CSV repeats file metrics per Clip; do not sum those repeated values. Stdout is a count summary; structured results are in reports.

退出码：`0` 成功（含无变化），`1` 文件失败但报告已写，`2` 参数／目录发现／输出目录或报告错误。PowerShell 中等待 GUI 子系统 EXE 并读取退出码：

Exit codes: `0` success including unchanged files, `1` file failures with reports written, `2` argument/discovery/report-directory/report error. To wait for the GUI-subsystem EXE and obtain its exit code in PowerShell:

```powershell
$p = Start-Process -FilePath ".\unity_yaml_viewer.exe" -ArgumentList 'clipopt "D:\Project Assets\Walk.anim" --report-dir "D:\Reports\walk-new"' -Wait -PassThru
$p.ExitCode
```

### 输出副本 / Export mode

`--export-dir <directory>` 将优化结果写入指定目录，原文件和原 `.meta` 保持不变；不能与 `--in-place` 同用。目录可已存在，输出文件名前加处理序号，使用独占创建，不覆盖已有同名文件。无减键也输出副本。元文件保留导入／拆分设置，但移除副本 GUID，让 Unity 重新分配资产身份；原位模式不改变 GUID。`--output` 仍只指定报告目录，导出目标请使用 `--export-dir`。

`--export-dir <directory>` writes optimized copies to the selected directory and leaves source assets and sidecars unchanged. It conflicts with `--in-place`. The destination may exist; filenames are prefixed with processing order and created exclusively, never overwriting existing files. Unchanged inputs also produce copies. Copied metadata retains importer/split settings but omits its GUID for Unity to regenerate; in-place mode preserves GUIDs. `--output` still names reports only; use `--export-dir` for asset copies.

```powershell
.\unity_yaml_viewer.exe clipopt "Walk.anim" "Hero.fbx" --export-dir "D:\Optimized" --report-dir "D:\Reports\export-new"
```