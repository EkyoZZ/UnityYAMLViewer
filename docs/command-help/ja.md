## PNG の一括最適化

`pngopt [-all] <file-or-directory> [...]`

フォルダー直下のみを対象とし、重複したパスは一度だけ処理します。iTXt を削除します。アルファの削除は、全画素の値が 255 の静止 32 ビット RGBA PNG に限ります。

| オプション | |
| --- | --- |
| `-all` | サブフォルダーも処理し、シンボリックリンクとジャンクションは除外 |
| `-h, --help` | ヘルプを表示 |
| `--` | 以降の引数をパスとして扱う |

### PowerShell の例

```powershell
.\unity_yaml_viewer.exe pngopt "a.png" "b.png" "Assets\UI"
```

```powershell
.\unity_yaml_viewer.exe pngopt -all "Assets\UI"
```

結果の状態: `alpha`, `itxt`, `both`, `unchanged`, `failed`.

## 9 スライスの一括縮小

`slice9 <file-or-directory> [...] [options]`

PNG、TGA、BMP、静止 WebP に対応します。縮小できた場合はバックアップを作成せず上書きします。対応する単一 Sprite の .meta も更新できます。まず `--dry-run` で確認できます。

| オプション | |
| --- | --- |
| `-r, --recursive` | サブフォルダーを含める |
| `--preview` | 編集可能なプレビューを最大 10 件開く。自動書き込みなし |
| `--dry-run` | 計画のみ。ファイルに書き込まない |
| `--center WxH` | 伸縮用に残す中央領域。既定値は 4x4 |
| `--repeat-count XxY` | 残す繰り返し回数。既定値は 1x1 |
| `--direction auto / both / horizontal / vertical` | 縮小方向を指定 |
| `--mode auto / stretch / repeat` | 縮小方式を指定 |
| `--no-preserve-edges` | 透明な余白の切り取りを許可 |
| `--no-align4` | 4 の倍数への整列を無効にする |
| `--report FILE` | 新規ファイルに JSON レポートを保存 |
| `-h, --help` | ヘルプを表示 |
| `--` | 以降の引数をパスとして扱う |

### PowerShell の例

```powershell
.\unity_yaml_viewer.exe slice9 "Assets\UI" -r --dry-run
```

```powershell
.\unity_yaml_viewer.exe slice9 "a.png" "b.png" --preview
```

## ファイルを開く

空白や特殊文字を含むパスは個別に引用符で囲みます。

```powershell
.\unity_yaml_viewer.exe "a.png" "Project Assets\b.prefab"
```

## 結果と終了コード

`pngopt` と `slice9` はファイル別の結果を JSON で出力します。終了コードは成功が 0、ファイルエラーが 1、引数またはレポートのエラーが 2 です。PowerShell では `Start-Process -Wait -PassThru` で待機し、終了コードを取得できます。

## Clip キーフレームの一括最適化

既定で元ファイルを上書きし、バックアップは作成しません。単一・複数ファイルとディレクトリに対応。--recursive はサブディレクトリも対象、重複とリンクは除外します。--report-dir は任意の新規レポート先、既定は作業ディレクトリ内の時刻付きフォルダー。--output はレポート先の別名でコピーは出力しません。--in-place は任意です。誤差既定 0.001、有限範囲 0–1000、各入力最大 64 MiB。

既存の .anim とバイナリ FBX 最適化で全 Take と分割 Clip を処理し、共有・未対応曲線は保持。同じフォルダーに一時ファイルを書いて検証し、元ファイルとメタデータを再確認して置換します。.meta と GUID は保持し、削減なしは書き込みなし。個別失敗後も続行、完了分は戻しません。

report.json と UTF-8 BOM report.csv は前後キー数、削減数、誤差、前後サイズと節約量（負値は増加）を記録。重複 Clip や CSV ファイル指標は合算しないでください。サイズにメタデータは含みません。終了コード 0 成功、1 個別失敗・レポート保存済み、2 引数・探索・レポートエラー。PowerShell は Start-Process -Wait -PassThru で待機。詳細は docs/command-line.md。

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

--export-dir DIRECTORY でコピーを出力し、元ファイルとメタデータを保持します。--in-place とは併用できません。既存ディレクトリにも対応し、番号付きファイルを上書きしません。コピーの GUID は Unity の再生成用に除去します。--output はレポート先のみです。
