## PNG 일괄 최적화

`pngopt [-all] <file-or-directory> [...]`

폴더 바로 아래 파일만 검사하고 중복 경로는 한 번 처리합니다. 원본에서 iTXt를 제거합니다. 모든 픽셀의 알파 값이 255인 정적 32비트 RGBA PNG에서만 알파 채널을 제거합니다.

| 옵션 | |
| --- | --- |
| `-all` | 하위 폴더도 처리하며 심볼릭 링크와 정션은 건너뜀 |
| `-h, --help` | 도움말 표시 |
| `--` | 나머지 인수를 경로로 처리 |

### PowerShell 예제

```powershell
.\unity_yaml_viewer.exe pngopt "a.png" "b.png" "Assets\UI"
```

```powershell
.\unity_yaml_viewer.exe pngopt -all "Assets\UI"
```

결과 상태: `alpha`, `itxt`, `both`, `unchanged`, `failed`.

## 9슬라이스 일괄 축소

`slice9 <file-or-directory> [...] [options]`

PNG, TGA, BMP 및 정적 WebP를 지원합니다. 크기가 줄면 백업 없이 원본을 교체합니다. 지원되는 단일 Sprite의 .meta도 갱신할 수 있습니다. 먼저 `--dry-run`으로 확인하세요.

| 옵션 | |
| --- | --- |
| `-r, --recursive` | 하위 폴더 포함 |
| `--preview` | 편집 가능한 미리보기 최대 10개 열기. 자동 저장 없음 |
| `--dry-run` | 계획만 계산하고 파일에 쓰지 않음 |
| `--center WxH` | 늘이기용 중앙 크기. 기본값 4x4 |
| `--repeat-count XxY` | 유지할 반복 횟수. 기본값 1x1 |
| `--direction auto / both / horizontal / vertical` | 축소 방향 지정 |
| `--mode auto / stretch / repeat` | 축소 방식 지정 |
| `--no-preserve-edges` | 투명 여백 자르기 허용 |
| `--no-align4` | 4의 배수 정렬 끄기 |
| `--report FILE` | 새 파일에 JSON 보고서 저장 |
| `-h, --help` | 도움말 표시 |
| `--` | 나머지 인수를 경로로 처리 |

### PowerShell 예제

```powershell
.\unity_yaml_viewer.exe slice9 "Assets\UI" -r --dry-run
```

```powershell
.\unity_yaml_viewer.exe slice9 "a.png" "b.png" --preview
```

## 파일 열기

공백이나 특수 문자가 포함된 경로는 각각 따옴표로 감싸세요.

```powershell
.\unity_yaml_viewer.exe "a.png" "Project Assets\b.prefab"
```

## 결과 및 종료 코드

`pngopt`와 `slice9`는 파일별 JSON 결과를 출력합니다. 종료 코드 0은 실패 없음, 1은 파일 실패, 2는 인수 또는 보고서 오류입니다. PowerShell에서 `Start-Process -Wait -PassThru`로 완료를 기다리고 종료 코드를 읽을 수 있습니다.

## Clip 키프레임 일괄 최적화

기본적으로 원본을 덮어쓰며 백업을 만들지 않습니다. 단일 파일, 여러 파일 및 디렉터리를 지원합니다. --recursive는 하위 폴더도 검색하며 중복과 링크는 제외합니다. 선택적 --report-dir은 새 보고서 폴더이며 기본은 작업 폴더의 타임스탬프 폴더입니다. --output은 보고서 위치 별칭이며 사본을 만들지 않습니다. --in-place는 선택 사항입니다. 기본 오차 0.001, 유한 범위 0–1000, 입력당 최대 64 MiB입니다.

기존 .anim과 바이너리 FBX 최적화로 모든 Take와 분할 Clip을 처리하며 공유/미지원 곡선은 유지합니다. 같은 폴더의 임시 파일을 쓰고 검증한 뒤 원본/메타데이터 확인 후 교체합니다. .meta와 GUID는 유지하고 감소가 없으면 쓰지 않습니다. 개별 실패 후 계속하며 완료된 교체는 되돌리지 않습니다.

report.json과 UTF-8 BOM report.csv에 전후 키 수, 제거량, 오차, 전후 크기와 절약량(음수는 증가)을 기록합니다. 중복 Clip과 CSV 파일 지표는 합산하지 마세요. 크기에 메타데이터는 제외됩니다. 종료 코드 0 성공, 1 파일 오류 및 보고서 저장, 2 인수/탐색/보고서 오류. PowerShell은 Start-Process -Wait -PassThru로 대기합니다. 자세한 내용: docs/command-line.md.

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

--export-dir DIRECTORY로 사본을 출력하고 원본과 메타데이터를 유지합니다. --in-place와 함께 사용할 수 없습니다. 기존 디렉터리도 허용하며 번호가 붙은 파일은 덮어쓰지 않습니다. 사본 GUID는 Unity가 재생성하도록 제거합니다. --output은 보고서 위치만 지정합니다.
