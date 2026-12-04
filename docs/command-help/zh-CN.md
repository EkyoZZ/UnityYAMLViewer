## 批量优化 PNG

`pngopt [-all] <file-or-directory> [...]`

只扫描目录当前层，重复路径只处理一次。原位移除 iTXt。仅当静态 32 位 RGBA PNG 的所有像素 Alpha 均为 255 时移除 Alpha。

| 参数 | |
| --- | --- |
| `-all` | 递归处理子目录，跳过符号链接和目录联接 |
| `-h, --help` | 显示帮助 |
| `--` | 后续参数都按路径处理 |

### PowerShell 示例

```powershell
.\unity_yaml_viewer.exe pngopt "a.png" "b.png" "Assets\UI"
```

```powershell
.\unity_yaml_viewer.exe pngopt -all "Assets\UI"
```

结果状态: `alpha`, `itxt`, `both`, `unchanged`, `failed`.

## 批量九宫格精简

`slice9 <file-or-directory> [...] [options]`

支持 PNG、TGA、BMP 和静态 WebP。有收益时原位替换，无备份。支持的单 Sprite 可同步更新 .meta。建议先用 `--dry-run` 检查。

| 参数 | |
| --- | --- |
| `-r, --recursive` | 包含子目录 |
| `--preview` | 打开最多 10 个可编辑预览，不自动写入 |
| `--dry-run` | 只计算，不写文件 |
| `--center WxH` | 拉伸保留中心，默认 4x4 |
| `--repeat-count XxY` | 重复保留倍数，默认 1x1 |
| `--direction auto / both / horizontal / vertical` | 指定精简方向 |
| `--mode auto / stretch / repeat` | 指定精简方式 |
| `--no-preserve-edges` | 允许裁掉透明外边缘 |
| `--no-align4` | 关闭 4 倍数对齐 |
| `--report FILE` | 另存 JSON，要求目标文件不存在 |
| `-h, --help` | 显示帮助 |
| `--` | 后续参数都按路径处理 |

### PowerShell 示例

```powershell
.\unity_yaml_viewer.exe slice9 "Assets\UI" -r --dry-run
```

```powershell
.\unity_yaml_viewer.exe slice9 "a.png" "b.png" --preview
```

## 打开文件

路径含空格或特殊字符时，逐个加引号。

```powershell
.\unity_yaml_viewer.exe "a.png" "Project Assets\b.prefab"
```

## 结果与退出码

`pngopt` 与 `slice9` 输出逐文件 JSON。退出码 0 表示无失败，1 表示有文件失败，2 表示参数或报告错误。PowerShell 中可用 `Start-Process -Wait -PassThru` 等待并读取退出码。

## 批量 Clip 关键帧优化

默认原位替换，不创建备份。支持单文件、多文件和目录混传，--recursive 扫描子目录；路径去重并跳过链接。--report-dir 可选且必须是新目录，默认在工作目录新建时间戳报告目录。--output 仅为报告目录别名，不再输出资源副本；--in-place 可选，默认已原位处理。误差默认 0.001，有限范围 0–1000，每个输入最大 64 MiB。

沿用既有 .anim 位置／缩放与二进制 FBX 优化，处理所有 Take 并统计拆分 Clip，共享／不支持曲线保留。先写同目录临时文件、读回校验并核对原文件与 .meta 后替换；.meta 及 GUID 不变，无减键不重写。单文件失败继续，完成的替换不回滚。

report.json 与 UTF-8 BOM report.csv 记录逐文件／Clip 前后键数、删除量、误差及前后文件字节数与节省量（负数为变大）。重叠 Take／Clip 及 CSV 重复文件指标不可相加；大小不含 .meta。标准输出是计数摘要。退出码 0 成功、1 文件失败且报告已写、2 参数／目录发现／报告错误。PowerShell 使用 Start-Process -Wait -PassThru 等待。完整限制见 docs/command-line.md。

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

可用 --export-dir DIRECTORY 输出到其他目录，源文件及源元文件不变；不能与 --in-place 同用。目标目录可已存在，文件名带序号，拒绝覆盖同名文件；副本元文件移除 GUID 让 Unity 重建。--output 仍只指定报告目录。
