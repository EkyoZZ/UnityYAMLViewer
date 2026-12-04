## 批次最佳化 PNG

`pngopt [-all] <file-or-directory> [...]`

只掃描目前資料夾這一層，重複路徑只處理一次。就地移除 iTXt。僅在靜態 32 位元 RGBA PNG 的所有像素 Alpha 均為 255 時移除 Alpha。

| 參數 | |
| --- | --- |
| `-all` | 遞迴處理子資料夾，略過符號連結和目錄接合點 |
| `-h, --help` | 顯示說明 |
| `--` | 後續引數視為路徑 |

### PowerShell 範例

```powershell
.\unity_yaml_viewer.exe pngopt "a.png" "b.png" "Assets\UI"
```

```powershell
.\unity_yaml_viewer.exe pngopt -all "Assets\UI"
```

結果狀態: `alpha`, `itxt`, `both`, `unchanged`, `failed`.

## 批次九宮格精簡

`slice9 <file-or-directory> [...] [options]`

支援 PNG、TGA、BMP 和靜態 WebP。有效益時就地取代，無備份。支援的單一 Sprite 可同步更新 .meta。建議先以 `--dry-run` 檢查。

| 參數 | |
| --- | --- |
| `-r, --recursive` | 包含子資料夾 |
| `--preview` | 開啟最多 10 個可編輯預覽，不自動寫入 |
| `--dry-run` | 只計算，不寫入 |
| `--center WxH` | 拉伸保留中心，預設 4x4 |
| `--repeat-count XxY` | 重複保留倍數，預設 1x1 |
| `--direction auto / both / horizontal / vertical` | 指定精簡方向 |
| `--mode auto / stretch / repeat` | 指定精簡方式 |
| `--no-preserve-edges` | 允許裁去透明外緣 |
| `--no-align4` | 停用 4 倍數對齊 |
| `--report FILE` | 另存 JSON，目標檔案須不存在 |
| `-h, --help` | 顯示說明 |
| `--` | 後續引數視為路徑 |

### PowerShell 範例

```powershell
.\unity_yaml_viewer.exe slice9 "Assets\UI" -r --dry-run
```

```powershell
.\unity_yaml_viewer.exe slice9 "a.png" "b.png" --preview
```

## 開啟檔案

含空格或特殊字元的路徑請逐一加上引號。

```powershell
.\unity_yaml_viewer.exe "a.png" "Project Assets\b.prefab"
```

## 結果與結束代碼

`pngopt` 與 `slice9` 輸出逐檔 JSON。結束代碼 0 表示無失敗，1 表示檔案失敗，2 表示參數或報告錯誤。PowerShell 可用 `Start-Process -Wait -PassThru` 等候並取得結束代碼。

## 批次 Clip 關鍵影格最佳化

預設原位取代，不建立備份。支援單檔、多檔及目錄混用，--recursive 掃描子目錄，去重並略過連結。--report-dir 可選且必須是新目錄，預設建立時間戳報告目錄；--output 僅為報告目錄別名，不輸出資源副本。--in-place 可選，預設已原位處理。誤差預設 0.001，有限範圍 0–1000，每檔最多 64 MiB。

沿用既有 .anim 與二進位 FBX 最佳化，處理全部 Take 並統計拆分 Clip。共用或不支援曲線保留。先寫同目錄暫存檔並讀回、核對來源與元檔後取代；.meta 與 GUID 不變，無減鍵不重寫。失敗後繼續，完成的取代不回復。

report.json 和 UTF-8 BOM report.csv 記錄前後鍵數、刪除量、誤差、前後大小及節省量（負數代表變大）。重疊 Clip 和 CSV 重複檔案指標不可相加；大小不含 .meta。退出碼 0 成功、1 檔案失敗且報告已寫、2 參數／目錄發現／報告錯誤。PowerShell 用 Start-Process -Wait -PassThru 等待。詳見 docs/command-line.md。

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

可用 --export-dir DIRECTORY 輸出副本，來源與元檔不變，不能與 --in-place 同用。目標目錄可已存在，檔名加序號且不覆蓋同名檔；副本元檔移除 GUID 供 Unity 重建。--output 仍只指定報告目錄。
