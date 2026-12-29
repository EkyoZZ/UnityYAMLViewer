# 1.5.0 视频小窗等比缩放测试版（2026-12-29）

- target/release/unity_yaml_viewer.exe 已更新，56,741,888 字节。SHA-256 复核通过，记录见 target/floating-video-release-verification.json。Release 编译 2 分 22 秒，未运行自动化测试。用户实测确认视频小窗等比缩放正常，音乐悬浮窗未受影响。

# 1.5.0 本地 HEIC 封面测试版（2026-12-28）

- 固定路径 `target/release/unity_yaml_viewer.exe` 已更新，56,644,608 字节，SHA-256 `4668DBD33860FC2C33E62D58D7DD30CB13F44DDC198401B90245C3C0DCBA625E`。核验记录见 `target/heic-poster-release-verification.json`。8 项 poster 测试通过，实际站点待验证。未改动历史发布附件。

# 1.5.0 已正式发布（2026-12-25）

- 2026-12-25 已正式发布 [v1.5.0](https://github.com/EkyoZZ/UnityYAMLViewer/releases/tag/v1.5.0)，已回读确认是 GitHub Latest。标签指向 `94afd50`，唯一 EXE 附件的大小及 SHA-256 均与本地一致。

- Rust 默认全量串行测试通过 1229 项，失败 0 项，忽略 54 项。测试程序编译 1 分 33 秒，用例执行 82.59 秒。另从忽略项中单独运行双版本 Spine 样本，0.67 秒通过，余下 53 项未执行。
- Node TVBox 11 项、阅读桥接 25 项通过。Python 旧隔离目录的 NumPy 加载失败，改用 Python 3.12 自带环境中的 NumPy 2.3.5 后完整重跑，50 项通过、1 项跳过，耗时 7.903 秒。两组 FFmpeg 字幕验证及离屏 OpenGL 验证通过。
- 正式版主程序重新编译耗时 124.09 秒，479 条主程序警告。Windows x64 文件和产品版本均为 1.5.0，`UnityYAMLViewer-v1.5.0-windows-x64.exe` 与固定 EXE 均为 55,007,744 字节，SHA-256 `980FAEBD4E2B22A014096652FA849064260519CCABC53680C453F41E8A941597`。本地核验记录见 `target/v1.5.0-release-verification.json`。
- [版本记录](docs/versions/1.5.0.md)与[发布材料](docs/releases/1.5.0.md)已同步，PS 插件未改动。

# 1.4.9 已正式发布（2026-12-17）

- Rust 默认完整测试集串行执行：1227 通过、0 失败、53 忽略，用例执行 71.89 秒，最后一次增量测试编译 0.56 秒；修正夹具后的定向测试编译 30.65 秒、执行 0.05 秒。Node TVBox 11 项、阅读桥接 25 项通过；Python 50 项通过、1 项跳过，执行 7.588 秒；两组 FFmpeg 字幕格式集成验证通过。
- 最终 Release 编译：Cargo 报告 1m 57s，命令计时 118.01 秒，479 条警告。固定产物 `target/release/unity_yaml_viewer.exe`：Windows x64，文件／产品版本 1.4.9，54,558,208 字节，SHA-256 `1687FA0396F48D9CBC89CFEC29BE1F6AAF658C0169BFA02AEB96F66C99F5FEBC`。已核对 PE AMD64、七语言摘要及本地 SHA-256；本地校验记录为 `target/v1.4.9-build-verification.json` 和相邻 `.exe.sha256`。
- 阅读路由／目录诊断日志、实站诊断与性能对照、预取禁用标志均受 `#[cfg(test)]` 隔离，正式 EXE 不包含或执行这些测试代码；正常的最多 3 页目录预取保留。
- [v1.4.9](https://github.com/EkyoZZ/UnityYAMLViewer/releases/tag/v1.4.9) 已公开并设为主程序 Latest，Release 标题与标签一致；标签指向 d3a00c9。远端唯一 EXE 的 54,558,208 字节及 SHA-256 已与本地核对。PS 插件未修改。
- 用户已授权发布；初始提交 34be02f 已与 GitHub master 一致。新增目录预取模块及 eframe 补丁均已提交，无 target／EXE／日志误入仓库。发布核验仅更新上述测试与文档，不改正式逻辑。
- 53 项 Rust 忽略用例及 1 项 Python 跳过用例未作为通过；需要外部工程、模型、实站网络或专用环境的用例未强制执行。未全面实测所有界面、GPU、歌词跨屏、长期续播及全部小说章节。部分动态目录需要 WebView2、规则需要 Node.js；公开首章可读不代表全书完整。过期证书例外默认关闭且仍核对域名、链与签名。间歇本地“拒绝访问”根因仍未确认，laikan／锦文专项适配按用户要求暂缓。
- 下方保留历史交接；旧的“尚需纳入提交／尚未最终构建”状态已由本次核验更新。

# 1.4.9 发布准备（2026-12-17，尚未发布）

- 用户已确认新版阅读速度可以接受，要求整理文档、准备发布。本轮只整理文档，不构建或执行功能测试，不建标签、不推送、不上传。
- 已整理 [发布材料](docs/releases/1.4.9.md) 与 `target/v1.4.9-release-body.md` 公开正文；已更新 [版本记录](docs/versions/1.4.9.md)、版本索引、CHANGELOG、README 阅读概览及七语言关于摘要。
- 当前测试 EXE：`target/release/unity_yaml_viewer.exe`，1.4.9，Windows x64，54,586,880 字节，SHA-256 `9924BC24E2ABA88617A26FDC93D201631D0B5EF72083F6EB3C30099AB0C88602`。最近 Release 编译 1分53秒，当前代码50项定向验证通过；用户已确认本次整体速度可接受。
- **发布前仍需正式范围完整验证、最终构建及产物核验。** 当前EXE嵌入的是文档精简前摘要；本轮文档整理没有触发重新构建。占用检查与生成可执行程序的明确授权仍适用。
- 新增 `src/reading/engine/catalog_prefetch.rs` 尚需纳入最终提交；工作区同时有预先存在的其他源码及本地eframe补丁，不能仅发布旧暂存区快照或擅自撤回其他改动。
- 正式标签／标题使用 `v1.4.9`；仅获明确发布GitHub Release授权后生成 `UnityYAMLViewer-v1.4.9-windows-x64.exe`。不额外上传校验TXT，上传后仍核对远端大小与哈希；PS插件版本、线上清单、渠道和Latest不变。
- 下方为历史交接记录，其中旧构建信息不代表当前产物。
# 1.4.9 本地测试版（2026-12-16）

- Windows x64 测试程序为 `target/release/unity_yaml_viewer.exe`，53,835,776 字节，SHA-256 为 `4221C400127DAC10666AFCA612E19E794A96447FD4B0956AA7CD2A70802D56E5`。本地保留同名 .exe.sha256 和 `target/v1.4.9-build-verification.json`。
- 已核对文件版本与产品版本均为 1.4.9。歌词条跨屏恢复测试版 Release 编译 1 分 56 秒，未执行 Rust 用例或实机验证，未发布。详见[版本记录](docs/versions/1.4.9.md)。

# 1.4.8 已正式发布（2026-12-15）

2026-12-15 提交 1c0351d 已完成主程序发布构建与自动化验证。首次创建草稿返回 HTTP 403，重试后 [v1.4.8](https://github.com/EkyoZZ/UnityYAMLViewer/releases/tag/v1.4.8) 已正式发布并设为 Latest。已核对标签提交、附件大小与 SHA-256，PS 插件发布状态未变。正式附件与核验记录保存在 target 目录。

- 已整理 [发布说明](docs/releases/1.4.8.md) 与 [版本记录](docs/versions/1.4.8.md)。已正式发布。用户已确认 TVBox 订阅导入导出、悬窗同曲调音和静音、阅读滚动、原站下载进入任务中心。
- 1.4.8 托盘测试构建当时的 Windows x64 程序为 `target/release/unity_yaml_viewer.exe`，53,953,024 字节，SHA-256 为 `3777CFDB13D06EBE0D62F2D3D5539CD615176C99AD584A99B1DB20718E1DF32E`。本地保留同名 .exe.sha256 和 `target/close-to-tray-build-verification.json`。本次为关闭到系统托盘测试构建，Release 编译 2 分 13 秒，未运行用例或实机验证，未更新线上附件。
- 订阅导入导出 3 项 Rust 测试通过，测试编译 39.50 秒，用例执行 0.00 秒，Release 编译 110 秒。歌单并发、续传与重试待实机确认。
- 正式附件位于 target/release/UnityYAMLViewer-v1.4.8-windows-x64.exe，核验记录见 target/v1.4.8-release-verification.json。发布结果见 target/v1.4.8-release-published.json。
- 获授权发布 GitHub Release 时，标签和标题均用 `v1.4.8`，仅采用公开正文，生成版本化 EXE。校验文件留在本地，上传后核对大小和 SHA-256。

## 1.4.4 已正式发布（2026-12-07）

## 2026-12-14 下载站点、详情历史与末轮补章（1.4.8 本地测试版）

- 最新固定文件 `target/release/unity_yaml_viewer.exe`，AMD64，52,880,896 字节，文件和产品版本均为 1.4.8，SHA-256 `C978C3D577F005FBD1790B3109CA54458F880F11D6395DC2A9504D278E9699C6`。旁置校验文件和二次哈希一致，详见 `target/v1.4.8-build-verification.json`，前一次记录保留在 `target/reading-148-before-history-build-verification.json`。
- 28 个定向测试最终通过。首轮编译 70 秒、执行 30.01 秒；修正模拟服务器后复测编译 21.33 秒、执行 10.57 秒。Release 编译 114 秒。日志为 `target/reading-148-history-tests.log`、`target/reading-148-history-retest.log`、`target/reading-148-history-release.log`。未全量测试或发布，界面及真实下载待验证。

## 2026-12-14 阅读测试版 1.4.8（已构建，未发布）

- 固定文件 `target/release/unity_yaml_viewer.exe`，AMD64，52,787,200 字节，文件和产品版本 1.4.8。SHA-256 `40209C43FD1090B908E5E42AFCB66CEA4777B1B01E9741DED3113A42C99AC9EE`，旁置校验文件和二次哈希匹配，核验记录 `target/v1.4.8-build-verification.json`。
- 阅读定向测试首轮 49/50，修正网页字符编码识别后复测 24/24 通过。测试程序编译 52.79 秒及 36.79 秒，执行各 1.38 秒，Release 编译 106 秒。日志 `target/reading-148-targeted.log`、`target/reading-148-retest.log`、`target/reading-148-release.log`。未做全量测试及实机界面验证。

## 2026-12-11 固定页签／PSD／PSB体验包（已构建，待体验）

- 用户授权后，主程序／测试进程与固定EXE占用均已检查。定向44项全部通过，覆盖文件夹15、PSD／PSB6、图片信息15、图片分类1、页签排序4、目录预览分组2、会话恢复1；0失败／0忽略，不是全量回归。
- 测试程序编译46.44秒、首次进程49.56秒，用例约0.82秒，其余6组进程约2.40秒，复用已编译测试程序。已更新固定target/release/unity_yaml_viewer.exe：Release Cargo约101秒，进程101.85秒；AMD64，文件／产品版本1.4.6，49,524,736字节，SHA-256 6F4429AB5BC71ADC3FA3EB3333D418FD760A7750487C5EDE24ACF4728DB62C9F。本地.exe.sha256和target/gallery-psb-build-verification.json已保存，无版本号副本或发布动作。实际GUI／GPU／真实PSB及大目录滚动仍待用户验收。

## 2026-12-11 PSD／PSB瀑布流与只读PSB预览（源码，未重编）

- 瀑布流PSD／PSB合成图已加入按需解码，输出不超过320×640且不放大；PSB加入主预览、同目录图片条、图片打开筛选与格式列表，只读，不进入PSD图层编辑或原位写回流程。
- PSD／PSB共享读取器区分版本、64位PSB图层长度和32位RLE行长；8位RGB／灰度、可识别合成Alpha、Raw／RLE／ZIP／预测ZIP。PSB主图最多4096×4096，流式采样避免分配全尺寸大图；源轴PSD30000／PSB300000，合成处理512MiB上限，通道1～56，RLE行表8M项。无合成图、16／32位、CMYK等不支持，不应用ICC。信息栏仅读26字节头部并显示真实大小／原尺寸。
- 最终cargo check --offline --tests通过（6.57秒，进程6.84秒）；5项新增回归及PSB分类补充只做类型检查，未执行，真实文件与界面待验证。没有生成新测试程序或Release EXE，固定1.4.6成品仍是E8C20DCC620F7AA38BBEA6E7AE69A812E7E6D14ADB1A7C5B3323737AEB20BB4E，不含本节源码及前一节固定页签调整。

## 2026-12-11 瀑布流体验反馈后调整（源码完成，未重编）

- 目录开关控制固定首个瀑布流页签，不能拖动／从页签关闭；瀑布流占完整主体，打开卡片切到文件预览，返回保留浏览状态。瀑布流左侧仅目录，文件页签左侧完整树。关闭最后普通文件时保留已启用的瀑布流。
- 卡片目标300逻辑像素，最近列数＋余宽均分。当前目录放在包含子目录右侧；悬停只显示简化后的文件路径，隐藏Windows长路径前缀、保留真实读写路径。目录箭头换为居中矢量，子目录小一号且不缩点击区。
- 处理动态仅第一列：可见卡片按屏幕行序每2秒轮换，悬停优先；粒子2槽／约15FPS，GIF4槽，离屏或离开页签暂停。冷卡片仍需后台准备，淘汰后可能重建。
- 最终cargo check --offline --tests通过（6.60秒，进程6.84秒）；新增5项测试仅类型检查、未执行，GUI待验证。没有生成新的测试程序或EXE。固定1.4.6体验包仍是E8C20DCC620F7AA38BBEA6E7AE69A812E7E6D14ADB1A7C5B3323737AEB20BB4E，不包含本节源码改动；后续构建需遵守明确授权和占用检查。

## 2026-12-11 相关性排序与瀑布流体验包（1.4.6）

- 片名相关性全局筛选／排序已接入；同分当前站点优先，不依返回时间。支持有限文字错字（庆鱼年→庆余年），不作拼音匹配；过滤零散单字命中。可见索引共用于计数、站点筛选和点击，原始分页保留，空筛选页可继续搜索后续页。
- 用户授权编译体验包；已确认主程序未运行且Release EXE无占用。定向39项全部通过，0失败／0忽略：搜索相关性9、文件夹9、图片信息／清理14、基础Prefab卡片1、粒子上限1、推荐5。测试程序编译约69秒、首次进程71.53秒，用例约0.72秒。没有执行全量回归或GPU／真实断网场景验收。
- 已更新固定target/release/unity_yaml_viewer.exe：Release Cargo约112秒，进程113.05秒；AMD64，文件／产品版本1.4.6，49,590,784字节，SHA-256 E8C20DCC620F7AA38BBEA6E7AE69A812E7E6D14ADB1A7C5B3323737AEB20BB4E。本地.exe.sha256及target/preview-build-verification.json已更新，无版本号副本或发布动作。用户体验重点为瀑布流切换、递归目录、图片／GIF／Prefab卡片和粒子可见性播放；未进行实际GPU画面或真实网络故障验收。

## 2026-12-11 TGA／JPG描述清理与TvBox故障恢复（1.4.6，待运行验收）

- TGA标准扩展描述区及JPG COM／EXIF已识别描述字段就地置零，像素与编码不重写、大小和偏移不变，保留颜色／方向／未知数据。复用冲突检查与撤销／重做；无变化不写入或记录历史。XMP／IPTC、MakerNote、GPS及嵌入预览保留，不是完整隐私清理。
- 推荐来源失败增加重试；修复新缓存服务启动成功后仍沿用旧服务的分支，更新失败旁增加重连当前订阅。未复现用户昨晚现场，不能断言唯一根因。确认现有跨站搜索4站并行、当前站只显示优先、5秒初始化＋12秒搜索，其他结果不等当前站；新增阶段回归源码，未改变排序。
- 最终cargo check --offline --tests通过（6.27秒，进程6.53秒）；4项元数据＋3项TvBox测试仅类型检查，未执行，GUI及真实故障恢复待运行验收。未生成测试程序或Release EXE，未修改用户图片／来源，版本仍1.4.6，现有发布产物未变。

## 2026-12-11 Prefab与可见粒子缩略图（1.4.6，待运行验收）

- 接入受支持Prefab静态快照与可见粒子动态卡片，复用模型／精灵，补充基础Canvas Image／RawImage和UIParticle。单后台准备任务，同时2个动态卡片、约15FPS；离屏／最小化／树形模式暂停且不补算隐藏时间。每卡片16系统／每系统256粒子，主预览不变。
- 缓存4个准备场景（每项64MiB）、64张192×192快照、2个项目GUID索引；刷新目录重建。Canvas文字、遮罩、部分图像模式与UI自定义材质仍有限制，悬停说明。
- 共享离屏快照新增投影与深度支持，保留原材质图入口。最终cargo check --offline --tests通过（5.73秒，进程6.01秒），4项新增测试仅类型检查、未执行；GPU画面、滚动暂停／恢复及性能待运行验证。未生成测试程序或Release EXE，版本保持1.4.6，已发布成品未变。TGA／JPG安全清理已在后续同日接入，见版本记录。

## 2026-12-11 文件夹树／瀑布流联动及可见GIF（1.4.6发布后开发）

- 原树形列表保留；瀑布流模式改为左侧仅文件夹树，右侧文件瀑布流，选中文件沿用原预览区。增加自动保存的“包含子目录”；搜索结果显示在瀑布流，点击后左侧展开并定位所属目录。
- 文件后台分批扫描，可见／邻近图片按需解码，按列缓存布局及二分裁剪。GIF可见时循环、离屏暂停，同时最多4个播放；CPU图像缓存64MiB／192项，单GIF256帧／8MiB，超限仅首帧。后续同日已接入受支持Prefab及可见粒子卡片，见当前版本记录。
- `cargo check --offline`通过（17.61秒，进程17.88秒），后续测试源码新增及格式整理后`cargo check --offline --tests`通过（24.52秒，进程24.82秒）。只做类型检查，4个新增定向用例未执行；未生成测试程序或Release EXE，未运行界面。文档、七语言关于摘要已同步，版本仍1.4.6，现有已发布产物未更新。

## 2026-12-08 播放器隐藏获取地址提示

- 移除选集区域的“正在获取播放地址”状态文案；解析仍继续，错误信息仍可见。验证状态待补录；未构建 Release EXE。

## 2026-12-08 无可用筛选项时隐藏漏斗图标

- 按用户要求，漏斗图标仅在当前分类解析到至少一组选项时显示；`filterable` 声明但未返回选项时隐藏图标，避免空面板入口。
- `cargo test --locked --bin unity_yaml_viewer filter -- --nocapture`：7 通过、0 失败；`cargo check --locked` 与 `git diff --check` 通过。未运行应用界面，未生成 Release EXE。

## 2026-12-08 筛选元数据解析追查（未交付）

- 用户指出面板只有漏斗和“站点暂未返回此分类的筛选选项”，没有实现筛选要求。实际查询本机苹果|秒播适配器：`home` 返回 `filters: {}`，`category` 响应没有 `filters` 字段；因此此前的图标验证不能代表筛选功能完成。
- 源码增加空 `filters` 时从分类 `type_extend` 解析类型、地区、语言、年份的回退逻辑；筛选相关测试7项通过，`cargo check --locked` 与 `git diff --check` 通过。当前适配器首页映射会丢弃原始 `type_extend`，所以该回退尚未证明能为本机苹果源产生选项。
- 尚未 Release 编译或替换固定 EXE。为避免再次交付空面板，待取得用户所见筛选页面／对应接口地址后对照数据来源；只有实际苹果分类筛选组可验证返回后再构建。

## 2026-12-08 分类切换时收起筛选面板

- 修复图标显示判断：优先按站点 `filterable` 能力标志显示入口，若分类已返回选项也显示；因此配置声明支持、但尚未返回选项时，用户仍可打开面板查看明确提示。分类切换及返回主页立即收起面板并清除旧分类选项。
- 针对性用例 `cargo test --locked --bin unity_yaml_viewer filter -- --nocapture`：6 通过、0 失败；`cargo check --locked` 与 `git diff --check` 通过。运行新 Release 后苹果|秒播的电视剧／电影分类旁均可见漏斗，打开面板显示站点未返回选项提示；从电视剧打开面板后切换电影，面板已收起，电影列表刷新到 84 部。实际筛选选项仍未由站点响应提供，不能宣称地区／年份过滤已经验证。
- Release 编译 55.25 秒成功，仅更新固定 `target/release/unity_yaml_viewer.exe`；文件／产品版本 1.4.4，AMD64，42,120,704 字节，SHA-256 `948CD011D557B363BF2523E6148E3CC6700550A58825DB33CE38AE9BBA346697`。旁置 `.sha256` 与两份构建核验 JSON 已更新并回读核验。未生成版本号副本、未发布，版本沿用 1.4.4。

## 2026-12-08 影视分类筛选测试包

- 首次筛选测试包后，用户反馈苹果秒播分类旁没有图标。源码排查发现 CMS 首页与影片列表合并时丢弃了 filters 元数据；修复为保留 filters／filter，并支持从分类条目读取定义，CMS 分类请求也传递 extend 查询参数。cargo check --locked 通过。
- 用户再次明确授权编译；复查时无 unity_yaml_viewer 进程且固定 EXE 独占访问通过。Release 编译 65 秒成功，仅更新 `target/release/unity_yaml_viewer.exe`；文件／产品版本 1.4.4，AMD64，42,037,760 字节，SHA-256 `D0D5602C9370949C5A0CDA76C494E951186DF3255CD6B2F91E382B359ED4472B`。旁置 `.sha256` 已更新并回读匹配，核验记录 `target/v1.4.4-film-filters-build-verification.json`，通用记录 `target/v1.4.4-build-verification.json`。
- 本包包含站点动态分类筛选面板、选中分类旁的矢量图标、单项开关和清除全部筛选。未运行 EXE、GUI 或真实站点筛选验证，未执行测试用例，未生成版本号副本，未发布。版本沿用 1.4.4。

## 2026-12-08 分类筛选元数据请求修正

- 复查用户本机 `TvBox.utv` 指向的 CatPaw 站点配置，苹果秒播在源配置中标记 `filterable: 1`。此前分类无选择时发送 `filter:false`，可能导致站点不返回筛选定义。现改为分类请求始终 `filter:true`，选择状态仅由 `extend` 表示；清除全部传空 `extend`，仍请求筛选定义。
- 用户明确确认后复查无进程且目标文件未占用，Release 编译 56.30 秒成功，仅更新固定 `target/release/unity_yaml_viewer.exe`；文件／产品版本 1.4.4，AMD64，42,036,736 字节，SHA-256 `74F9F447CDC5DD542FFCCB2CEFB954386A318ECB12BC02A68105C928B26F4A4A`。旁置 `.sha256` 已回读匹配，核验记录 `target/v1.4.4-film-filters-build-verification.json` 与通用 `target/v1.4.4-build-verification.json` 已更新。
- cargo check --locked 通过；未运行 EXE、GUI 或真实苹果秒播验证，未执行测试用例、未生成版本号副本、未发布。版本沿用 1.4.4。

## 2026-12-08 读取站点筛选能力标志

- 用户再次反馈没有筛选图标。检查其桌面 `TvBox.utv` 的站点缓存配置，确认苹果秒播的 CatPaw 配置项带 `filterable: 1`；此前程序未读取该标志，并且只有成功解析筛选选项后才显示图标。现将 `filterable` 纳入站点及缓存状态，选中分类后按站点标志显示图标；若站点没有返回可解析的选项，展开面板会提示。
- `cargo check --locked` 与 `git diff --check` 通过。首次占用检查发现目标 EXE 被另一进程占用；用户确认关闭后复查无同名进程且独占访问通过。
- Release 编译 59.57 秒成功，仅更新固定 `target/release/unity_yaml_viewer.exe`；文件／产品版本 1.4.4，AMD64，42,225,664 字节，SHA-256 `A3E3CB75991A1F105D93C16F6C5EDA3F91227BFAF156A642175EAD0CCF44760F`。旁置 `.sha256` 已回读匹配，核验记录 `target/v1.4.4-film-filters-build-verification.json` 与通用 `target/v1.4.4-build-verification.json` 已更新。尚未运行 EXE、GUI 或真实苹果秒播验证；未执行测试用例、未生成版本号副本、未发布，版本沿用 1.4.4。

## 2026-12-08 分类标签内筛选图标布局

- 按用户要求将漏斗图标并入当前选中分类标签，图标区域仍独立响应展开／收起；尺寸按按钮字体高度计算，取消图标独立边框。`cargo check --locked` 与 `git diff --check` 通过。
- 固定 EXE 独占访问失败，未检测到同名进程；依工程约定不覆盖产物。当前修改尚未编译进测试包；需关闭持有 EXE 的程序后重新确认编译。

- 已于北京时间 2026-12-07 22:57:51 发布 [v1.4.4](https://github.com/EkyoZZ/UnityYAMLViewer/releases/tag/v1.4.4)，当前为主程序 Latest；Release ID 472455820，标签指向用户提交 `6ac150b203dbc3514cdbbf50ca0ceca478252ed9`。PS插件保持独立0.1.0及原状态。
- 最终验证：Rust868通过／33忽略，Python43通过／1跳过，Node4通过，字幕集成通过。详见 docs/releases/1.4.4.md。
- 附件 UnityYAMLViewer-v1.4.4-windows-x64.exe，42231808字节，SHA-256 2C4F99F9F2CEE4771E5E62F48AF8708FFEE40BBEE00C1C039F4E30D146944CC3。本地固定EXE、发布副本与GitHub大小／摘要一致。没有重复编译、没有上传重复校验附件。
- 用户已确认 README 中英文TVBox免责声明，本轮仅补README和实际发布记录，由用户自行提交；没有暂存、提交或推送文档，不需重构建。发布核验记录 target/v1.4.4-github-release-verification.json。

以下保留历次交接与构建历史；本节为最新交接状态。
## 2026-12-08 分类筛选随页签切换修正

- 用户反馈不同分类应提供不同筛选项。根因是影片分类响应可能返回空 `filters`，此前直接覆盖项目级首页筛选映射，清除了各分类定义。现在按分类 ID 合并非空筛选元数据，忽略空响应；站点切换时清除旧站点定义，防止筛选项串站。`cargo check --locked` 与 `git diff --check` 通过。
- Release 编译 59.33 秒成功，仅更新固定 `target/release/unity_yaml_viewer.exe`；文件／产品版本 1.4.4，AMD64，42,093,056 字节，SHA-256 `EE450B636A6C01A0E1D88B85CF5AD0244ABF5B9F625FA5DDE6202D8CAAB463C5`。旁置 `.sha256` 已回读核对，构建核验记录 `target/v1.4.4-film-filters-build-verification.json` 与 `target/v1.4.4-build-verification.json` 已更新。
- 未运行 EXE、GUI 或真实苹果秒播分类切换验证，未执行测试用例；界面与站点实测待用户试用。未生成版本号副本、未发布，版本沿用 1.4.4。

# 1.4.1 Model 贴图绘制本地试用版

- 2026-12-01 经用户确认并复查主程序进程与固定 EXE 独占访问，构建包含 Model 缩放修复的试用版。执行 `cargo build --release --locked --offline --bin unity_yaml_viewer`，耗时 1 分 48 秒，日志为 `target/v1.4.1-model-zoom-build.log`。文件与产品版本均为 1.4.1，架构 AMD64，大小 39,012,352 字节，SHA-256 为 `997D28E64D7625C84DBFE3B717F633E4DDCEFB12562CC6F59628FBAE82299CF7`。同目录校验文件已更新并回读。放大镜拖拽、百分比、适应窗口的独立窗口试用待用户确认。
- 2026-12-01 经用户确认，检查主程序进程及固定 EXE 独占访问后，构建 Ctrl＋左键旋转试用版。执行 `cargo build --release --locked --offline --bin unity_yaml_viewer`，耗时 1 分 29 秒，日志为 `target/v1.4.1-ctrl-rotate-build.log`。文件与产品版本均为 1.4.1，架构 AMD64，大小 39,271,936 字节，SHA-256 为 `7289827EAADECF80AD79F89F2D200576753681124A62E45D0D41044E2B2CE529`。同目录校验文件已更新并回读。Ctrl 旋转、Alt 取色、空格平移的独立窗口操作待用户试用。
- 2026-12-01 经用户确认并检查主程序进程及固定 EXE 独占访问，构建包含独立材质槽贴图文档、切换保存提示及空格平移的试用版。`cargo build --release --locked --offline --bin unity_yaml_viewer` 耗时 1 分 22 秒，日志为 `target/v1.4.1-material-slots-build.log`。文件与产品版本均为 1.4.1，架构 AMD64，大小 39,277,056 字节，SHA-256 为 `DD9942549B17AC4DA4AE0F89BEC1FC29B4EC75E0CE8BA587D11B4D876F895058`。同目录校验文件已更新并回读。独立窗口试用待用户确认。
- 2026-12-01 经用户确认并复查主程序进程和固定 EXE 独占访问，构建包含 Model 画笔范围投影、左侧绑定区及文件名换行的新试用版。`cargo build --release --locked --offline --bin unity_yaml_viewer` 耗时 1 分 15 秒，日志为 `target/v1.4.1-model-cursor-build.log`。产物为 AMD64，文件与产品版本均为 1.4.1，大小 39,106,560 字节，SHA-256 为 `3BA3D29FA11AC2F575FBF4D42F049C3501478DCE3D3B4D836CA76F68F2C594DE`。同目录校验文件已更新并回读。窗口观感待用户试用。
- 2026-12-01 用户明确授权重新编译供 Model 绘图、Tab 切换及 PSD 保存试用。检查主程序进程和固定 EXE 独占访问后构建成功，耗时 1 分 16 秒，日志为 `target/v1.4.1-model-trial-build.log`。本次产物为 AMD64，文件与产品版本均为 1.4.1，大小 39,224,832 字节，SHA-256 为 `F4B0257D3CE9BE150C72FAC95262CECC45130F43C2538DC34378E62F1FAED357`。校验文件已更新并回读。此前补测的三轮 Tab 切换、跨视图撤销及 PSD 分层重开已通过自动化测试，原生窗口试用待用户确认。
- 2026-12-01 复查主程序进程与固定 EXE 独占访问后构建。最终执行 `cargo build --release --offline --locked --bin unity_yaml_viewer`，耗时 1 分 17 秒，日志为 `target/v1.4.1-model-paint-final-build.log`。
- `target/release/unity_yaml_viewer.exe` 为 AMD64，文件与产品版本均为 1.4.1，大小 39,224,832 字节，SHA-256 为 `BAB492DF7141FED76E6383831849B942F6F38ABA1362AE240EAACA974D2F27B0`。同目录校验文件已更新并回读。
- 已通过 147 项图像编辑测试和 2 项模型投射验证。实际 Ivy FBX 可加载并生成纹理预览。Model 和 Image 共用图层与撤销，模型页可更换 FBX 和贴图，支持 PNG/TGA 初始贴图另存为分层 PSD。CPU 模型视图的实机交互、接缝笔刷足迹与大模型性能待试用。

# 1.4.0 主程序正式发布

- 已于北京时间 2026-11-30 14:54:56 正式发布。[v1.4.0](https://github.com/EkyoZZ/UnityYAMLViewer/releases/tag/v1.4.0) 为主程序正式最新版。Release ID 为 463009037，标题与标签一致，标签指向用户提交 `9d5f386bec3a63f94a98e591effbc687c8179445`。[版本记录](docs/versions/1.4.0.md) · [发布说明](docs/releases/1.4.0.md)
- Windows x64 附件 `UnityYAMLViewer-v1.4.0-windows-x64.exe` 的文件版本和产品版本均为 1.4.0，大小为 38,896,640 字节，SHA-256 为 `99098e4b40268b8910b5376b6dc490a7d461cd42ff1a9604eb7f568f5b1ea40b`。GitHub 返回的附件大小和哈希与本地构建一致。
- 已复核 EXE 架构为 AMD64。构建日志位于 `target/v1.4.0-release-build.log`，本地校验单和远端核验记录位于 `target/releases/v1.4.0/`。

## 1.4.0 图集顶点简化本地测试构建

- 2026-11-30 经用户确认，检查主程序进程与固定 EXE 独占访问后，执行 `cargo build --release --locked --offline --bin unity_yaml_viewer`。构建耗时 1 分 45 秒，日志为 `target/v1.4.0-atlas-corner-build.log`。
- `target/release/unity_yaml_viewer.exe` 为 AMD64，文件与产品版本均为 1.4.0，大小为 39,161,856 字节，SHA-256 为 `79265384DC1A80BC262C670507E785E205A46E3B0872BD6D2720E049A12F6A65`。同目录校验文件已更新并回读。用原 `atlas2.uyatlas` 复跑 43 项序列、图集和导出测试，全部通过。主程序界面与 Unity 导入待试用。

## 1.4.0 FBX 预览缓存本地测试构建

- 2026-11-30 用户关闭主程序并确认后，复查主程序进程与固定 EXE 独占访问，通过后执行 `cargo build --release --locked --offline --bin unity_yaml_viewer`。Cargo 耗时 1 分 22 秒，日志为 `target/v1.4.0-fbx-preview-cache-build.log`。
- `target/release/unity_yaml_viewer.exe` 为 AMD64，文件版本与产品版本均为 1.4.0，大小为 39,148,032 字节，SHA-256 为 `6502C5DB71696B2FD625C27CA9BE8D2ECC5B1792C57E42E2EE5B3ECCDD40C7B4`。同目录校验文件已更新并回读。已通过 4 项独立 FBX 测试、16 项模型预览测试和 3 项缓存测试。原生界面重开模型待试用。

## 1.4.0 图集与 FBX 本地测试构建

- 2026-11-30 经用户确认并检查主程序进程及固定 EXE 的独占访问后，执行 `cargo build --release --locked --offline --bin unity_yaml_viewer`。本次 Windows x64 测试版包含 Polygon 凹轮廓优化、旧动作对子骨骼的兼容，以及 FBX 欧拉旋转减键。Cargo 报告耗时 1 分 31 秒，日志为 `target/v1.4.0-atlas-fbx-test-build.log`。
- 已核对 `target/release/unity_yaml_viewer.exe` 的 PE 架构为 AMD64，文件版本与产品版本均为 1.4.0。大小为 39,258,112 字节，SHA-256 为 `86D8909AF04D364D006427ECF453CD9A0FF1275EE565731699E9737DA3DD1EAE`。同目录的 `.sha256` 已更新并回读，主程序界面待试用。

## 1.4.0 发布后的 Polygon 本地测试构建

- 2026-11-30 已将图集凹多边形和密集排布修复编入 Windows x64 主程序。经用户确认，检查主程序进程及固定 EXE 独占访问后，执行 `cargo build --release --locked --offline --bin unity_yaml_viewer`，耗时 1 分 25 秒。
- `target/release/unity_yaml_viewer.exe` 为 AMD64，文件和产品版本均为 1.4.0，大小 39,110,144 字节，SHA-256 为 `E6875144A7A7B3EE14104426CA058005159F320E3163FDBDFC481C7AD2367F5D`。相邻的 `.sha256` 文件已更新并回读。日志位于 `target/v1.4.0-polygon-concave-build.log`。本地试用工程位于 `ref/atlas_test2/1024x512/atlas_test2.uyatlas`，关联素材和 Unity 回归结果见[版本记录](docs/versions/1.4.0.md)。

## 1.4.0 开发期间的测试构建

下列文件在 v1.3.9 发布之后生成，用于验证 1.4.0 的功能。文件版本与哈希按当时产物记录。

- 2026-11-30 已将视频右键菜单的实时字幕设置侧边展开调整编入 Windows x64 测试版。编译前已检查进程和固定 EXE 的独占访问，Release 构建耗时 1 分 14 秒。`target/release/unity_yaml_viewer.exe` 为 AMD64，文件与产品版本均为 1.3.9，大小 38,904,832 字节，SHA-256 为 `F9CF504551BCEFB537E2EB2E4E76717CA27A152C9F8AEA4FF05296A8F0626229`。同目录校验文件已更新并回读。构建日志见 `target/v1.3.9-live-settings-menu-build.log`。

- 2026-11-30 已将 PNG／TGA 预览原位 Alpha Bleed 与视频字幕控件调整编入 Windows x64 测试版。构建前已确认固定 EXE 未运行且可独占访问，Release 构建耗时 1 分 35 秒。`target/release/unity_yaml_viewer.exe` 为 AMD64，文件与产品版本均为 1.3.9，大小 38,918,144 字节，SHA-256 为 `634E9B71A0DB034F27C85F45E42334F66AC4B2E87BF9309B230C95F92CDA90B4`。同目录校验文件已更新并回读。构建日志见 `target/v1.3.9-preview-bleed-subtitles-build.log`。

- 2026-11-30 已构建包含 `.uyatlas` 共享背景与关闭提示修复、八邻域 Alpha Bleed 的 Windows x64 本地测试版。固定 EXE 编译前通过进程与独占访问检查，Release 构建耗时 1 分 26 秒。已核验 `target/release/unity_yaml_viewer.exe` 为 AMD64，文件与产品版本均为 1.3.9，大小 39,048,192 字节，SHA-256 为 `177AFE66CBDA8857242F7FD222E36F7CE0F287BBBC15446222C5B791469C4CBE`，同目录校验文件已更新并回读。构建日志为 `target/v1.3.9-atlas-project-background-build.log`。

- 2026-11-30 已构建整页 Alpha Bleed、Polygon 按源图矩形保留隐藏 RGB、清除时跳过透明源像素的 Windows x64 测试版。发布配置编译耗时 1 分 17 秒。固定 EXE 在编译前通过进程和独占访问检查，编译后核对了 AMD64 架构、文件版本与产品版本 1.3.9。产物 `target/release/unity_yaml_viewer.exe` 大小 38,984,192 字节，SHA-256 为 `AF7B0296E1AAD371085AB70166931D23D29FCF791BD857DD04B144468AC434FB`，同目录校验文件已回读。全量主程序回归 712 项通过，21 项忽略。构建日志为 `target/v1.3.9-atlas-page-bleed-build.log`。

- 2026-11-27 已构建包含图集页签缩放、通道与线框、应用内导出提示、透明像素 RGB 清理和间距 Alpha Bleed 的 Windows x64 测试版。编译前已检查进程并独占打开固定 EXE。产物 `target/release/unity_yaml_viewer.exe` 已核验为 AMD64，文件版本与产品版本均为 1.3.9，大小 39,013,888 字节，SHA-256 为 `6568045611986024BAB4BC3B5E594ABDA3B973C29B7B752622DFA0E345A7A8FE`。同目录校验文件已更新并回读。Release 构建耗时 1 分 18 秒，日志为 `target/v1.3.9-atlas-preview-alpha-build.log`。

- 2026-11-27 已构建含设置语言入口、独立 .uyatlas 工程、RGBA / A 预览、预乘 Alpha 导出与多边形斜边拟合改进的 Windows x64 测试版。编译前检查了主程序进程与固定 EXE 独占访问。产物 `target/release/unity_yaml_viewer.exe` 的 PE 架构为 AMD64，文件版本和产品版本均为 1.3.9，大小 38,914,560 字节，SHA-256 为 `47285C0676A1A58C7C541FDD4353C4A50296953880CFEEB8F517941427EF2D69`。同目录校验文件已更新并回读。构建耗时 1 分 21 秒，日志为 `target/v1.3.9-atlas-language-build.log`。

- 2026-11-27 已构建包含图集目录拖入、透明扩边、可选 Alpha Bleed 和三个模式列表折叠按钮的 Windows x64 测试版。构建前已检查主程序进程及固定 EXE 独占访问。产物 `target/release/unity_yaml_viewer.exe` 的文件版本与产品版本均为 1.3.9，大小 38,633,984 字节，SHA-256 为 `FCD6205EF2FB82AA8D3FC2D3FBA06175F5E4A63F1A0C8516F4AEDBDCB30AC1AA`。已更新并回读同目录校验文件。Release 构建耗时 1 分 28 秒，日志为 `target/v1.3.9-atlas-folder-bleed-build.log`。

- 2026-11-27 已构建包含画中画 FFmpeg 输入参数兼容修复、序列图集和多图切换居中的 Windows x64 测试版。编译前已确认主程序未运行且目标 EXE 可独占访问。产物 `target/release/unity_yaml_viewer.exe` 的文件版本和产品版本均为 1.3.9，大小 38,693,888 字节，SHA-256 为 `4FB2656763ECF90B80760EF93841D8D9822422AA0B8BD37140D26CC0380E80BF`。同目录校验文件已更新，构建日志为 `target/v1.3.9-atlas-pip-build.log`。用户已确认同事在原设备上复测画中画通过。Unity 编辑器实际导入待验证。

- 2026-11-27 已构建 Windows x64 主程序，包含预览缩放、PSD 智能对象写回与栅格化、绘图填色以及 Prefab 动画采样修复。产物为 `target/release/unity_yaml_viewer.exe`，文件和产品版本均为 1.3.9，大小 38,480,384 字节。SHA-256 为 `899151482371019D9B30A0DC1C1438B756C59C6777206E76A907336AB6D69DCA`，同目录校验文件已同步。构建日志在 `target/v1.3.9-preview-smart-objects-build.log`。

# 1.3.9 主程序正式发布

- 北京时间 2026-11-27 15:22:42 已正式发布主程序 [v1.3.9](https://github.com/EkyoZZ/UnityYAMLViewer/releases/tag/v1.3.9)。GitHub Release ID 为 460274759，标题与标签一致。已核对标签指向用户提交 `05ff1295b151f608dd288ce01603c858fad9d929`，Latest 指向此正式版。[仓库发布说明](docs/releases/1.3.9.md)
- 唯一公开附件为 `UnityYAMLViewer-v1.3.9-windows-x64.exe`。GitHub 返回的 38,572,544 字节和 SHA-256 `89C05055B50EBA20EAE00FAA7A7B5F0AA5E07A83FFBAA071ED38A424D417A305` 与实测 EXE 一致。本地核验记录位于 `target/releases/v1.3.9/published-verification.json`。

# 1.3.9 本地测试构建

- 2026-11-26 用户授权后检查进程与目标 EXE 独占均通过，1.3.9 本地 Release 构建成功。文件与产品版本均为 1.3.9，大小 38206464 字节，SHA-256 31252c5c23b03afd59721c8e42625839401e3afb6a4a39f37a2ce4a3279d2897，已同步本地校验文件。包含纯摄像头画内倒计时、画中画录制切换保留画面及录制链路调整。实际设备帧率和首帧耗时待实测。

- 2026-11-26 编译前通过进程及目标 EXE 独占检查，1.3.9 本地 Release 构建成功。文件及产品版本均为 1.3.9，大小 38120960 字节，SHA-256 f0dd9a45fab8079cf4d0db3dfd34ac37d1717ddd01cfc018d0a344a05a71bbff，已同步本地校验文件。包含绘 Tile 窗口闪烁修复、录屏历史缩略图与待机画中画 GPU 叠放。界面和设备待实测。

- 2026-11-26 用户授权编译，进程和目标 EXE 独占检查通过。包含预览布局修复、设备设置分组和绘图快捷键的本地 Release 构建成功。文件及产品版本均为 1.3.9，大小 37908992 字节，SHA-256 0e8ac561c4628f517c42c76295cf50adff131b06e7c340b2110e579028fdc28f，本地校验文件已同步。预览画面、改键和 Wacom 待实测。

- 2026-11-26 用户关闭应用后，进程及目标 EXE 独占检查通过。摄像头预览画布测试版 Release 构建成功。文件和产品版本均为 1.3.9，大小 38022656 字节，SHA-256 b7fd2e48d7f1314b6752698597901b96c67f0c20437cdcef96e32ac16d1a7611，已同步本地校验文件。USB 摄像头、预览窗口及成片画面待实测。

- 2026-11-26 经用户关闭主程序并授权，目标 EXE 独占检查通过，录制控件测试版 Release 构建成功。文件及产品版本均为 1.3.9，大小 37895168 字节，SHA-256 `52cd7037f1fb3a27b96b9b88dcf8aaa554d112e9ef08b21201d9efa49e4ca524`，已同步本地校验文件。日志为 `target/v1.3.9-camera-controls-build.log`。录制方式切换、实时静音及画中画摄像头开关待实测。

- 2026-11-26 经用户授权编译摄像头、麦克风和画中画测试版，进程和目标 EXE 占用检查通过。本地 Release 构建成功，文件及产品版本均为 1.3.9，大小 37905920 字节，SHA-256 `7d5e9af2b24cc551053e56b446ef9c7de824bbea41d2988d87fef39f27ff3111`，已同步本地校验文件。构建日志为 `target/v1.3.9-camera-pip-build.log`。实体 USB 摄像头、麦克风、录制期间移动及捕获排除待实测。

# 1.3.8 正式发布

- GitHub Release 459136897 已于北京时间 2026-11-26 16:33:35 正式发布。标题和标签均为 v1.3.8，标签指向 `0bdf18a04f2d0b8b142aced27f8599f175862f8e`，已核对 Latest。仅上传已实测的 Windows x64 EXE，远端大小和 SHA-256 与本地候选一致。核验记录位于 `target/releases/v1.3.8/published-verification.json`。

# 1.3.8 本地测试构建

- 2026-11-26 经用户授权编译独立 FBX 单面剔除修复测试版，进程和目标 EXE 占用检查通过。本地 Release 构建成功，文件及产品版本均为 1.3.8，大小 37605376 字节，SHA-256 `250de383318cde1e2f3660beede16e1b808af53b1ed6f0bde46715ce4b96f9e9`，已同步本地校验文件。构建日志为 `target/v1.3.8-cull-back-build.log`。

- 2026-11-26 经用户授权编译材质槽对齐测试版，进程与目标 EXE 占用检查通过。本地 Release 构建成功，文件及产品版本均为 1.3.8，大小 37602304 字节，SHA-256 `d74345cc0c7fb50fdbc97a69b9f5c11dcef0079d3e2e550e99a148579fd8d7d7`，已同步本地校验文件。构建日志为 `target/v1.3.8-material-alignment-build.log`。

- 2026-11-26 经用户授权编译独立 FBX 左右对比测试版，进程和 EXE 占用检查通过，本地 Release 构建成功。文件及产品版本为 1.3.8，大小 37602304 字节，SHA-256 `f90d54ef2bbc0d15813735e1a2ab100227a632772067bf960b5742a8b8017b9e`，已同步本地校验文件。日志为 `target/v1.3.8-standalone-fbx-comparison-build.log`。

- 2026-11-26 经用户授权编译材质槽按钮测试版，进程和 EXE 占用检查通过，本地 Release 构建成功。文件及产品版本为 1.3.8，大小 37,586,944 字节，SHA-256 `3b8fedb1c5e078d5223c129c6e5b106f196efb76c8205bd2837077996ea027ce`，已同步本地校验文件。日志为 `target/v1.3.8-material-slot-build.log`。

- 2026-11-26 经用户授权构建独立 FBX 时间轴布局测试版。进程和目标 EXE 独占访问检查通过，`cargo build --release --locked --offline` 成功。产物 `target/release/unity_yaml_viewer.exe` 的文件和产品版本均为 1.3.8，大小 37,724,160 字节，SHA-256 `89aa55a6effaf70f1df95637e8d83a8752267581c489f658120d2e037880dd94`，已同步本地校验文件。构建日志为 `target/v1.3.8-timeline-layout-build.log`。时间轴布局及滚动操作待实测。

- 2026-11-26 经用户授权构建独立 FBX 关键帧优化测试版。进程和目标 EXE 独占访问检查通过，`cargo build --release --locked --offline` 成功。产物 `target/release/unity_yaml_viewer.exe` 的文件和产品版本均为 1.3.8，大小 37,763,072 字节，SHA-256 `7814cff981ea6da8d7f5c5e01ceff7cdf4480b9d181b0bcdc690bfd341a0a65c`，已同步本地校验文件。构建日志为 `target/v1.3.8-standalone-fbx-optimization-build.log`。独立动作减键预览及保存待实测。

- 2026-11-26 经用户授权构建独立 FBX 预览测试版。进程和目标 EXE 独占访问检查通过，`cargo build --release --locked --offline` 成功。产物 `target/release/unity_yaml_viewer.exe` 的文件和产品版本均为 1.3.8，大小 37,494,272 字节，SHA-256 `be8169d350ddac9137d584555b6405c601d26aca1cf20b3f64b2d6e30d1dd216`，已同步本地校验文件。日志为 `target/v1.3.8-standalone-fbx-build.log`。包含同目录自动识别及手动重新扫描，姜饼人的实际贴图、拖放、时间轴和蒙皮待测试。

- 2026-11-26 经用户授权构建 FBX 保存测试版。进程及目标 EXE 独占访问检查通过，`cargo build --release --locked --offline` 成功。产物 `target/release/unity_yaml_viewer.exe` 的文件和产品版本均为 1.3.8，大小 37,353,984 字节，SHA-256 `a3ded0120fcd5cdb21d734d1dd2314606ad4c98f6f56b067cca1f3c399b1ec4d`，已同步本地校验文件。日志为 `target/v1.3.8-fbx-save-build.log`。用户将测试 children@listen 的保存及 Unity 重新导入后的引用。

- 2026-11-26 经用户授权重编固定取景测试版。进程及 EXE 独占访问检查通过，`cargo build --release --locked --offline` 成功。产物 `target/release/unity_yaml_viewer.exe` 的文件和产品版本均为 1.3.8，大小 37,283,840 字节，SHA-256 `ff6e459ea2326b22943c2de9d0ea1a6a989fcfa3210f02665791c7a907e76651`，已同步本地校验文件。日志为 `target/v1.3.8-fixed-framing-build.log`。原预览 2D 和 3D 的固定取景及影子表现待实测。

以下为上一轮构建记录。

- 2026-11-26 经用户授权构建。主程序进程检查和目标 EXE 独占访问检查通过，`cargo build --release --locked --offline` 成功。
- 产物为 `target/release/unity_yaml_viewer.exe`，文件及产品版本均为 1.3.8，大小为 37,328,384 字节。SHA-256 为 `3667161ef590395149f9f793ff7d540e5c037acd5f6b99716713906592c84af4`，已同步本地校验文件。构建日志位于 `target/v1.3.8-animation-comparison-build.log`。
- 包含关键帧优化的左右同步对比窗口及单独预览的草稿标签。实际动作和界面待验证。

# 1.3.7 正式发布

- 用户确认文字改色验证通过。发布候选 target/releases/v1.3.7/UnityYAMLViewer-v1.3.7-windows-x64.exe 与已验证 EXE 一致，36,965,376 字节，SHA-256 `ab7c79514b6807f2fa13d56e2527b87ee36bf7bffcb2cb2e068b978d324be629`，PE AMD64。发布说明位于 docs/releases/1.3.7.md。已发布 [v1.3.7](https://github.com/EkyoZZ/UnityYAMLViewer/releases/tag/v1.3.7)，标签指向 `db6afaa43fbfc2a4bc37c16af4357c7cb78b0573`，附件哈希与大小及 Latest 已核对。

# 最新PS安装器本地构建：0.1.0

## 2026-11-19 安装器版本比较本地构建完成（未更新公开附件）

- 用户明确授权编译插件安装器；事前检查ps-tile-installer进程未运行且固定目标EXE独占访问通过。cargo build --release --locked --offline 成功，耗时3.51秒，无构建警告。
- 产物 plugins/photoshop-isometric-tile/installer/target/release/ps-tile-installer.exe，文件／产品及插件版本均0.1.0，5262336字节，SHA-256 94313a5daa2e111727889a8c0f93002166cf86291c5c71a78d4a7f730d74d759，完成时间2026-11-19T20:25:47.6402895+08:00。十个内嵌运行文件与当前插件源码逐字节匹配，本地.sha256已更新。
- 包含安装／更新／同版本覆盖安装的比较和提示、阻止较新部署降级、卸载文件计数修正。此前cargo check --tests已通过，Rust用例仅编译未运行；本次未自动运行安装器、未安装／覆盖插件，实际按钮和安装行为待用户验证。
- 未重编主程序，未创建或更新Release、附件及在线版本清单；公开ps-v0.1.0仍为此前安装器。日志target/ps-version-action-release-build.log，事前检查及核验分别为target/ps-version-action-release-preflight.json、target/ps-version-action-release-verification.json。

以下为历史交接记录。

# 最新本地验证构建：1.3.7

## 2026-11-19 最新本地验证构建完成（未发布）

- 用户明确授权，构建前确认主程序未运行且固定EXE独占访问通过。cargo build --release --locked --offline 成功，耗时1分16秒，仅spine38既有警告与VideoSettings::configure未使用警告。
- 产物 target/release/unity_yaml_viewer.exe，文件／产品版本均1.3.7，34075648字节，SHA-256 94e38ffcec400f57bfa8646164ce7cf14ab4543a563302b7cbdfe3789ab9c763，完成时间 2026-11-19T18:51:38.5099027+08:00。251项构建输入前后未变化，本地.sha256同步。未自动启动、未发布。
- 包含统一BaseLayer、原生Tile窗口拖放坐标修正与导入结果、连通同色填充及仅“填充(G)”提示、加减SVG简化、主题Tab及缩放位置调整、Slot选中高亮、1×1快捷与Slot隐藏、设置／素材库／图层标题字号及素材库折叠。保留此前六边形、素材库、Q/W/H和可拖动工具栏等修改。
- 编译成功不代表实机验证通过；素材拖入、填充、标题折叠、Slot状态与工程读写仍待用户运行验证。证据 target/v1.3.7-tile-ui-release-preflight.json、target/v1.3.7-tile-ui-release-build.log、target/v1.3.7-tile-ui-release-verification.json、target/v1.3.7-tile-ui-build-inputs.json。

以下为历史交接记录。

# 最新本地验证构建：1.3.7（2026-11-19 18:13，未发布）

## 2026-11-19 18:13 本地验证构建完成（主程序未发布）

- 用户明确授权编译；事前确认 unity_yaml_viewer 未运行且固定 EXE 独占访问通过。cargo build --release --locked --offline 成功，耗时57.55秒；保留spine38既有警告、VideoSettings::configure及仅测试使用的replace方法未使用警告，无编译错误。
- 产物 target/release/unity_yaml_viewer.exe，文件／产品版本1.3.7，34132992字节，SHA-256 d1014367e80e92069f9dc0efad6b9611b8ae163d38b0d04cedfbaf8442f8bf56，完成时间2026-11-19T18:13:59.3492501+08:00。已核对251项构建输入在编译前后不变，本地.sha256同步；包含当前未提交源码修改，未自动启动。
- 包含矩形／菱形／两种六边形、工程素材库及固定BaseLayer、素材缩略图／外部拖入／右键移除、合并有边界Q／无边界W与回中心H、工具栏拖动位置记忆与边界约束、设置折叠、统一Slot数字编号，以及此前图层交互、PS下载详情等修改。工程格式5兼容读取1–4。
- 仅本地编译，不发布主程序、不更改PS Release或在线清单。真实界面、数位板、文件拖拽、工程保存重开、PS下载及工具栏位置恢复仍待用户验证；构建成功不等于实机全面通过。
- 日志及证据：target/v1.3.7-materials-release-preflight.json、target/v1.3.7-materials-release-build.log、target/v1.3.7-materials-release-verification.json、target/v1.3.7-materials-build-inputs.json。

以下为历史交接记录。

# 最新状态：PS 0.1.0 已发布，主程序 1.3.7 仅本地构建


## 2026-11-19 PS 插件 0.1.0 正式发布

- 用户通知 Git 已提交并授权发布。发布前本地与远程 master 均为 8eb8396；候选安装器与已保存源码输入哈希一致，复用既有授权构建，未重编安装器。
- [GitHub Release](https://github.com/EkyoZZ/UnityYAMLViewer/releases/tag/ps-v0.1.0)，Release ID 451041187，显示标题 v0.1.0，标签 ps-v0.1.0，正式版、非草稿、非预发布；发布时间 2026-11-19T08:09:04Z。
- 唯一公开附件 PS-Tile-Installer-v0.1.0-windows-x64.exe，5246976 字节，SHA-256 38e75e85e0da9b74010d9e0099a9c945612922207239545e9d9587b645aad490；GitHub 返回大小及 digest 与本地一致。未上传重复校验附件。
- make_latest=false，发布前后主程序 Latest 均为 v1.3.6。附件核验后将 updates/ps-tile.json 改为 published=true 和实际发布地址，通过 GitHub 提交 593b1cfa0ce3519822e8bf23c2d36fe3dbcb9bbe 更新 master，本地已快进同步。
- 主程序实际使用的 raw.githubusercontent.com 清单地址实测 HTTP 200，返回 0.1.0、published=true 及正确发布地址。该读取是本轮发布核验，不是应用自动查询；应用仍仅按钮点击查询。
- 发布、附件与清单证据位于 target/releases/ps-v0.1.0/。插件已发布不代表所有 PS 笔触及宿主全面通过，已有软笔接缝和历史交互限制保留。

## 2026-11-19 主程序 1.3.7 本地验证构建（未发布）

- 用户明确授权编译；构建前确认 unity_yaml_viewer 未运行，固定目标 EXE 独占访问通过。cargo build --release --locked --offline 成功，耗时 2 分 01 秒，仅既有 spine38 与 VideoSettings::configure 警告。
- 产物 target/release/unity_yaml_viewer.exe，文件／产品版本均 1.3.7，33868288 字节，SHA-256 73cdd25ac80d953446c240cc1cce1bfd4fe1987cf24e6db067078e8cd014364d；北京时间 2026-11-19 16:09:23 完成。旁存本地 .sha256，未自动启动。
- 构建源码为 8eb8396，后续 593b1cf 仅更新在线清单，不影响构建输入。已核验在线公开清单能返回 PS 0.1.0；用户需打开像素 Tile → Photoshop 插件 → 检查 PS 插件更新验证实际界面及网络。
- 日志 target/v1.3.7-local-release-build.log，产物核验 target/v1.3.7-local-release-verification.json。主程序 1.3.7 未创建 Release 或上传附件；主程序 Latest 仍为 v1.3.6。

以下为历史交接，状态以本节为准。

# 1.3.7 版本与记录迁移（2026-11-19）

- 主程序 Cargo.toml／Cargo.lock 升至 1.3.7；PS 插件／安装器保持 0.1.0。发布后开发记录迁入 docs/versions/1.3.7.md，1.3.6 保留发布核验与附件清理历史，关于摘要恢复发布核验提交 14127d6 内容。
- 新版关于摘要七语言同步，默认 1.3.7／1.3.6 两版，更早历史重开收起。实际界面仍待运行验证。
- 本轮验证：cargo check --tests --locked --offline 通过（18.59 秒，target/version-1.3.7-check.log），仅保留既有 vendor 警告；未生成或运行测试 EXE。原始迁移内容完整性、索引默认两版／重开收起及全部七语言完整性静态检查通过，git diff --check 通过。实际界面仍待运行验证。
- 本轮不生成可执行程序、不更新 GitHub；下方旧构建和发布记录保留历史事实，不代表 1.3.7 已构建或发布。

# 录屏线框状态颜色（2026-11-16，未重建）

- 选区／倒计时／启动准备保持绿框，收到实际首帧录制通知后切红框，停止或异常结束恢复绿框。`ui.rs` 从 `Job.started` 与 `stopping` 派生状态，`outline.rs` 的目标状态包含颜色标志，原生线框刷新时绘制对应颜色；重新选区显式恢复绿色。
- 捕获排除、尺寸和鼠标穿透沿用现有行为；停止后不会恢复区域鼠标拦截。`cargo check --locked --offline` 通过，日志 `target/recording-frame-color-check.log`；中英文指南、版本记录与七语言关于摘要同步。
- 未生成 EXE、未运行应用、未发布。实际颜色切换、取消／失败、重复录制及捕获排除待运行验证；现有 EXE 仍为下述 16:54 构建，不含本节修改。

# 1.3.6 本地 Release 构建完成（2026-11-16 16:54:09，未更新 GitHub 附件）

- 用户明确授权编译；构建前进程与 EXE 独占访问检查通过。`cargo build --release --locked --offline` 成功，61.71 秒，仅有既有警告。产物 `target/release/unity_yaml_viewer.exe`，文件／产品版本 1.3.6，33,484,800 字节，SHA-256：`07170FAE030A2674F94A2FA141E5EC1DB65AF43BCEBAE0DA35DEBB8B3703CC4F`。
- 包含矢量倒计时居中、外部音轨试听／波形、轨道连续编号、独立字幕预览、“无音轨／无字幕”及工程预览选择保存，连同此前录屏和交互修复。沿用先前编译检查、FFmpeg 解码及几何预览验证；本轮没有运行新应用，实际窗口、高 DPI、切轨／静音／字幕与工程重开仍待运行验证。
- 记录：`target/recording-vector-release-preflight.json`、`target/recording-vector-release-build.log`、`target/recording-vector-release-build-status.json`、`target/recording-vector-release-verification.json`。没有更新 GitHub 附件、历史发布副本或版本号，没有提交／推送；下方未重建描述保留此前修改时点事实，当前本地产物已包含相关调整。

# 倒计时矢量数字居中（2026-11-16，未重建）

- `src/screen_record/countdown.rs` 将字体数字替换为加粗圆润的矢量 3、2、1，以包含笔画粗细的图形边界中心对齐圆心，统一可见高度；不改变计时和原生窗口逻辑。
- `cargo check --locked --offline` 通过（`target/recording-countdown-vector-check.log`）；源码曲线的 3 数字 × 6 缩放共 18 项几何居中检查通过，预览已检查。证据 `target/recording-countdown-vector-geometry.json`，图片 `target/recording-countdown-vector-preview.png`；实际应用窗口、高 DPI／混合缩放与录制操作待验证。
- 中英文指南、版本记录与七语言关于摘要同步。未生成 EXE、未运行应用、未发布；现有 EXE 仍为下述 16:00 构建，不包含本节及后续编辑轨道预览修改。

# 编辑轨道预览调整（2026-11-16，未重建）

- 外部音轨接入波形／试听，下拉列表与右侧“音轨1、音轨2……”统一编号。音轨下方增加字幕预览下拉菜单；两者始终提供“无音轨／无字幕”，关闭预览不改变导出勾选或 ASS 烧录。
- 编辑字幕默认关闭，不再继承播放页会话、不自动扫描外挂或按语言启用。内嵌／外部文字字幕显式选择后按绝对流编号提取；图形字幕预览不支持，原画面压制字幕不可隐藏。工程兼容保存／恢复预览来源与关闭状态，路径重定位沿用既有轨道引用。
- 新模块 `src/media_preview/edit_audio.rs` 保存来源身份及菜单构造；编辑入口、轨道列表、字幕会话与工程序列化相应更新。`cargo check --tests --locked --offline` 通过，新增 5 项 Rust 回归用例仅编译；FFmpeg 外部音轨、静音尾部、内嵌／外部字幕流提取验证通过，证据 `target/editor-preview-tracks-verification.json`。
- 中英文指南／README、七语言关于摘要和菜单文字同步。未编译 EXE、未运行新应用、未发布；实际下拉菜单、字幕消失、切轨／静音和工程重开仍需运行验证。现有 EXE 仍为下述 16:00 构建，不含本节更改。

# 1.3.6 本地 Release 构建完成（2026-11-16 16:00:48，未更新 GitHub 附件）

- 用户授权编译，构建前进程与目标 EXE 独占访问检查通过；`cargo build --release --locked --offline` 成功，约 61 秒，仅有既有警告。产物 `target/release/unity_yaml_viewer.exe`，文件／产品版本 1.3.6，33,397,248 字节，SHA-256：`D384B8AFFE934CAEA2609029B67C4E12EC7B9CF682DFA67CF429E03E514A960B`。
- 包含录屏进入编辑无声修复、视频音轨波形／切换、时间戳对齐与尾部静音、录屏结束后的绿框穿透、字幕框收窄及此前倒计时修正。此前编译检查及 FFmpeg 音频核验通过，实际界面与扬声器试听待验证；未自动启动应用。
- 日志／证据：`target/video-edit-audio-release-build.log`、`target/video-edit-audio-release-preflight.json`、`target/video-edit-audio-release-verification.json`。未替换 GitHub 附件或历史发布副本，没有提交／推送；下方“未重建”保留先前源码修改时点事实。

# 视频编辑音轨与录屏试听（2026-11-16，未重建）

- 修复录屏结果／历史直接进入编辑漏选音轨导致无声；与编辑列表添加文件共用默认音轨初始化。视频时间轴加入内嵌音轨波形，左侧多轨切换同步试听与波形并保留位置和范围；无音轨保留原布局。导出音轨勾选及外部添加音轨不受预览切换影响，外部音轨尚不参与试听。
- 波形／视频编辑试听按时间戳对齐，短音轨尾部试听补静音并限制当前范围；解码错误记录 error.log。cargo check --locked --offline 通过；FFmpeg 多音轨、短／长／延迟／跳到音频结束后静音及用户录屏非零 PCM 核验通过，target/video-edit-audio-verification.json。实际界面与扬声器试听待构建验证。
- 中英文指南、README 能力概览、七语言关于摘要及版本记录同步；每语言 11 条、默认最近两版、重开收起配置核对通过。cargo check --tests --locked --offline 及 git diff --check 通过（target/video-edit-audio-tests-check.log），未运行 Rust 测试。没有生成新 EXE、没有替换 GitHub 附件；现有本地 EXE 仍为倒计时构建，不含本次、绿框穿透及字幕框收窄。

# 录屏结束后绿框保持鼠标穿透（2026-11-16，未重建）

- src/screen_record/ui.rs 独立保存线框交互状态：录屏任务结束即关闭线框拖动／缩放，只有再次进入选区才恢复；复用原生穿透样式并隐藏内部拖动层。工具条坐标输入及结果操作继续可用，修改坐标不恢复鼠标拦截。
- 中英文使用指南及七语言关于摘要同步；每语言 11 条、默认两版及重开收起配置已核对。`cargo check --locked --offline` 与 `git diff --check` 通过，日志 `target/recording-outline-passthrough-check.log`。实际底层软件鼠标操作、重新选区／移动／缩放待新构建验证。未生成 EXE、未更新 GitHub 附件；当前本地 EXE 仍是下述倒计时构建，不包含本次及字幕选择框宽度调整。

# 播放页字幕选择框收窄（2026-11-16，未重建）

- 用户截图指向视频信息行的字幕选择框；src/subtitle_player.rs 将最大宽度 180 改为 140 个逻辑像素，保留长名称省略／悬停全文及展开菜单最大 280。七语言关于摘要同步，索引配置不变。
- 本轮不生成 EXE，实际布局待新构建验证。当前本地 EXE 仍为下述倒计时修复构建，不包含本次宽度调整；GitHub 附件未改变。
- `cargo check --locked --offline` 与 `git diff --check` 通过；检查日志为 `target/subtitle-selector-140-check.log`。

# 1.3.6 倒计时修复已本地重建（2026-11-16，未更新 GitHub 附件）

- 用户明确授权编译；构建及测试前均确认程序未运行、目标 EXE 独占访问通过。cargo build --release --locked --offline 成功（72.50 秒）；target/release/unity_yaml_viewer.exe，文件／产品版本 1.3.6，33,551,872 字节，SHA-256：A4099A10E3660CFC6C68CE459959008C3D829EE73FB063928B5A73A427D6F111。包含透明窗口初始化、显示就绪后开始三秒准备和错误保留修正，仅保留既有警告。
- 新增倒计时针对性测试 2 项通过，日志 target/recording-countdown-visibility-tests.log；构建日志 target/recording-countdown-visibility-release-build.log，核验 target/recording-countdown-visibility-release-verification.json。未自动启动 GUI，实际数字、混合 DPI／多屏／全屏与关于窗口仍待运行验证。
- 本轮没有更新 GitHub 发布附件、target/releases/v1.3.6 历史副本或版本号，也未提交／推送。下方“未重建／测试仅编译”保留此前源码修改时点事实。

# 1.3.6 发布后倒计时源码修正（2026-11-16，当时未重建）

- 按用户最新要求修复中央数字不显示：winit 的鼠标穿透添加 WS_EX_LAYERED，原流程未初始化分层透明属性；现在在显示前补上 Alpha 255／LWA_ALPHA，保留鼠标穿透与捕获排除。倒计时从数字窗口就绪后开始，窗口准备阶段可取消，5 秒仍未就绪则报错，并记录 countdown.waiting／countdown.shown。
- cargo check --tests --locked --offline 通过，日志 target/recording-countdown-visibility-check.log；新增两项计时／取消回归用例仅编译。隐藏 Win32 窗口探针验证初始化和穿透／捕获排除兼容性通过，证据 target/recording-countdown-layered-probe.json；不等于实际应用视觉验证。
- 七语言关于摘要与错误提示、中英文指南同步；关于默认两版和重开收起配置不变。未生成新 EXE、未运行 Rust 测试或新应用 GUI、未发布；现有 EXE 与 GitHub 附件仍是原版本，后续需获得编译授权并检查程序占用后重建。实际数字、全屏／混合 DPI／多屏负坐标及关于窗口交互待验证。

# 当前发布：1.3.6（已正式发布）

- 2026-11-16，按用户反馈移除 GitHub v1.3.6 多余的 SHA256SUMS.txt 附件；EXE 原附件、正文、标签和 Latest／正式版状态均未变。GitHub 自带 SHA-256，后续不再上传重复校验附件；本地校验文件及大小／哈希核验继续保留，AGENTS.md 已补充约定。核验 target/v1.3.6-checksum-removal-verification.json。本轮仅清理该远程附件并回填本地记录，未编译或修改发布正文；以下双附件上传记录为首次发布时的历史事实。

- 用户明确授权发布到 GitHub。北京时间 2026-11-12 22:16:43 正式发布 v1.3.6，Release ID 443041359，显示标题仅 v1.3.6，非草稿、非预发布，latest API 已确认为最新稳定版。标签指向 3ae9149ebc048883dbd5fb1e7ef9cfeed120f39e；该提交相对构建基准仅增加发布资料，313 项构建输入字节一致，无需重新编译。
- 已上传 UnityYAMLViewer-v1.3.6-windows-x64.exe（33,457,664 字节）及 SHA256SUMS.txt；GitHub 返回的两个附件大小与 SHA-256 均与本地一致。EXE SHA-256：CF0392D497503E8158C6A425C595E09EDDCBD6F57543EACF6A07D864F54C326D。
- 发布地址：[v1.3.6](https://github.com/EkyoZZ/UnityYAMLViewer/releases/tag/v1.3.6)。公开正文使用已准备的更新内容和已知限制，中央大数字倒计时未显示仍明确保留。
- 发布前本地／远程 master 一致且工作区干净；用户已提交发布准备资料。未重新编译，未改动 v1.3.5 或其他历史 Release。发布核验：target/v1.3.6-publish-audit.json、target/v1.3.6-upload-verification.json、target/v1.3.6-published.json、target/v1.3.6-published-verification.json。
- 本轮发布后的状态回填仅修改本地文档，未自动提交／推送；下方准备、迁移及旧版本记录保留当时时点事实。运行验证范围仍以用户已确认的操作及既有测试记录为准。

# 1.3.6 正式版发布准备完成（尚未正式发布）

- 2026-11-12，用户明确授权编译及准备正式版。测试／构建前均确认程序未运行且目标 EXE 独占访问通过；Windows x64 Release 离线构建成功（69.28 秒），文件／产品版本均为 1.3.6；33,457,664 字节，SHA-256：CF0392D497503E8158C6A425C595E09EDDCBD6F57543EACF6A07D864F54C326D。未自动启动程序。
- 主程序 target/release/unity_yaml_viewer.exe；候选 target/releases/v1.3.6/UnityYAMLViewer-v1.3.6-windows-x64.exe。已核对二者哈希一致、PE 为 AMD64，文件／产品版本为 1.3.6；同目录 SHA256SUMS.txt 和 release-notes.md 已准备。
- 录屏 PCM 2 项、共用错误日志 1 项针对性测试全部通过。日志 target/v1.3.6-pcm-tests.log、target/v1.3.6-error-log-tests.log；构建日志 target/v1.3.6-release-build.log，核验 target/v1.3.6-release-verification.json。仅保留 spine38 既有 158 项及 VideoSettings::configure 未使用警告。
- 构建源码提交 2e56d71875afb7d6beb15468487afa1422e7ab5f；313 项构建输入快照 target/v1.3.6-prepared-source-manifest.json 已保存且构建前后相同。后续提交发布资料后仍需按快照核对；快照不作为编译器来源证明。
- 发布说明 docs/releases/1.3.6.md，版本状态与索引已同步。公开正文仅包含更新内容和使用限制；Release 显示标题仅 v1.3.6，计划为正式稳定版。
- 用户已确认录屏修复与已体验操作通过；中央大数字倒计时未看到，按要求暂不调整并在发布说明披露。没有把测试／构建成功当作所有设备或新 GUI 全面验证。
- 尚未提交本轮文档／推送、创建标签或 GitHub Release，也未上传附件。当前正式发布记录仍为 v1.3.5；不得仅因候选构建成功改为“已正式发布”。以下交接保留各自时点事实。

# 1.3.6 版本迁移交接（当时尚未构建此版号）

- 2026-11-12，按用户要求将 Cargo.toml／Cargo.lock 升至 1.3.6，并将 v1.3.5 标签之后的开发记录迁入 docs/versions/1.3.6.md。1.3.5 版本记录以 7089dc2 的发布核验补记为基线，关于摘要恢复 v1.3.5 标签内容；正式发布资料、标签、附件和哈希不变。
- 1.3.6 包含字幕生成／实时识别／翻译／缓存／独立编辑、字幕样式与导出优化、GPU 播放和图片预览改进、Windows 录屏与共用 error.log。最终范围及暂缓事项见版本记录；Moonshine／OPUS-MT 仅保留历史开发事实，已不提供入口。
- 用户确认录屏错误修复、其他已体验操作验证通过；中央大数字倒计时没有看到，按要求暂不调整。保留新构建关于界面及未覆盖环境的待验证状态，不宣称全部功能全面回归。
- 最近本地 EXE 仍为升级前开发版 1.3.5：target/release/unity_yaml_viewer.exe，33,502,720 字节，SHA-256：F4739FB0AC34BD4D4A36B588CD60AD354D67E29CC4D91B56A1669CC3AB21A52F。对应 target/recording-pcm-countdown-timeline-release-verification.json；它与 v1.3.5 正式发布附件不同。本轮不生成新 EXE，不提交／推送、打标签或发布。
- 关于窗口默认两版为 1.3.6／1.3.5，更早历史默认收起；新摘要具备七语言。下方旧交接、版号与各时点验证结论保留，最新状态以本节和 1.3.6 版本记录为准。
- 本轮 cargo check --tests --locked --offline 通过（18.64 秒，target/version-1.3.6-check.log）；未运行测试程序。迁移及七语言静态核对通过，28 版索引与默认两版／重开收起逻辑保持，发布后记录完整保留，1.3.5 发布资料与其他历史摘要未改变，原 EXE 哈希不变；证据 target/version-1.3.6-migration/verification.json。git diff --check 通过；新版本关于窗口的实际显示与交互待运行验证。

# 当前发布：1.3.5（已正式发布）

- 正式发布：用户确认 Git 已提交并明确授权发布；本地与远程 master 均为 3e192b9559222301dbd94d7187d7008300264574，258 项准备构建输入逐字节未改变，附件哈希与最新已核验产物一致，未重新编译。北京时间 2026-11-06 12:35:09 发布 v1.3.5，Release ID 436481768，显示标题仅 v1.3.5，非草稿、非预发布，latest API 确认为最新稳定版，标签指向已核对。附件 UnityYAMLViewer-v1.3.5-windows-x64.exe，31095296 字节，SHA-256：B85D5494321C768F78F2BA064010D860DA05E57A2C5531D32EAD93E667202CD3，GitHub 返回大小及 digest 核验通过。证据 target/v1.3.5-published-verification.json、target/v1.3.5-published.json、target/v1.3.5-release-asset.json。下文未发布、需重建及旧产物记录保留当时时点事实；不扩大实际运行验证范围。

# 1.3.5 最新发布候选已重建（未正式发布）

- 2026-11-06，索引式关于历史改造完成本地构建：用户明确授权，编译前确认程序未运行、目标 EXE 独占访问通过。cargo build --release --locked --offline 成功（53.64 秒），文件／产品版本均为 1.3.5，31095296 字节，SHA-256：B85D5494321C768F78F2BA064010D860DA05E57A2C5531D32EAD93E667202CD3。包含 index.json 控制版本顺序、默认显示数量及重开时折叠状态，以及 27 版七语言历史文档；仅保留 spine38 158 项既有警告。日志 target/v1.3.5-history-index-release-build.log，核验 target/v1.3.5-history-index-release-verification.json；target/releases/v1.3.5 下候选 EXE 与 SHA256SUMS.txt 已同步，附件副本哈希一致。258 项输入快照 target/v1.3.5-prepared-source-manifest.json 已更新，仅供提交后比较，不是编译器来源证明。未自动运行、未提交或发布；关于窗口实际语言切换／展开／重开仍待 GUI 验证。以下未重建及旧产物描述保留当时时点事实。

# 1.3.5 候选需要重建

- 索引方案最终验证：index.json 按明确顺序列出 27 版，默认显示前 2 版且每次打开收起旧历史；当前首两版为 1.3.5／1.3.4。索引加载及校验的 cargo check --tests --locked --offline 通过（13.16 秒，target/about-history-files-check.log），按索引再次核对 1,323 条七语言文本与迁移前完全一致。未生成新的 EXE，实际 GUI 待验证。

- 文档驱动历史验证：cargo check --tests --locked --offline 通过（target/about-history-files-check.log），仅保留 spine38 158 项及 egui_commonmark 1 项既有警告；git diff --check 通过。迁移基线 target/about-history-migration-baseline.json 与 27 份文档逐项比较，1,323 条七语言文本完全一致。未执行测试或生成新的 EXE；原候选需重建，GUI 切换／折叠待验证。

- 2026-11-06，关于更新历史改为文档驱动：将 main.rs 中 27 个版本的摘要及通用翻译表中对应的 189 行翻译迁入 docs/about-history/<版本号>.md，每文件包含七语言小节；逐项比对 1,323 条语言文本与原内容一致。index.json 统一管理版本顺序、默认显示数量及重开时的展开状态；build.rs 按索引校验并加载，索引首版必须匹配 Cargo.toml。界面只保留统一显示逻辑，语言切换即时选择对应小节，默认显示当前及上一版，其余历史统一折叠，重开恢复折叠的逻辑保留。格式与维护规则写入目录 README 及 AGENTS.md。不解析任意 Markdown／HTML，也不依赖外部文件随 EXE 分发。此前 1.3.5 EXE 不含本次修改，原发布候选需重新编译后替换；七语言切换及关于折叠实际 GUI 仍待验证。

# 1.3.5 发布准备完成（尚未正式发布）

- 2026-11-06，用户明确授权编译及准备发布。构建前确认程序未运行、目标 EXE 可独占访问；cargo build --release --locked --offline 成功（47.96 秒），文件／产品版本 1.3.5，31,088,640 字节，SHA-256：5B1E37F38AC4A09F5D3C152961592A3870FF55407D43A6C4EBC0051041A2C6F4。日志 target/v1.3.5-release-build.log，核验 target/v1.3.5-release-verification.json；附件副本 target/releases/v1.3.5/UnityYAMLViewer-v1.3.5-windows-x64.exe 与原产物哈希一致。发布说明 docs/releases/1.3.5.md 及索引已整理；未自动运行、未提交／推送／打标签或创建 GitHub Release。保留 spine38 158 项既有警告，实际界面待用户验证；此前未构建描述保留当时状态。

# 当前开发：1.3.5（未正式发布）

- 2026-11-06，版本升为 1.3.5，发布后记录迁入 docs/versions/1.3.5.md；同步索引、CHANGELOG 及关于七语言摘要顺序。历史产物信息保留。本轮不生成 EXE，最近本地产物仍为 1.3.4；关于界面待验证。

# 当前发布：1.3.4（已正式发布）

- 2026-11-06，小卡片本地构建完成：用户明确授权，测试及 Release 前均确认程序未运行、目标独占访问通过；卡片列数/对齐回归测试 1 项通过。Release 离线构建成功（45.04 秒），仅 spine38 既有警告。产物 target/release/unity_yaml_viewer.exe，版本 1.3.4，31,085,056 字节，SHA-256：9E9153A3EACF9C4FD864EF500526B0FA014D92F279BE715E581F718CBD5C1193。日志 target/iptv-small-cards-tests.log、target/iptv-small-cards-release-build.log，核验 target/iptv-small-cards-release-verification.json。已包含 76×70 卡片，实际默认三列待用户验证；未自动运行、未更新发布附件。下文未重建为此前时点记录。

- 2026-11-06，卡片缩小源码已完成，未重建：固定 76×70 点、间距 8 点，244 点内容宽可排 3 列，台标区域 64×38 点，保留默认侧栏宽度及动态列数。边界用例同步，cargo check --tests --locked --offline 通过（target/iptv-small-cards-check.log），GUI 待验证。当前 EXE 仍为此前 9606E15E… 产物，不含本次缩小。

- 2026-11-06，平铺分组/侧栏消失/电视快捷键修正版本地构建完成：用户明确授权，测试与 Release 编译前均确认程序未运行、目标 EXE 可独占访问。22 个不同回归用例全部通过（23 次执行，合组用例复核一次）；包含读取中及源报错后分组可见的无界面渲染检查、固定卡片网格边界与对齐、按钮焦点下方向键切台、Ctrl 切源循环/单源无效，以及原列表/参数/保存/台标/网速用例。cargo build --release --locked --offline 成功（45.15 秒），仅保留 spine38 既有 158 项警告。产物 target/release/unity_yaml_viewer.exe，文件/产品版本 1.3.4，31,085,056 字节，SHA-256：9606E15E11E63EBD5F83A3A16727F4CB88B81155AC23BF75239C423977E6F4AC。日志 target/iptv-flat-playlist-tests.log、target/iptv-flat-keyboard-tests.log、target/iptv-flat-rate-tests.log、target/iptv-flat-release-build.log；核验 target/iptv-flat-release-verification.json。已包含全宽 30 点平铺 Group 条、对齐卡片、加载/错误侧栏保留、56×28 居中源按钮和电视键盘操作。未自动启动应用；真实源加载失败/成功切换、缩放/全屏、间距和键盘体验仍待用户 GUI 验证。未更新 GitHub 附件或历史候选副本，下列未重建及旧产物描述仅代表当时时点。

- 2026-11-06，用户测试后布局/切台修正已改源码，未重建：Group 改为 30 点高、侧栏全宽、文本居中的平铺折叠条，取消树缩进；88×82 卡片按可用全宽算列，绝对网格位置绘制避免错行。修复加载/错误时剩余区域被消费导致侧栏消失，保留分组和滚动以便继续换台；源按钮 56×28 与全屏同高、居中、紧凑排列。电视台上下调音量、左右切频道、Ctrl+左右循环切源，单源无效，加载和错误阶段也可操作，文本/菜单不抢键。新增几何、加载/错误侧栏可见和循环边界用例仅编译未运行，cargo check --tests --locked --offline 通过，日志 target/iptv-flat-layout-check.log。七语言/双语文档同步；实际 GUI 待验证。本轮未生成新 EXE，当前产物仍为下条 A15FF5B1… 构建，包含用户反馈的旧布局问题，需重新构建后验证。

- 2026-11-06，电视／电台分组、台标缓存、多源、观看记录、另存为及网速显示已完成本地构建：用户明确授权，测试与 Release 编译前均检查程序未运行、目标 EXE 可独占访问。19 个不同回归用例全部通过（20 次执行，URL 来源键用例复核一次），覆盖原列表兼容、IPTV 参数名称、分组/多源/元数据与头往返、另存为相对路径、频道源恢复及旧记录、台标解码/缓存键/离屏请求名额、网速统计及显示比例。cargo build --release --locked --offline 成功（49.47 秒），仅保留 spine38 既有 158 项警告。最新产物 target/release/unity_yaml_viewer.exe，文件/产品版本 1.3.4，31,155,200 字节，SHA-256：A15FF5B1A434C3C157D0FB69FF999C2CAB16F377D43B3B1A8654F2176FB4AFC1。日志 target/iptv-release-playlist-tests.log、target/iptv-release-rate-tests.log、target/iptv-release-origin-tests.log、target/iptv-release-aspect-tests.log、target/iptv-groups-release-build.log；核验 target/iptv-groups-release-verification.json。未自动启动应用；真实 result.m3u、折叠/卡片/源菜单布局、台标落盘刷新及清理、观看记录跨重启、另存为对话框、窄窗口/全屏/七语言和关于窗口交互待用户验证。未更新 GitHub 附件或 target/releases 历史候选副本；以下未重建/用例仅编译均为此前时点记录。

- 2026-11-06，电视／电台列表新视图、源菜单、台标缓存、记忆及另存为源码已完成，未重建：用户 result.m3u 只读分析为 839 条、322 个不同 ID；按 group-title 折叠分组，默认及重开全部折叠，固定宽度台标卡片自动换行，同 ID 合源，网速/源菜单紧邻全屏左侧，频道视图隐藏编号名称和片头片尾。台标按需后台加载，内存/磁盘缓存有界，支持过期刷新与设置清理；记住最近频道和源，URL 列表按原地址散列跨下载缓存恢复新记录。另存为保留元数据、头和全部源，处理本地相对路径、覆盖确认/外部变更检查，保存副本并提供打开入口。细节、限制和验证见 docs/versions/1.3.4.md。cargo check --tests --locked --offline 通过，新增用例只编译未运行；真实分组/台标/源切换、持久记录、另存为和 GUI 待验证。新增模块 src/playlist/iptv.rs 与此前 src/media_preview/receive_rate.rs 均需随源码纳入版本管理；未自动提交、编译 EXE 或发布。当前可执行文件仍为此前 RTP/RTSP/比例构建，不含此后 IPTV 名称、网速及本轮功能。

- 2026-11-06，网络播放接收速率源码已完成、未重建：底部音量与时间之间显示编码媒体输入的 3 秒平均速率（KB/s、MB/s），按音视频接收进程合计；FFmpeg 包长诊断仅内存消费，日志行和统计桶有界，不统计解码输出/整机网卡流量，不含协议封装开销。本地媒体/缓存播放不显示，换源重置、断流归零；窗口/全屏共用。用户期望用于比较频道，不能单凭该值断定卡顿原因，本次未宣称修复画面/声音冻结。细节及边界见 docs/versions/1.3.4.md。cargo check --tests --locked --offline 通过，日志 target/network-receive-rate-check.log；新增用例仅编译未运行，真实速率和 UI 待验证。七语言与双语文档同步；当前 EXE 仍为此前 RTP/RTSP/比例构建，既不含本次速率，也不含上一轮 IPTV 参数名称修正，未重新构建或发布。

- 2026-11-06，IPTV 频道名称参数修正源码已完成，未重建：兼容 `#EXTINF:-1,tvg-id=... tvg-logo=...,频道名`，显示参数区后的名称，忽略属性，不使用 ID/别名代替末尾名称、不加载台标；分隔符跳过引号内逗号，保留标准格式与普通名称中的逗号、原媒体 URL。新增针对性用例仅编译未运行，cargo check --tests --locked --offline 通过，日志 target/iptv-channel-name-check.log。双语使用指南、版本记录、关于七语言同步，GUI 待验证。用户亦确认其他频道长时间观看没有中断或静止，仅记录反馈范围。当前 target/release/unity_yaml_viewer.exe 仍为此前 RTP/RTSP/比例构建，不含本次名称解析修正；未构建或发布。

- 2026-11-06，直播播放一段后静止问题已针对用户给定 cztv channel012 地址核验：跨分片周期及随机查询参数请求均 HTTP 200，返回相同序号 360252198 与 3×8 秒 TS，节目时间仍为 2025-12-30，响应时间为当前日期。该入口当时未更新，可解释重选也只重复约 24 秒；不把重连/循环旧片段当作修复。证据和边界见 docs/versions/1.3.4.md，target/live-stop-*-verification.json 及 manifest 样本。本次仅核验源站和补记录，没有修改播放器或重建；当前 EXE 仍为下条产物。

- 2026-11-06，RTP/RTSP/IPv6、名称及显示比例本地构建完成：用户明确授权，测试和 Release 构建前均检查程序未运行、目标 EXE 可独占访问。13 项针对性回归测试全部通过（10 项播放列表相关用例、协议参数与 IPv6、缓存名一次解码、比例几何与自由缩放/平移保留各 1 项）。cargo build --release --locked --offline 成功（1 分 10 秒），仅保留 spine38 既有 158 项警告。最新产物 target/release/unity_yaml_viewer.exe，文件/产品版本 1.3.4，30,945,792 字节，SHA-256：32D1C123A41D89772D95210A2FA2E9F56C83C81F3427D800A2D4FA2E2F6E5CD2。日志 target/rtp-rtsp-playlist-tests.log、target/rtp-rtsp-protocols-tests.log、target/rtp-rtsp-names-tests.log、target/rtp-rtsp-aspect-tests.log、target/rtp-rtsp-release-build.log；核验 target/rtp-rtsp-release-verification.json。最终工具栏为缩放 Tabs → 比例状态 → 镜像状态 → 缩放值，右键“比例 → 原始 / 16:9 / 4:3”。未自动启动程序，真实 RTP/RTSP/IPv6 信号、总超时、中文显示/左对齐、比例右键菜单和关于窗口交互待用户验证。未更新 GitHub 附件或 target/releases 历史候选副本。此前有关缓存的答复为现有行为说明：URL 加载的列表文件落盘，列表记录设置/条目和本地媒体进度，网络频道只有临时缓冲，不生成离线媒体缓存。以下未重建/仅编译未运行均为此前时点记录。

- 2026-11-06，RTP/RTSP/IPv6、无效条目隔离、缓存名称显示和画面比例源码验证已完成，尚未重建：列表接受 RTP/RTSP 标准 IPv4/IPv6 地址，按协议传递 FFmpeg 参数，媒体信息探测增加约 20 秒总超时；无效网络条目独立显示错误并保留保存，不再拖垮整份列表。页签/列表标题显示一次解码后的中文缓存名，名称行左对齐。右键“比例 → 原始 / 16:9 / 4:3”，显示比例与已有缩放/平移叠加，工具栏按解码、三个缩放选项、比例状态、镜像状态、百分比排列。双语文档、当前关于与提示七语言同步；细节、限制、用户截图反馈和真实地址试探结果见 docs/versions/1.3.4.md。RTP 18 秒未取得信息，RTSP 与 kankanlive 本机试探连接失败，未确认收到直播信号；本轮仅修改和编译检查，不生成应用 EXE。当前 target/release/unity_yaml_viewer.exe 仍为下条网络列表/Prev 构建，不含这些新修改。

- 2026-11-06，网络频道播放列表及 Prev 已完成本地构建：用户明确授权，测试和 Release 构建前均检查程序未运行、目标 EXE 可独占访问。9 项播放列表相关回归测试全部通过，覆盖网络频道名/混合路径/签名 URL 保存往返、非法协议和 HLS 分片清单拒绝、本地列表兼容、M3U MIME 分流、网络预览与 Prev 事件。cargo build --release --locked --offline 成功（46.05 秒），仅保留 spine38 的 158 项既有警告。最新产物 target/release/unity_yaml_viewer.exe，文件/产品版本 1.3.4，30,946,816 字节，SHA-256：34AF42A551CADEC5FE282AFEE7306A0D0C2722EED6BA2396FA3CE9B90188F187。日志 target/network-playlist-tests.log、target/network-playlist-release-build.log；核验 target/network-playlist-release-verification.json。已包含网络频道列表、Prev 及未知时长禁用进度拖动/片头片尾设置。未自动启动程序，真实频道连接及 GUI 待用户验证；未更新 GitHub 附件或 target/releases 历史候选副本。以下“尚未重建/仅编译未运行”为此前时点记录。

- 2026-11-06，网络频道播放列表及 Prev 源码已修改，尚未重建：M3U/M3U8 频道名称与 HTTP(S) 地址接入既有列表播放器，保留签名 URL，首次默认显示名称，网络条目不检查本地文件是否存在，切换/重开重新连接。`.m3u` URL 下载保留扩展名，避免 TXT 或单个 HLS 误识别；列表内允许未知时长网络流，禁用进度拖动与所有片头片尾控件、不执行旧跳过设置。Prev 按列表顺序返回、首项禁用；其他行为、限制及验证详见 docs/versions/1.3.4.md。README 双语、使用指南和关于七语言已同步。cargo check --tests --locked --offline 通过，日志 target/network-playlist-check.log；新增回归用例仅编译未运行，实际频道和 GUI 待验证。未运行构建/打包命令、未更新发布附件；当前 target/release/unity_yaml_viewer.exe 仍为下条所列 YouTube 修正构建，不含本轮播放列表修改。

- 2026-11-06，YouTube 错误提示及运行时查找修正完成本地构建：用户明确授权，测试与 Release 构建前均检查程序未运行、目标 EXE 可独占访问。1 项组合错误回归测试通过（两种撇号、登录验证与缺失运行时同时提示、普通 HTTP 错误不误报）。cargo build --release --locked --offline 成功（54.36 秒），仅保留 spine38 既有 158 项警告。产物 target/release/unity_yaml_viewer.exe，文件/产品版本 1.3.4，30,884,352 字节，SHA-256：EBD9F9D83F433FBDB94BEA0443DA40440A60473FAFA05D24D9207EE7FBFA1F97。日志 target/youtube-runtime-tests.log、target/youtube-runtime-release-build.log；核验 target/youtube-runtime-release-verification.json。未自动启动程序，实际 YouTube 提取、运行时发现和关于窗口待验证。用户此前截图确认旧 EXE 能获取并显示 4K 视频和独立音轨，不计作本次修正验证。未更新 GitHub Release、附件或 target/releases 历史候选副本；下列发布信息仍对应此前发布产物。

- 正式发布：用户提交 Git 后明确授权发布，本地与远程 master 均为 56cac36cc56f303f663657d100105ad4e84a75fe。225 项准备时构建输入未改变，提交内容无实质差异（156 项仅换行不同）。未重新编译；上传 30,860,288 字节附件并核验 GitHub SHA-256 为 A3CCBCC9D9309CCD40237E9DAFF03636E617F397687B9133887FA992DA4B7F45，于北京时间 2026-11-06 11:25:21 正式发布 v1.3.4（Release ID 436065305）。标题仅 v1.3.4，非草稿、非预发布，latest API 确认为最新稳定版；标签指向已核对。证据：target/v1.3.4-publish-audit.json、target/v1.3.4-release-asset.json、target/v1.3.4-published.json、target/v1.3.4-published-verification.json。以下未发布、待提交或待验证描述保留开发阶段史实；测试通过的范围仍以用户实际反馈为准。

- 发布地址：[v1.3.4](https://github.com/EkyoZZ/UnityYAMLViewer/releases/tag/v1.3.4)。发布后的状态记录仅更新本地文档，未自动提交或推送。Greasy Fork 在线脚本未在本轮更新。

以下保留发布前交接与开发历史，相关未发布状态仅代表当时时点。

# 1.3.4 发布准备交接

- 状态：文档与本地候选已准备，用户自行提交 Git 后另行通知发布。尚未创建 v1.3.4 标签、GitHub Release 或上传附件；本轮未提交或推送。
- 发布说明：[docs/releases/1.3.4.md](docs/releases/1.3.4.md)。公开正文采用“更新内容”“安装嗅探助手”“使用限制”，不复制发布准备与验证交接段。Release 显示标题仅 v1.3.4。
- 候选：target/releases/v1.3.4/UnityYAMLViewer-v1.3.4-windows-x64.exe，30,860,288 字节，SHA-256：A3CCBCC9D9309CCD40237E9DAFF03636E617F397687B9133887FA992DA4B7F45；已核对与用户测试通过的 target/release/unity_yaml_viewer.exe 完全一致。本轮只复制现有产物，没有重新编译。
- 构建日志：target/hls-install-links-release-build.log；核验：target/hls-install-links-release-verification.json；发布准备核验：target/v1.3.4-release-preparation.json。target 下文件被 Git 忽略，提交源码不会包含候选程序。
- 验证：用户确认当前安装入口、间距及此前嗅探功能通过；其他验证范围与历史事实见 docs/versions/1.3.4.md，未将反馈扩大为全站点、全浏览器、七语言或关于窗口折叠全面回归。README 已按能力概览精简，中英文保持对应。
- 后续收到用户发布通知时：先核对用户最终提交及远程提交、版本号、候选大小和哈希、代码是否又有变化，再按明确授权创建标签和发布。若构建输入变化，不沿用未经验证的新产物；重新构建仍需明确授权并检查占用。独立脚本与在线 Greasy Fork 不自动同步，不宣称线上脚本版本已更新。

- 发布准备自查：版本记录、索引和发布说明链接有效；README 中英文能力条目对应，未加入版本或发布流程分节；node --check 和 git diff --check 通过。发布候选哈希与用户测试产物一致。源码准备快照 target/v1.3.4-prepared-source-manifest.json 记录 225 项当前构建输入，供用户提交后比对；此快照不是编译器生成的构建来源证明。

以下保留此前开发、构建与验证的时间记录；相关未构建或待验证描述按当时状态理解。

# 当前开发：1.3.4（尚未正式发布）

- 2026-11-06，用户确认最新 1.3.4 本地产物测试没有问题，包括第三方支持的安装链接与间距，以及此前的嗅探功能。确认对象为 target/release/unity_yaml_viewer.exe，SHA-256：A3CCBCC9D9309CCD40237E9DAFF03636E617F397687B9133887FA992DA4B7F45。按用户反馈记录本次验证通过；未逐项提供测试步骤，不扩展为所有站点、浏览器、七语言、窄窗口或关于窗口折叠均已全面回归。以下相关待验证描述保留各次修改当时状态，以本次用户确认的范围为准；尚未正式发布，未更新 GitHub 附件。

- 2026-11-06，安装链接与间距修改完成本地构建：用户明确授权，构建前确认程序未运行、目标文件独占访问通过；cargo build --release --locked --offline 成功（45.70 秒）。产物 target/release/unity_yaml_viewer.exe，文件/产品版本 1.3.4，大小 30860288 字节，SHA-256：A3CCBCC9D9309CCD40237E9DAFF03636E617F397687B9133887FA992DA4B7F45。已包含安装油猴插件链接及与安装脚本之间的额外间距；仅保留 spine38 的 158 项既有警告。日志 target/hls-install-links-release-build.log，核验 target/hls-install-links-release-verification.json。未自动运行程序；实际间距、换行及链接打开待验证，未正式发布或更新 GitHub 附件。以下未重建描述保留此前时点事实。

- 2026-11-06，第三方支持的网页浏览器 HLS 嗅探助手增加“安装油猴插件”链接，指向 https://www.tampermonkey.net/，位于“安装脚本”之前；两链接按顺序同行排列，额外增加 12 点间距，空间不足允许换行。新增七语言翻译；关于窗口已有安装引导摘要涵盖此项，核对后沿用。实际界面间距、窄窗口换行及浏览器打开待运行验证；此前构建不包含本次修改。cargo check --locked --offline、七语言完整性核对及 git diff --check 通过，仅保留 spine38 既有警告；未重建可执行程序。

- 2026-11-06，用户明确授权编译；构建前确认程序未运行、目标文件独占访问通过。cargo build --release --locked --offline 成功（1 分 10 秒），文件/产品版本 1.3.4 / 1.3.4，大小 30802944 字节，SHA-256：26B695F535392828CF13078AD8F3CD9B60E9BC72E2310210C33E7F49D438A464。产物 target/release/unity_yaml_viewer.exe；构建日志 target/v1.3.4-release-build.log，核验 target/v1.3.4-release-verification.json。仅保留 spine38 的 158 项既有警告；未自动运行程序，实际界面、脚本安装链接及关于窗口折叠待验证，尚未正式发布，未更新 GitHub 附件。

以下为本次构建之前的修改与验证历史，未构建描述仅代表当时时点。

- 2026-11-06，源码版本升级为 1.3.4，Cargo.toml / Cargo.lock 同步。1.3.3 正式发布后的变更与验证记录迁移至 docs/versions/1.3.4.md，版本索引与关于窗口同步；原构建版本及哈希不改写。第三方支持新增油猴助手安装引导及用户指定的 Greasy Fork 入口。本轮未生成新版程序、未修改 GitHub Release 或附件。
- 2026-11-06，本轮验证：cargo check --locked --offline 通过，仅保留 spine38 的 158 项既有警告；git diff --check、记录迁移、正式版摘要保留、历史顺序/重开重置代码及七语言完整性静态核对通过。未构建应用；实际界面与链接点击待运行验证。

- 下列为归入 1.3.4 的历史本地修改与产物记录；产物当时仍标为 1.3.3，不代表 1.3.4 构建结果。

- 2026-11-06，独立油猴助手 1.0.6：展开标题栏仅 HLS 数量＋绿色软件按钮，标题按钮发送当前网页让软件分析，列表按钮仍发送媒体地址。折叠最小态和两态半透明保持，按钮与拖动/折叠隔离；Node 语法及模拟参数/点击检查通过，实际浏览器待验证。仅脚本/文档修改，无需编译应用。

- 2026-11-06，独立油猴助手 1.0.5：展开浮层按三个操作按钮的实际宽度加间距/内边距/滚动条计算，地址与提示不撑宽面板；展开/新增候选/窗口缩放刷新宽度，窄屏允许按钮换行。保留折叠最小态及两态 30% 不透明背景；node --check、git diff --check 通过，浏览器实际宽度待验证，无需编译应用。

- 2026-11-06，独立油猴助手 1.0.3：默认最小态仅“▶ HLS 数量”，宽度随文字、折叠底色为 30% 不透明且文字清晰；标题栏可拖动，拖动不误触展开，展开/窗口缩放时校正可视边界，位置仅当前页。node --check、git diff --check 和 Node 模拟拖动/点击/边界检查通过；真实浏览器外观/触控待验证，仅脚本与文档修改，无需编译应用。

- 2026-11-06，最新本地产物（油猴唤起协议）：用户明确授权且测试/编译前进程与目标独占访问检查通过，2 项协议解析/IPC 测试通过，Release 离线构建成功（32.19 秒）。target/release/unity_yaml_viewer.exe，文件/产品版本 1.3.3，30,777,856 字节，SHA-256：08B4313F7EB7FE4A42E087F6ED25743C57D0F7FF80A846B1872A020D3D588776。独立脚本 scripts/Tampermonkey/UnityYAMLViewer-HLS/UnityYAMLViewer-HLS.user.js 为 1.0.1，含复制链接/原在线工具/本地软件三按钮；原威软脚本未改。构建仅保留 spine38 的 158 项警告，Node 语法及 git diff --check 通过。日志 target/browser-protocol-regression-tests.log、target/browser-protocol-release-build.log。未自动运行程序/注册协议；用户需先正常启动新版一次，再验证浏览器首次确认、唤起/单实例和播放。未更新已发布附件或历史候选副本，下列尚未构建状态为此前记录。

- 2026-11-06，独立油猴助手 1.0.1 保留“在工具中打开”：按钮顺序为复制链接→原在线工具→UnityYamlViewer，第三项替代原直接下载 TS。仅改新目录，原威软脚本未修改；node --check、git diff --check 通过，真实浏览器待验证。软件协议支持仍待重新编译；此次脚本调整本身无需编译应用。

- 2026-11-06，独立油猴助手与 Windows 自定义协议尚未重建：新目录 scripts/Tampermonkey/UnityYAMLViewer-HLS/ 含可安装 .user.js 和说明，原威软目录未改。协议 unityyamlviewer://open?url=...&referer=...，启动注册当前用户关联，沿用单实例转交，HLS 直接播放并保留来源 Referer，不传 Cookie。已完成 Rust 编译检查、Node 语法检查，新增协议/IPC 测试尚未执行；未编译新版、未实际写注册表或启动浏览器。需新版正常启动一次后安装脚本验证。README、七语言关于摘要及版本/使用说明同步，真实浏览器与 GUI 待验证；当前可执行程序不含本功能。

- 2026-11-06，最新本地产物（网页 HLS 候选扫描/选择）：用户明确授权，测试及编译前进程/目标独占访问检查通过；4 项 remote_file 测试通过，Release 离线构建成功（30.56 秒）。target/release/unity_yaml_viewer.exe，文件/产品版本 1.3.3，30,655,488 字节，SHA-256：C417DBB7D72077A21D8A620C9812900F1A478C637E63EDB79C9333E20025B74F。包含静态网页 HLS 发现、单条直接播放、多条截断列表/悬浮完整地址/右键复制/右侧打开，Referer 随播放传递；不执行脚本或监听浏览器 fetch/XHR。构建仅保留 spine38 的 158 项警告，测试缓存提示不影响通过。日志 target/hls-discovery-regression-tests.log、target/hls-discovery-release-build.log，git diff --check 通过；实际 GUI 待用户验证。未更新 GitHub 附件或历史候选副本；下列尚未构建状态为此前时点记录。

- 2026-11-06，网页 HLS 候选扫描/选择尚未重建：参考 scripts/Tampermonkey 下用户脚本的静态源码扫描部分（未修改/执行脚本），新增 HTML 响应扫描，单条直接打开、多条在 URL 弹窗下方单行截断列表选择，悬停完整地址、右键复制、右侧打开；播放携带来源页 Referer。最多读取 3,000,000 字节、返回 300 条并去重，保留百分号编码，无结果继续 yt-dlp。未实现浏览器 fetch/XHR 运行时监听、脚本/iframe 递归或认证绕过；不等同油猴完整嗅探。cargo check --tests --locked --offline 通过，新增测试尚未运行；七语言及 README/使用指南/版本记录同步，实际 GUI 待验证。当前可执行程序不含本修改，未自动编译或发布。

- 2026-11-06，最新本地产物（缓存工具栏顺序＋间距）：用户明确授权、进程及目标独占访问检查通过，Release 离线构建成功（30.65 秒）。target/release/unity_yaml_viewer.exe，文件/产品版本 1.3.3，30,755,840 字节，SHA-256：47554111E391739E906F3BDBFCAFAAA2EA3F91F46826E1D53D70A209A8118A8F。包含缩放比例后同排显示视频已缓存→音频已缓存→帧索引状态，及无格式选项/缓存链接时消除空白行；仅保留 spine38 的 158 项警告。日志 target/cache-toolbar-order-release-build.log，git diff --check 通过，实际 GUI 待用户验证；未更新 GitHub 附件或历史候选副本。下列未重建状态为此前时点记录。

- 2026-11-06，缓存链接位置更正尚未重建：“视频已缓存／音频已缓存”已移入播放工具栏，在缩放比例/缓存操作之后、帧索引状态之前，删除独立缓存链接行。链接外观及定位功能保持；cargo check --tests --locked --offline、git diff --check 通过，实际 GUI 待验证，当前程序不含此修改及此前空白行间距修正。

- 2026-11-06，网络播放页间距修正尚未重建：仅在有多个格式选项时创建选择行，仅在当前格式有本地轨道缓存时创建缓存链接行，消除两处无内容布局空行。cargo check --tests --locked --offline、git diff --check 通过，实际不同格式/缓存状态间距待用户验证；现有可执行程序不含本次修正。

- 2026-11-06，最新本地产物（缓存对齐＋帧索引后移）：用户明确授权、进程及目标独占访问检查通过，Release 离线构建成功（32.17 秒）。target/release/unity_yaml_viewer.exe，文件/产品版本 1.3.3，30,756,864 字节，SHA-256：84ABDDC897737D753402AB252D834C80728AE0E81AA4FC949C5C0F8E02DB69AF。包含缓存状态/取消按钮统一 24 点高度和居中、网络工具栏帧索引状态移到缓存操作之后；仅保留 spine38 的 158 项警告。日志 target/cache-alignment-release-build.log，git diff --check 通过；实际 GUI 待用户验证。未更新 GitHub 附件或历史候选副本；下列尚未重建状态是此前时点记录。

- 2026-11-06，缓存状态对齐修正尚未重建：缓存文字框和取消按钮统一 24 点高度，与前方解码/缩放控件一致，按文字宽度分配单行居中布局，保留真实进度/处理/取消状态。cargo check --tests --locked --offline、git diff --check 通过。实际 GUI 待验证；当前程序不含本修正及此前帧索引状态后移。

- 2026-11-06，帧索引提示后移尚未重建：网络播放页把“正在索引视频帧…”放在工具栏末尾，缓存状态/取消之后，转圈和文字同组；普通本地/列表播放顺序保持。cargo check --tests --locked --offline、git diff --check 通过，实际顺序及窄窗口待验证；现有可执行程序不含本次修改。

- 2026-11-06，最新本地产物（缓存界面精简）：用户明确授权、进程及目标文件占用检查通过，Release 离线构建成功（32.48 秒）。target/release/unity_yaml_viewer.exe，文件/产品版本 1.3.3，30,774,784 字节，SHA-256：B51ADA10ED7588B7634016895D019B3B9AC53730CCAC6D2702F31AE1943FC5EE。包含缓存完成链接文字精简、悬停路径/点击定位及缓存中描边百分比文本＋取消；仅保留 spine38 的 158 项警告。日志 target/compact-cache-ui-release-build.log；git diff --check 通过，实际 GUI 待用户验证。未更新 GitHub 附件或历史候选副本；下列尚未重建描述是此前时点记录。

- 2026-11-06，缓存进度紧凑显示尚未重建：播放页移除进度条/转圈和重复缓存按钮，改为描边百分比文字及紧跟取消按钮，控件组内不换行；处理与取消阶段显示真实状态。七语言和文档同步，cargo check --tests --locked --offline、git diff --check 通过，实际 GUI 待验证。现有可执行程序不包含本次修改及前述缓存链接文字精简。

- 2026-11-06，缓存链接文字精简尚未重建：播放页改为带下划线的“视频已缓存／音频已缓存”，悬停显示完整路径，点击定位，两个链接同排且可换行；去掉常驻路径及截断触发的额外悬浮提示。七语言和文档同步，cargo check --tests --locked --offline 通过。实际 GUI 待验证；现有可执行程序不含本次精简。

- 2026-11-06，最新本地产物（缓存路径＋Unicode 粘贴）：用户明确授权且测试/编译前进程与目标独占访问检查通过，2 项 remote_file 测试通过，Release 离线构建成功（29.49 秒）。target/release/unity_yaml_viewer.exe，文件/产品版本 1.3.3，30,717,440 字节，SHA-256：C168B21F9C91D4A4295D28DBB3BED0A274AE354DD86AD6EC580D62D7F50551E7。包含播放页视频/音频缓存路径、缓存完成任务点击定位及右键打开播放页、打开 URL/视频提取粘贴时单层 Unicode 解码并保留百分号编码。仅保留 spine38 的 158 项构建警告；测试构建有增量缓存整理/硬链接提示但退出成功。日志 target/pasted-unicode-regression-tests.log、target/cache-path-unicode-release-build.log；新增七语言和 git diff --check 通过。实际界面待用户验证，未更新 GitHub 附件或历史候选副本；下列未重建状态是此前时点记录。

- 2026-11-06，新增缓存路径定位修改尚未重建：播放页显示当前格式的视频/音频本地缓存路径，点击定位；已完成缓存任务保存实际视频缓存路径，左键定位，右键保留打开原播放页，已删除缓存沿用失效路径提示。cargo check --tests --locked --offline、git diff --check 和新增七语言文案核对通过。实际界面、HLS 完成切换及文件删除场景待验证；现有可执行程序仍为下列用户已测试通过的旧构建，不包含本修改。

- 2026-11-06，用户确认最新本地产物测试通过，覆盖本轮 Cookie 修正、完整音频选项、音量悬浮提示及 URL 通用提取兜底。确认对象 target/release/unity_yaml_viewer.exe，SHA-256：6F36B9AF153486BB9BEFBC03AEAC51B254CF9D2DC69EDDFD7B45459CA16857DD。不代表所有站点/语言或全部历史功能已全面回归，关于窗口折叠未单独报告验证；未自动提交、推送或更新 GitHub 发布附件。

- 2026-11-06，最新本地验证产物：用户再次明确授权，测试及 Release 编译前均确认程序未运行、目标可独占访问；13 项视频提取测试及 1 项网络视频缓存复用测试全部通过。Release 离线构建成功（32.15 秒），target/release/unity_yaml_viewer.exe，文件/产品版本 1.3.3，30,703,616 字节，SHA-256：6F36B9AF153486BB9BEFBC03AEAC51B254CF9D2DC69EDDFD7B45459CA16857DD。包含 Cookie 引号/转义解码、完整音频格式选项、方向键音量居中提示（松键 0.2 秒消失）和打开 URL 无法加载文件时由 yt-dlp 兜底自动播放。构建仅保留 spine38 的 158 项警告；测试阶段增量缓存整理/硬链接提示不影响通过。日志 target/url-playback-regression-tests.log、target/network-video-regression-tests.log、target/url-playback-release-build.log。关键七语言文案和 git diff --check 核对通过；实际 TikTok/B 站播放、音轨切换、音量提示及关于窗口展示待用户验证。自动选择第一个格式指提取界面既有高质量优先排序的第一项。未更新 GitHub 附件或 target/releases 历史候选副本；下列“尚未构建”等为先前时点记录。

- 2026-11-06，Cookie 解码后续修正尚未构建：同一 TikTok 媒体地址在解码 tt_chain_token 序列化引号后 FFprobe 成功（时长 23.127007 秒），此前同参数未解码返回 403，yt-dlp 前 10 KiB 读取成功。已修改源码并新增引号/转义/注入过滤回归测试，cargo check --tests --locked --offline 通过。编译前目标 target/release/unity_yaml_viewer.exe 独占访问失败，未运行测试构建或 Release 重建；用户关闭占用并再次明确确认后须复查，当前可执行程序仍为下列旧构建。GUI 待验证。

- 2026-11-06，发布后 Cookie 传递修正本地构建：补传 yt-dlp cookies 到 FFmpeg，保留域名/路径作用域，探测、播放和手动缓存共用；cargo check --tests --locked --offline、2 项针对性测试通过。用户授权且构建前进程/目标文件占用复查通过，Release 构建成功（31.13 秒）。产物 target/release/unity_yaml_viewer.exe，文件/产品版本 1.3.3，30,707,200 字节，SHA-256：10D5F129D292E5346E7B9DA1ED37E1196AAD34A10F418CD7D22198FCBF2CB270。日志 target/playback-cookie-check.log、target/playback-cookie-tests.log、target/playback-cookie-release-build.log。仅保留 spine38 警告；TikTok DNS 解析失败，需用户通过“视频提取 → 重新分析 → 不下载直接播放”验证，不能宣称 403 已解决。七语言关于摘要已更新，GUI 待验证；未更新 GitHub 附件或历史候选副本。

- 2026-11-05，发布后警告清理本地构建：用户明确授权，检查程序未运行且目标可独占访问后，cargo build --release --locked --offline 成功，耗时 42.62 秒。产物 target/release/unity_yaml_viewer.exe，文件/产品版本 1.3.3，30,615,552 字节，SHA-256：436EC0FB87DF4EB105EE12958D4A96410B137AF687DFE90A91E4BCABCA913164。项目自身 3 项代码警告已消除，仅保留 spine38 的 158 项警告；日志 target/warning-cleanup-release-build.log。未运行 GUI 验证，未更新已发布附件及 target/releases 下历史候选副本。

# 当前正式发布：1.3.3（已正式发布）

- 正式发布：用户确认 1.3.3 新增内容验证通过并明确授权发布；远程 master 与本地提交 cd776fd41cc061e7c308d92f5d53feb727c8e351 一致。225 项候选输入中排除 1 个不参与构建的 Python 字节码缓存，其余与提交无实质差异，155 项仅换行格式不同。未重新编译。先创建草稿，上传 30,748,160 字节附件并核对 GitHub SHA-256 为 DE80D78C2A1EC3C8D7AC3CDBF73CEC5047D047A7E44316EBC2927C8CF67B4BDA，再于北京时间 2026-11-05 22:31:05 正式发布 v1.3.3（Release ID 435309872），标题仅版本号、非预发布、latest API 确认为最新稳定版。证据 target/v1.3.3-publish-audit.json、target/v1.3.3-release-asset.json、target/v1.3.3-published.json。以下待验证/未发布表述保留开发阶段史实，不代表当前发布状态。

- 发布后的状态文档仅更新在本地，未自动提交或推送；没有修改其他历史 Release。

以下为发布前准备及开发历史记录。

# 1.3.3 提交与发布交接

- 文档已整理：README 中英文能力概览、docs/user-guide.md 使用说明、docs/versions/1.3.3.md、版本索引、CHANGELOG、docs/releases/1.3.3.md 发布准备稿。1.3.2 已发布后变更归入 1.3.3，保留旧构建事实。
- 当前候选：target/releases/v1.3.3/UnityYAMLViewer-v1.3.3-windows-x64.exe，30,748,160 字节；SHA-256 DE80D78C2A1EC3C8D7AC3CDBF73CEC5047D047A7E44316EBC2927C8CF67B4BDA。已重新核对与 target/release/unity_yaml_viewer.exe 一致。
- 构建日志 target/v1.3.3-release-build.log，产物核验 target/v1.3.3-release-verification.json，当前构建输入哈希清单 target/v1.3.3-build-manifest.json。最后构建后仅整理文档，没有继续修改源码。
- 用户负责提交 Git 并通知提交结果；代理尚未提交/推送、创建标签、上传附件或发布。收到通知后先核对提交中构建输入与候选清单；有源码差异则需重新确认产物，不直接上传旧候选。
- 正式发布标题仅 v1.3.3。发布前仍需用户确认最终验证结果；现有文档不宣称 GUI 全面回归通过。发布准备稿中状态/构建交接段不作为面向用户的更新内容发布。
- 临时样本 11406_d45ec9b4-index.m3u8.txt 与 11406_d45ec9b4-mixed.m3u8.txt 不属于功能源码或发布附件；保留原文件，由用户自行决定是否提交。

以下为历史开发与候选记录，旧状态/哈希不代表当前产物。

## 最新候选更新

- 2026-11-05，用户授权且进程/候选文件占用检查通过后，release 构建成功（45.20 秒）。文件/产品版本 1.3.3，大小 30748160 字节，SHA-256：DE80D78C2A1EC3C8D7AC3CDBF73CEC5047D047A7E44316EBC2927C8CF67B4BDA。候选副本同步且哈希一致，包含音频单个/多个垂直居中、单条预览背景跟随填充色及合并独立填充补边。用户将继续验证，尚未发布。

## 最新候选更新

- 2026-11-05，用户授权且程序/候选文件占用检查通过后，release 构建成功（45.86 秒）。文件/产品版本 1.3.3，大小 30749184 字节，SHA-256：1FB372A10F9096333E61C0E94E370B293C7E35018F8DD4D12DD59D0A2515319C。候选副本同步且哈希一致，包含按勾选数量的灰色加粗提示、至少选一项规则、范围重置撤销、大圆播放图标、画布扩展/填充色/Hex 输入及名称左对齐。画布扩展和重置 2 项测试、颜色解析 1 项测试通过，FFmpeg 四组尺寸/填充样本通过；实际 GUI 待验证，尚未发布。

## 最新候选更新

- 2026-11-05，用户授权且程序/候选文件占用检查通过后，release 构建成功（43.16 秒）。文件/产品版本 1.3.3，大小 30701568 字节，SHA-256：5179BA279D0115CE4681BD725820FD07EE5C303E5C46C0305978E76B67E1E08C。候选副本同步且哈希一致，包含队列模式切换不计修改、名称左对齐、序号排序手柄、Ctrl+Z 恢复移除、重置范围位置及 Next/翻转 Next 边界跳转。实际 GUI 待验证，尚未发布。

## 最新候选更新

- 2026-11-05，用户授权且程序/候选文件占用检查通过后，release 构建成功（43.88 秒）。文件/产品版本 1.3.3，大小 30624256 字节，SHA-256：C866E39E0335173E685F2B37758405639E3C2F30E148EFF05511BD84015B05E1。候选副本同步且哈希一致，包含中央绿色进入编辑窗口按钮、组件缺失隐藏入口及整体上移布局，顶部保留打包工程。实际 GUI 待验证，尚未发布。

## 最新候选更新

- 2026-11-05，用户授权并完成进程及文件占用检查后，release 构建成功（41.86 秒）。文件/产品版本 1.3.3，大小 30681088 字节，SHA-256：DCE09995345D4706B0F17E3EFCF37C9761F8EDF3E067ACF3D18D12C546C3B8BB。候选副本同步且哈希一致，包含 ZIP 打包与工程页签分享说明。打包解压换目录恢复、嵌入数据保留及缺失素材阻止输出的测试在普通 Windows 权限下通过；受限环境文件移动曾报拒绝访问。GUI 及真实工程分享待验证，尚未发布。

## 最新候选更新

- 2026-11-05，用户授权且目标与候选文件占用检查通过后，release 构建成功（45.26 秒）。文件/产品版本 1.3.3，大小 30629376 字节，SHA-256：3DA6E8A74B5CC3B28F9358B34CFD1DF6FBDB4F7981797D199EA606BD739EE6E1。候选副本同步且哈希一致，包含工程页签/同类分组/组件检测与居中说明、固定合并设置、列表滚动及 8 像素末尾拖放、确认框分区、勾线与按钮外扩调整；实际 GUI 待验证，尚未发布。

## 最新候选更新

- 2026-11-05，用户授权并检查目标及候选文件无占用后，release 构建成功（45.05 秒）。文件/产品版本 1.3.3，大小 30453248 字节，SHA-256：A4B8CAD1381A2C94A4291F0B197450AF7B87B7464ABDC52368093FC6A889F25E。发布候选副本已同步并核对一致，包含放大绿底白勾复选框、编辑窗口内部居中模态确认、红色确定/绿色取消及取消关闭时保持原位置尺寸。实际界面待验证，尚未发布。

## 最新候选更新

- 2026-11-05，用户确认后重新检查主程序及候选文件均无占用，release 构建成功（44.02 秒）。文件/产品版本 1.3.3，大小 30576128 字节，SHA-256：F3401291DAB4B437E49B095936E37EAAB8AC12CDAFE96447D435E678EC82BCFB。已更新 target/releases/v1.3.3/UnityYAMLViewer-v1.3.3-windows-x64.exe 并核对一致；包含绿色勾选导出、右键移除、默认箭头及未保存关闭确认。实际交互待验证，尚未发布。

# 当前版本：1.3.3（发布候选，尚未发布）

## 2026-11-05 发布准备

- 已从 1.3.2 发布后记录迁移到 docs/versions/1.3.3.md，保留旧构建真实版本；Cargo/索引/CHANGELOG/关于七语言同步，默认显示 1.3.3 与 1.3.2，旧版折叠。
- 2026-11-05，经用户授权并重新确认程序未运行、目标无占用后，cargo build --release --locked --offline 成功（48.98 秒）。文件及产品版本均为 1.3.3，大小 30380032 字节，SHA-256：4E2D8320A4DA330C3A67DC8DD828FC3DB08FC063D59EBED07086A3FF264D7996。候选副本 target/releases/v1.3.3/UnityYAMLViewer-v1.3.3-windows-x64.exe 哈希一致；日志 target/v1.3.3-release-build.log，核验 target/v1.3.3-release-verification.json。仍有既有依赖/未使用导入/浮点警告；尚未发布。
- 48 个不同针对性测试通过、1 项外部项目测试跳过；覆盖文件测试在受限环境拒绝访问，普通 Windows 权限复核通过。实际 GUI、真实网络及工程恢复仍待回归。未提交/推送、打标签、上传附件或发布。发布标题仅 v1.3.3。用户临时 m3u8 txt 样本未作为候选附件。

以下保留历史交接记录。

# 当前版本：1.2.9（已正式发布）

## GitHub 正式发布（2026-11-02）

- 用户明确授权发布；发布前工作区干净，提交 1d9e0b3c4ea21ebf598f70e1428708cf24079de8 与 GitHub master 一致。189 项实际构建输入与该提交一致；原清单 190 项中的一个 Python 字节码缓存不参与构建，单独排除并记录，未重新编译。
- 北京时间 2026-11-02 20:00:00 正式发布 [v1.2.9](https://github.com/EkyoZZ/UnityYAMLViewer/releases/tag/v1.2.9)，Release ID：431409448；标题仅 v1.2.9，非草稿／非预发布，发布后 latest API 确认为最新正式版。
- 附件 UnityYAMLViewer-v1.2.9-windows-x64.exe，26,760,704 字节；GitHub 附件 SHA256 与本地产物一致：558C831630253DE09F7BF9DCF1D7D6B4C19ADD26D9F686B1478A397F1D745CA1。
- 先建草稿，上传并核验附件状态、大小和哈希后正式发布。发布证据 target/v1.2.9-published.json，源码核对 target/v1.2.9-publish-audit.json。未修改其他历史 Release 或附件，未自动提交／推送发布后的文档更新。
- 正式发布状态取代此前准备阶段的未发布说明；保留实际验证范围，未宣称执行全部测试或补做 GUI 验证。


## 1.2.9 发布准备与本地构建（2026-11-02，未发布）

- 按用户要求精简 README 中英文能力条目与限制；不加入逐版本更新分节或内部发布流程。新增简要发布说明准备稿 docs/releases/1.2.9.md。
- 用户明确授权编译；构建前检查查看器进程和目标 EXE 独占访问，无占用。cargo build --release --locked --offline 成功（43.00 秒，8 条警告）；日志 target/v1.2.9-release-build.log。
- 产物 target/release/unity_yaml_viewer.exe，文件／产品版本均为 1.2.9，26760704 字节；SHA256：558C831630253DE09F7BF9DCF1D7D6B4C19ADD26D9F686B1478A397F1D745CA1。
- 发布候选副本 target/releases/v1.2.9/UnityYAMLViewer-v1.2.9-windows-x64.exe 与原产物哈希一致；核验 target/v1.2.9-release-verification.json，190 项构建输入记录 target/v1.2.9-build-manifest.json。
- 1517 条翻译七列完整且键唯一，关于默认 1.2.9／1.2.8、1.2.7 起折叠及重开折叠静态核对通过；git diff --check 通过。此前代码检查通过，自动测试未实际执行，本轮未运行 GUI，不声明全面验证。
- 实际新版 PDF 保存、表格边线／冻结交互及七语言关于窗口布局仍待验证。仅准备产物，未提交／推送源码，未创建标签、Release 或上传附件；正式发布标题须仅为 v1.2.9。


## 1.2.9 版本整理（2026-11-02）

- 从已发布 1.2.8 的正式发布记录之后划分边界，后续开发与验证记录迁入 docs/versions/1.2.9.md；1.2.8 保留发布能力与发布证据，未改历史发布说明、标签或 Release。
- Cargo.toml／Cargo.lock 升为 1.2.9，更新版本索引和 CHANGELOG；README 保持当前能力结构，不添加版本流程内容。
- 关于默认展示 1.2.9 与 1.2.8，1.2.8 摘要依据 v1.2.8 标签恢复；1.2.7 及以前移入原历史折叠区。保留已有七语言，补充当前摘要七语言，重新打开仍恢复折叠。
- 迁入的旧构建仍标记真实版本 1.2.8，不改写为 1.2.9。当前现有 EXE 仍是此前构建；尚未编译或发布 1.2.9，关于窗口新排序与七语言布局待运行验证。

以下为历史交接记录，旧版本构建与阶段描述保留原始事实。

# 当前补充：行列坐标默认固定＋可选沿用 XLSX 冻结设置（2026-10-30，仅源码）

## 固定行列编号、可选冻结表头与 XLSX 原冻结设置（2026-10-30，源码）

- 用户分别明确：顶部列字母和左侧行号应默认固定；额外“冻结表头”应优先使用原文件设置，无法读取才兜底首行。现将固定坐标作为表格视图常态，顶部列字母／类型不随纵向滚动消失，左侧行号不随横向滚动消失，仍随对应数据行／列保持对齐。
- 新增独立“冻结表头”，位于“首行为表头”之后，不依赖类型检查开关，不影响原有类型推断／必填／首行跳过规则。数据文本模式禁用此显示开关。没有可读原设置时默认关闭，开启后冻结当前显示数据的首行；关闭后仍保持坐标固定。
- calamine 没有冻结元数据接口，新增基于已缓存 quick-xml 0.42 的 XLSX 补充读取：根据 workbook.xml 的工作表名和关系 ID 定位该表，解析 sheetViews 中 frozen／frozenSplit 的 xSplit／ySplit；读取到有效设置后首次加载自动沿用，后续帧不覆盖用户手动取消。支持多冻结行／列，按当前有效数据坐标偏移换算并限制到当前显示范围。只读 ZIP 内部，不提取文件，不访问外部关系，元数据读取上限 4 MiB。
- 不将普通 split 模式的尺寸或 topLeftCell 的保存滚动位置误认为冻结范围；无有效设置、解析失败或不支持格式使用首行兜底。XLS／ODS／CSV／TSV／PSV 原冻结元数据未读取，不宣称完整还原所有格式。界面仍提供关闭入口；源冻结区域大于窗口时不能保证所有冻结内容同时可见。
- 单一双轴滚动视口保持，横纵滚动条仍按溢出分别显示。冻结区采用查看区相同底色避免露出后面的数据；滚动内容按固定区域裁剪，冻结和普通单元格共用绘制／编辑／复制／高亮逻辑，保持实际行列地址和数据偏移。列宽拖动、搜索／校验跳转与冻结交互仍需实际 GUI 验证。
- 用户样本只读 XML 核对确认：主表原有 ySplit=1.0、state=frozen（第一行冻结），另外三表没有冻结窗格。独立对照 JSON 已补充这些设置，样本测试代码会在明确执行时一并验证。未修改用户原文件。
- README 中英文、功能参考、关于当前摘要及新增提示七语言同步；设置末尾两项、关于默认两版／历史折叠与重开逻辑不改。
- 验证：`cargo check --tests --locked --offline`、七语言字段／唯一键／新增提示覆盖和 `git diff --check` 通过。新增冻结设置首次沿用／手动取消、真实 egui 双轴滚动坐标／冻结区对齐、XLSX 窗格计数／split 排除／路径校验测试代码，尚未执行。遵循用户要求未编译、未运行测试或 GUI，也未检查程序占用或请求编译确认。实际冻结、切换、多语言／DPI、编辑／复制／定位和关于历史交互待运行验证。

---
# 当前补充：滑条与工作表栏留 6 像素间隔，仅代码修改（2026-10-30）

## 表格滑条与工作表栏增加间距（2026-10-30，源码）

- 用户反馈水平滑条与底部工作表标签靠得过近／重叠。现在在表格内容区域与独立工作表栏之间预留 6 逻辑像素间距，只缩小表格区域，底部标签位置和无整条底色的样式保持，不恢复额外底部留白。
- 仅底栏实际存在时预留间距；单工作表不留空间，极小高度时按剩余空间截断间距，不产生负高度。标签自身横向溢出和两区域独立裁剪逻辑保留。
- 功能参考及当前关于摘要七语言同步，README 能力范围无变化。设置末尾两项及关于默认两版／历史折叠与重开状态不变。
- `cargo check --tests --locked --offline`、翻译键／七语言字段核对和 `git diff --check` 通过。显示间距调整未新增测试；实际浅深主题、不同 DPI／窗口大小及横纵溢出场景待 GUI 验证。按用户要求，本轮只修改和检查代码，没有检查程序占用、编译或请求编译确认。

---
# 当前构建：工作表栏去底色与表头选项前置（2026-10-30）

## 工作表底栏样式与表头选项顺序本地构建（2026-10-30）

- 用户本轮明确说明“可以编译”后才执行占用检查；系统进程确认无查看器运行，目标 EXE 可独占访问。未自动关闭程序。后续普通修改仍仅做代码检查，等待用户明确要求编译。
- `cargo build --release --locked --offline` 成功，41.62 秒，8 项应用警告；日志：`target/table-option-order-release-build.log`。此前 `cargo check --tests --locked --offline`、1503 条翻译键／七语言字段核对和 `git diff --check` 通过。
- 产物 `target/release/unity_yaml_viewer.exe`，版本 1.2.8，26,719,744 字节；SHA-256：`8BE47F276688BFB58926F13B303F35E239BEE9B6BE8B6CB8EFF294E9AA141DA9`。
- 包含此前未构建的底栏整条底色／分隔线移除、取消额外上下留白（保留活动标签高亮），以及“首行为表头 → 类型检查 → 必填”的选项顺序。此前表格直读、底部多表切换、按需滑条和必填功能保留。
- 本轮未重复运行自动测试、未启动 GUI 或用户文档编辑、未安装组件；底栏视觉位置、深浅主题／DPI、长标签横向溢出、选项布局与关于历史交互仍待运行验证。未提交、推送、创建标签或发布 Release。

---
# 当前补充：表头选项前置，仅代码修改与检查（2026-10-30）

- 用户明确要求等其主动说明后才编译；此偏好覆盖之后的普通修改，不主动检查占用或催促编译。

## 表格检查选项顺序调整（2026-10-30，源码）

- 将共用表格视图的选项顺序改为“首行为表头 → 类型检查 → 必填”；必填仍仅在类型检查开启时显示。适用于 CSV／TSV／PSV 和 XLS／XLSX／ODS，不改变校验规则、默认值或缓存失效／重查行为。
- 关于当前摘要七语言同步，README 能力范围无变化；设置窗口末尾排序及关于默认两版／历史折叠与重开逻辑不变。
- `cargo check --tests --locked --offline`、翻译字段／唯一键和 `git diff --check` 通过；本轮未新增或执行测试、未运行 GUI。遵循用户最新要求，只修改与检查代码，不主动检查程序占用、不编译或请求编译确认。实际布局及多语言／DPI 待运行验证。

---
# 当前补充：工作表栏样式已修正，程序占用待编译确认（2026-10-30）
- 构建前检查发现查看器仍在运行（PID 43412，`target/release/unity_yaml_viewer.exe`），已停止编译且未关闭程序。现有 EXE 不含本次去底色／收紧样式；需用户关闭后再次确认，再检查占用后构建。检查日志：`target/worksheet-footer-style-check.log`。


## 工作表底栏去除底色并收紧留白（2026-10-30，源码）

- 用户反馈底部整条色块突兀，希望去掉并更贴底部。现移除底栏整条背景填充和顶部额外分隔线，继承查看区背景；保留单个标签的边框和当前工作表选中高亮。
- 取消底栏额外的 4 像素顶部间距和合计 8 像素的纵向预留；常规底栏只保留标签所需高度，按钮底边贴近查看区内容底部，释放的高度回到表格区域。长标签溢出时仅额外保留底栏自身水平滚动条所需空间。窗口通用外边距未改变。
- 仍仅在多个工作表时显示独立底栏；单工作表不留空区域，底栏在表格水平滑条下方且不随表格滚动。标签切换、悬停全名、加载禁用逻辑保持。
- 当前关于摘要七语言和功能参考同步；README 能力范围无变化。设置末尾顺序、关于默认两版及历史折叠／重开逻辑未改。
- 验证：`cargo check --tests --locked --offline`、七语言字段／唯一键及 `git diff --check` 通过。此显示样式调整未新增测试，深浅主题、不同窗口尺寸／DPI、长标签溢出和关于历史交互仍待实际 GUI 验证；构建状态见后续记录。

---
# 当前构建：底部工作表栏、按需滑条与必填校验（2026-10-30）

## 底部工作表栏／按需滑条／必填检查本地构建（2026-10-30）

- 用户再次明确确认查看器已关闭并授权测试、编译。重新通过系统进程检查确认无查看器运行，目标 EXE 可独占访问；构建前再次核对 EXE 可独占访问，未自动关闭任何用户程序。
- `cargo check --tests --locked --offline` 已通过；`cargo test --locked --offline delimited_table::tests` 最终实际执行 12 项并全部通过，其他 380 项未执行。覆盖原有解析／类型／搜索／坐标回归、必填关闭兼容、空白和短行缺列、0／false／NULL、表头跳过及合并错误顺序。
- 核对必填标红时发现原先背景范围跟随文字，完全空白单元格可能无可见宽度；现改用完整单元格矩形绘制错误／匹配背景、选中边框与定位范围。增加 egui 无原生窗口绘制测试，实际验证唯一空白必填单元格的红色背景至少覆盖 100×20 逻辑像素，最终通过。此测试不替代最终桌面 UI 验证。
- 日志：`target/worksheet-footer-required-check.log`、`target/worksheet-footer-required-tests.log`。1501 条翻译键唯一性、七语言字段完整性／新增提示覆盖和 `git diff --check` 通过；未扩展设置项，关于默认当前／上一版本及历史折叠逻辑未改。
- `cargo build --release --locked --offline` 最终成功，37.37 秒，8 项应用警告；日志：`target/worksheet-footer-required-release-build.log`。中间构建后补充空值绘制修正并重新构建，以下信息对应最终产物。
- 产物：`target/release/unity_yaml_viewer.exe`，版本 1.2.8，26,715,648 字节；SHA-256：`912240F701DA0AF3AC5C8D2E22C89D4275651F35F9E0DCAB53882EB940CC8564`。
- 包含底部多工作表独立切换栏（仅多表时保留区域）、横纵滚动条分别按溢出显示，以及类型检查开启时可见且默认关闭的必填开关。保留此前电子表格直读、公式／缓存切换、外部 LibreOffice 编辑及安装器选择。
- 用户问询 Numbers：当前读取库及本软件仍不直读 .numbers；可后续评估 LibreOffice 导入后转临时 ODS 再读表格，但尚未实现或验证，不把该方案记为支持。未启动用户文件的 LibreOffice 编辑或组件安装。
- 未启动最终桌面 GUI，底栏位置／单表释放空间／长标签横向滚动、加载和错误切换、四种滚动溢出组合、实际必填交互、七语言／DPI、关于展开／收起与重开仍待运行验证。没有提交、推送、创建标签或更新 Release。

---
# 当前补充：底部多工作表栏＋必填校验已接入，待关闭程序后确认构建（2026-10-30）

## 底部多工作表切换栏与可选必填校验（2026-10-30，源码）

- 用户要求保持常见表格软件的布局：移除顶部工作表下拉，将工作表名称和当前序号／总数移至底部独立固定区域，位于表格自身水平滚动条下方。只有多于一个工作表时才预留底栏；单个或尚未读取到工作表列表时，表格使用全部剩余高度。
- 底栏与数据区域分别裁剪，不随数据滚动；使用当前主题底色和选中高亮。名称最长显示宽度 260 逻辑像素并提供完整名称提示，超过可用宽度时底栏独立横向滚动并按需显示自己的滚动条。读取后或切换时将选中标签滚入可见范围。加载中底栏保留但禁用标签，失败页仍可切换其他工作表。
- 用户确认类型检查默认允许空白后要求增加“必填”。现仅在类型检查开启时显示此开关，默认关闭；打开后空内容、仅含空白字符（含制表／换行）的内容及短行缺失列都作为校验错误。表头按现有“首行为表头”跳过，0／false／文字 NULL 不视为空值；非空值仍按推断类型检查。空值和类型错误只记一次，按行列顺序合并，开启必填时计数标签为“校验错误”，保持红色标记和上一项／下一项定位；关闭恢复原类型错误计数语义。
- 必填只报告问题，不阻断原有保存，不自动填空，不新增字段级必填规则。开关跟随当前表格会话；电子表格切换／重载沿用既有视图重置逻辑，不新增跨重启持久化设置。适用于 CSV／TSV／PSV 和 XLS／XLSX／ODS 共用视图；内置电子表格仍只读，不写回公式或数据。
- README 中英文、功能参考和关于当前摘要七语言同步；设置最后两项排序、关于默认两版与历史展开／重开恢复逻辑不变。此前滚动条逐轴溢出显示修正继续保留，将与本轮一起构建。
- 验证：`cargo check --tests --locked --offline`、七语言唯一键／字段／新增提示覆盖及 `git diff --check` 通过。补充必填关闭兼容、空白／短行缺列、0／false／NULL、表头选择及类型＋必填合并顺序的测试代码，尚未执行。底栏具体位置、单表释放高度、横向溢出、多语言／DPI、加载／错误切换、必填交互和关于展开／重开仍待运行验证。此前已发现程序占用（PID 40260）；本轮未生成新 EXE，需用户关闭后再次明确确认编译，再检查占用。

---
# 当前补充：表格滑条已修正，因程序占用等待编译确认（2026-10-30）
- 本轮构建前检查发现查看器仍在运行（PID 40260，`target/release/unity_yaml_viewer.exe`），已按 AGENTS.md 停止编译，没有关闭程序。需用户关闭后再次明确确认，再重新检查占用并构建；现有 EXE 尚不含本轮按需滚动条修正。检查日志：`target/table-scrollbars-check.log`。


## 表格滚动条按对应方向溢出显示（2026-10-30）

- 用户澄清此前“始终显示”是有条件的：内容超出宽度才显示水平滚动条，内容超出高度才显示垂直滚动条，两方向独立；空间足够时不显示对应滚动条。
- 共用 TSV／CSV／PSV 与 XLS／XLSX／ODS 表格数据视图改用 `ScrollBarVisibility::VisibleWhenNeeded`，保留实体滚动条和单一双轴视口；需要滚动时保持可见，不依赖悬停，不恢复浮动遮挡。调整窗口或列宽后由布局自动重新判断溢出；原始／数据文本视图沿用已有默认按需显示逻辑。
- README 中英文、功能参考及当前关于摘要七语言同步；设置末尾两项、关于默认两版／历史折叠和重开状态不变。
- 验证：`cargo check --tests --locked --offline`、七语言唯一键／字段完整性和 `git diff --check` 通过。本轮不为这一低影响显示策略增加测试；实际四种横纵溢出组合、缩放窗口／列宽后切换、搜索跳转、七语言布局与关于历史交互仍待运行验证，编译检查不能代替 GUI 验证。构建情况见后续记录。

---
# 当前构建：电子表格数据视图与“在LibreOffice编辑”（2026-10-30）

## 电子表格数据视图与外部编辑入口本地构建（2026-10-30）

- 用户明确确认查看器已关闭并授权编译及样本测试。重新通过系统进程检查确认查看器未运行，目标 EXE 可独占访问后执行；没有自动关闭用户程序。
- `cargo check --tests --locked --offline` 通过；新增表格逻辑测试实际执行 2 项通过，覆盖缓存值 0／缺失结果、公式独立范围、坐标偏移、TSV 内嵌分隔／换行／引号及范围拒绝；普通 TSV 的 9 项解析／类型／搜索／坐标回归测试全部通过。
- 显式执行用户样本对照测试 1 项通过：calamine→TSV→表格解析所得数据与 Python 标准库独立读取的 XLSX XML 逐项比对。4 个工作表共 4250 个有效单元格（3708＋393＋35＋114），35 个公式及缓存结果均一致；数值按浮点数值比较，字符串／布尔值／表达式逐字比较。测试只读取原文件，不产生写回。上述合计 12 项测试通过，其他 377 项未执行，不代表全应用回归。
- 日志：`target/spreadsheet-grid-check.log`、`target/spreadsheet-grid-tests.log`、`target/spreadsheet-sample-tests.log`、`target/spreadsheet-tsv-regression-tests.log`。独立对照数据 `target/animation-state-oracle.json` 被 Git 忽略，样本路径只通过测试环境变量传入，不硬编码入产品或测试源码。
- 1496 条翻译键的唯一性、七语言字段完整性及新增 UI 标签覆盖与 `git diff --check` 通过。
- `cargo build --release --locked --offline` 成功，57.34 秒，8 项应用警告；日志：`target/spreadsheet-grid-release-build.log`。产物：`target/release/unity_yaml_viewer.exe`，版本 1.2.8，26,663,936 字节，SHA-256：`A72F69AF9C070FE161A3335800E1BD89332B5B2553B6DA89CC34156B0578F7AA`。
- 已包含 XLS／XLSX／ODS 表格直读、工作表切换、搜索复制、公式／缓存结果切换，以及此前尚未编译的“在LibreOffice编辑”入口和既有 Scoop／WinGet 管理功能。
- 样本原文件构建后 SHA-256 再次核对仍为 `54100377A26135A00DA7203A8CFC6395FEB607912521AFD5DAF31102DEBB8CAA`，与读取前一致。未实际启动 LibreOffice 编辑用户文件、未启动最终 GUI，也未发起组件安装。
- 待运行验证：实际表格 UI／多工作表与公式切换、选择和右键复制、搜索跳转、日期／样式等限制、外部编辑保存后重载、不同 XLS／ODS、异常／加密／大范围、七语言／DPI 和关于历史展开收起／重开。没有提交、推送、标签或 Release 操作。

---
# 当前补充：电子表格改为原生数据表格，等待关闭程序后确认构建（2026-10-30）

## 发布后的新增：XLS／XLSX／ODS 原生只读数据表格（2026-10-30，源码）

- 用户反馈电子表格转 PDF 的打印分页、空白边距和复制限制不适合查数据，要求像 TSV 一样查看，并确认公式默认显示文件保存的缓存结果、可以查看表达式，不在软件内重算。
- 新增内置 calamine 0.37.0，只读 XLS／XLSX／ODS 不再经过 LibreOffice／PDFium 或打印分页，无需用户另外安装表格读取库。Word／RTF／演示文档继续既有分页预览。普通文件打开、目录树、引用与 URL 下载后的入口均路由到新数据视图；表格不再进入 PDF 全屏逻辑。
- 复用 TSV 的表格、生成的数据文本、类型检查、搜索、可调列宽及选择复制；只读入口明确绕过编辑会话和单元格绑定，不提供修改／保存二进制表格。增加右键“复制单元格内容”，复制完整单元格字符串；表格行号从实际工作表行号 1 开始，列号和检查定位保留原工作表坐标，普通 TSV 的既有零起点行为不改。
- 支持工作表选择、“显示公式”和重载。“在LibreOffice编辑”保留，可直接打开原文档；外部保存后手动重载。后台每次读取当前选定工作表，读取过程中禁用切换／重载以避免重复重任务；关闭预览可取消后续整理，第三方底层解析中途不承诺立即中断。
- 默认显示保存的值／公式缓存结果；切换可查看 `=...`。无缓存明确显示“公式结果未缓存”及表达式，不能把缺失结果伪装为 0，已有缓存的数值 0 正常保留。提示缓存可能过期，需 Excel／LibreOffice 重算并保存后再重载。公式读取失败仍保留可读数值并显示限制；不执行公式／宏，也不写回或固化原文件公式。
- 数据视图不还原字体／颜色／合并／图表／图片／批注／打印布局，日期和自定义数值格式可能显示底层数据。加密／损坏／不兼容格式报读取错误，不改为 PDF 兜底。只接入已有 XLS／XLSX／ODS，不扩展 XLSM／XLSB 或 Apple 格式。
- 文件限 128 MiB，ZIP 文件目录最多 10000 项、声明解压总量不超过 256 MiB；完成解析后的单表显示范围限 250000 格／100000 行／1024 列，两种 TSV 数据文本各限 16 MiB。第三方解析器在进程内工作，范围检查不等同于解析前内存上限或进程资源隔离。
- README 中英文、功能参考、当前关于摘要和新增提示七语言同步；设置末尾排序、关于当前／上一版本展示及历史默认折叠／重开逻辑未改动。
- 依赖解析遇到公司网络波动：未配置代理或替换软件源；从官方 crates.io 索引和 static.crates.io 经 IPv4 下载缺失项并按 Cargo.lock SHA-256 校验，依赖已完整缓存，可继续离线检查。没有安装 Scoop／Office 或下载用户表格。
- 验证：`cargo check --tests --locked --offline` 通过（既有警告），包括缓存值 0／缺失结果、公式独立范围、坐标偏移、TSV 引号／制表符／换行和范围上限测试代码；尚未实际执行这些新测试。准备了可显式运行的忽略测试，从用户指定路径读取实际工作簿并与独立 XML 对照数据比对，默认不含用户路径和内容、不执行用户文件写入。当前未编译新 EXE、未运行 GUI，仍需按此前程序占用要求由用户关闭并再次确认构建。

### 用户样本只读结构核对

- 用户提供 `C:/Users/ekyo/Downloads/animation_state.xlsx`（74696 字节）。使用 Python 标准库只读解包 XML，生成本地 `target/animation-state-oracle.json` 作为后续 Rust 读取对照；target 被 Git 忽略，不将用户数据加入源码。源文件 SHA-256：`54100377A26135A00DA7203A8CFC6395FEB607912521AFD5DAF31102DEBB8CAA`。
- 4 个工作表：dev_animation_state 为 464 行／8 列，3708 个有效单元格；对比为 208 行／2 列，393 个有效单元格；版本标签辅助表为 35 行／1 列，35 个公式且均有缓存结果；保留词辅助表为 114 行／1 列，114 个有效单元格。这是独立 XML 结构核对，不等同于 calamine 读取、表格 UI 或公式显示运行验证。
- 待验证：实际工作簿／多页切换、公式和缓存、无缓存或损坏／加密文件、日期与格式限制、大范围／性能、选择复制与搜索、TSV 原编辑回归、外部编辑与保存重载、七语言／DPI、关于展开收起与重开默认折叠。

---
# 当前补充：在LibreOffice编辑已接入，构建因程序占用等待确认（2026-10-30）

## 外部编辑入口构建前占用检查（2026-10-30）

- 沿用用户此前编译授权进行占用检查，发现 `unity_yaml_viewer.exe`（PID 44008）正在运行，路径为 `C:/Git/UnityYAMLViewer/target/release/unity_yaml_viewer.exe`。按 AGENTS.md 停止后续构建，未自动关闭程序、未换目录构建。必须由用户关闭后再次明确确认编译，再重新检查占用。
- 本轮外部编辑入口和七语言提示已通过 `cargo check --tests --locked --offline`、1476 条翻译键／七语言字段与新 UI 标签覆盖和 `git diff --check`。未执行新的自动测试、未启动用户文档编辑或重新生成 EXE；现有 EXE 仍是 Scoop 主题 Tab 构建，不含“在LibreOffice编辑”。

---
# 当前反馈：Scoop 添加 Extras 时 GitHub 连接失败（2026-10-30）

## Scoop 软件源网络失败运行反馈（2026-10-30）

- 用户运行本轮构建后返回日志：Scoop 已进入 Git 配置 Extras 软件源流程，连接 `github.com:443` 约 21 秒后失败（Could not connect to server），退出码 1，界面能显示原始 Git／PowerShell 诊断。此反馈不表示 LibreOffice 已下载安装成功。
- 本地只读检查确认 `C:/Users/ekyo/scoop/apps/scoop/current/bin/scoop.ps1` 存在，Extras 目录及其 LibreOffice 清单不存在；读取的 Scoop 配置未设置代理，用户 Git 全局配置未见代理条目。未改变网络或代理配置、未重新发起安装、未切换到非官方软件源。下一步需可达 GitHub 的网络／用户提供的可用代理，或使用已下载的官网安装包。

---
# 当前构建：WinGet／Scoop 主题 Tab 与同行状态（2026-10-30）

## WinGet／Scoop 主题 Tab 本地构建（2026-10-30）

- 沿用用户此前“实现后再编译”的授权完成本轮构建；用户随后再次明确表示可以编译。构建前系统进程检查确认查看器未运行，目标 EXE 可独占访问，没有自动关闭程序。
- `cargo check --tests --locked --offline` 通过；`cargo test --locked --offline third_party::` 实际执行 7 项相关测试全部通过，379 项未执行。既有进程识别测试扩展覆盖 Scoop PowerShell 脚本／组件任务识别；并不代表 Scoop 官方脚本、安装流程或 UI 已运行验证。日志：`target/scoop-installer-check.log`、`target/scoop-installer-tests.log`。
- 1467 条翻译键的唯一性、七语言字段完整性、新增安装器提示覆盖与 `git diff --check` 通过。
- `cargo build --release --locked --offline` 成功，38.24 秒，8 项应用警告；日志：`target/scoop-installer-release-build.log`。产物 `target/release/unity_yaml_viewer.exe`，版本 1.2.8，25,954,816 字节；SHA-256：`4E867A46366D39A9934AE41D6A965992A3BFA35919EB7E8B958CCF4A5DFEBC65`。
- 新产物包含顶部主题 Tab、Scoop 同行检测状态／安装／重新检测、安装器选择持久化、Scoop 按需首装及 FFmpeg／LibreOffice 安装路由与路径检测。PDFium 独立下载和既有 WinGet 下载取消逻辑保留。
- 未启动 GUI、未下载或安装 Scoop／软件包；本轮首次安装、Git／extras、权限／网络、跨实例、自定义路径、七语言／DPI 的同行布局和关于历史交互待运行验证。用户对上一版授权弹窗和取消日志的反馈已单独记录，不扩展到本轮 Scoop。没有提交、推送、标签或 Release 操作。

---
# 用户运行反馈：上一版安装调用与授权取消日志通过（2026-10-30）

- 用户确认上一版能发起安装并弹出系统授权窗口，点击取消后日志显示用户取消；不表示组件已安装或 Office 转换通过。本轮 Scoop 与同行 Tab UI 仍待运行验证。

---
# 当前补充：WinGet／Scoop 主题安装器 Tab（2026-10-30，源码）

- 用户指定第三方支持顶部使用与主题一致的 Tab，选中 Scoop 后在同行显示状态并提示安装。已接入，并保存选择；选择只检测，点击安装才下载官方脚本。
- FFmpeg／LibreOffice 安装跟随选择，补充 Scoop 原生程序路径检测；PDFium 独立下载不变。安装时禁止切换，Scoop／组件共用任务互斥和外部进程检查。Scoop 暂不提供取消，保留 WinGet 已确认下载的取消重试。
- `cargo check --tests --locked --offline`、新增提示七语言字段／唯一键与静态覆盖及 `git diff --check` 通过；未执行测试、未启动安装或 GUI、未重新生成 EXE。现有 EXE 仍是此前的重复安装保护构建，不含本轮 Scoop UI。实际状态与布局、首次安装／路径／Git／extras、不同权限／网络和关于历史交互待验证。详细行为与限制见 docs/versions/1.2.8.md 最新章节。

---
# 当前构建：LibreOffice 重复安装保护及下载取消重试（2026-10-30）

## LibreOffice 重复安装保护与取消重试本地构建（2026-10-30）

- 用户明确授权“实现后再编译”；构建前通过系统进程列表确认查看器未运行，目标 EXE 可独占访问。未自动关闭用户程序。
- `cargo check --tests --locked --offline` 通过；`cargo test --locked --offline third_party::` 实际执行 7 项测试全部通过，379 项未执行，不代表全应用回归。覆盖未知状态阻止取消、下载阶段取消条件、日志有界／ANSI 清理、跨线程命名互斥及释放、文件占用与解除、外部／自身任务识别、组件缓存隔离。日志：`target/libreoffice-retry-check.log`、`target/libreoffice-retry-tests.log`。
- 1443 条翻译键的唯一性、七语言字段完整性、新增字面提示覆盖及 `git diff --check` 通过。关于版本顺序、默认两版展示和历史展开逻辑未改动；实际关于七语言布局／折叠／重开仍待 GUI 验证。
- `cargo build --release --locked --offline` 成功，41.56 秒，8 项应用警告；日志：`target/libreoffice-retry-release-build.log`。
- 产物：`target/release/unity_yaml_viewer.exe`；版本 1.2.8；25,885,184 字节；SHA-256：`A6373DC7F55C80FFF3BB93AC146D120B5248E91F85E631D0CF828839DDC94884`。包含本轮重复安装保护与下载取消重试，以及此前 Office 只读预览和安装阶段显示。
- 未启动 GUI、未发起 WinGet／官网安装包安装，真实跨实例／权限、下载取消与文件释放、依赖安装阶段变化、不同 WinGet 输出及 Office 转换仍待运行验证。取消仅针对本程序拥有的 WinGet，不清理下载文件或结束子安装程序；若占用未释放则不会自动开始新任务。未提交、推送、创建标签或发布 Release。

---
# 当前补充：LibreOffice 重复安装保护与下载取消重试（2026-10-30）

- 用户明确要求实现后编译。已增加跨实例互斥、系统安装进程与暂存文件占用检查；15 分钟改为长等待提示并继续监视，不再释放成可重复安装的空闲状态。
- 已确认下载阶段提供二次确认的取消并重试，只结束本程序拥有的 WinGet 进程本身；安装中、未知状态、系统查询失败或外部任务均保留并阻止重复启动。退出且文件释放后才重试，不删除系统暂存文件。
- README 中英文、当前关于摘要及新增提示七语言同步。真实 WinGet、复杂安装时序与 UI 待验证；最终测试与本地产物信息见后续记录。未自动启动组件安装。

---
# 当前补充：Office 预览与安装阶段已完成本地构建（2026-10-30）

## Office 预览与安装状态本地构建（2026-10-30）

- 用户明确授权编译；CIM 查询不可用后，使用进程列表检查无 unity_yaml_viewer 运行，并确认目标 EXE 可独占读写，再开始构建。未关闭任何用户程序、未更换输出目录绕过占用检查。
- `cargo build --release --locked --offline` 成功，耗时 47.35 秒，8 项应用警告；日志：`target/office-preview-release-build.log`。此前 `cargo check --tests --locked --offline`、七语言字段／唯一键与新增提示覆盖、`git diff --check` 已通过。
- 产物：`target/release/unity_yaml_viewer.exe`，文件版本 1.2.8，25,848,320 字节，SHA-256：`AB4C86AB1D1A9E5567900CD8700206E88077A216129EAE4130F3CF83793957E7`。包含 Office 只读预览、LibreOffice 安装期间可用性检测、阶段／WinGet 最近状态／等待时间与超时提示。
- 未执行测试、未启动 GUI 或 LibreOffice／WinGet 安装；文档真实转换、安装阶段与数值进度、失败／超时及七语言界面、关于历史折叠等仍待运行验证。未提交、推送、创建标签或更新 Release。

---
# 当前补充：LibreOffice 安装状态修复（2026-10-30）

- 用户澄清官网安装包已下载、尚未安装，先验证当前流程；没有启动安装或重新下载。
- 已增加安装阶段、WinGet 最近输出、等待时间与无新状态提示；数值进度仅按 WinGet 实际输出显示，未接入 COM API，未实现伪造百分比或可视进度条。解析测试代码仅完成编译检查、尚未执行。
- 用户反馈长期停在“正在安装”。已将无限等待 WinGet 改为安装前及安装期间检测组件可用性，检测成功直接刷新版本／路径；等待超过 15 分钟退出界面等待并提示检查系统安装，不强制结束安装程序。
- 编译检查、七语言字段／唯一键检查和 diff 空白检查通过；未构建 EXE、未启动安装或运行 GUI。当前运行程序仍需后续取得用户明确构建授权并检查占用后更新。具体行为与待验证项见 docs/versions/1.2.8.md。

---
# 当前补充：Office 只读预览源码接入（2026-10-30）

- 用户明确先只读，编辑后续接入；当前版本保持 1.2.8，已有 Release 不变。
- 新增 `src/asset_viewer/office_preview.rs`，复用 LibreOffice 路径检测与 PDFium 查看器，支持 Word／Excel／PowerPoint、OpenDocument、RTF；转换临时副本，表格按打印布局分页。详细限制与待验证项见 `docs/versions/1.2.8.md` 的发布后新增记录。
- `cargo check --tests --locked --offline` 通过；未获生成可执行程序授权，未构建 EXE、未运行测试、未启动 GUI，也未安装组件。真实转换、取消清理、宏与链接设置、各格式排版及七语言界面待验证；后续构建必须先取得用户明确确认并检查程序占用。保留本轮之前所有工作区改动，未提交、未推送或发布。

---
# 当前交接：1.2.6 已正式发布（2026-10-21）

## GitHub 正式发布（2026-10-21）

- 用户确认 Git 已提交、GUI 验证已完成并明确授权发布。远端 master、发布目标提交及构建输入摘要核对一致：b6ec1b30923b285c6605986694af84194d636fc7。
- [v1.2.6](https://github.com/EkyoZZ/UnityYAMLViewer/releases/tag/v1.2.6) 于北京时间 2026-10-21 01:33:13 正式发布；标题仅 v1.2.6，非草稿 / 非预发布，latest API 核对为本版。Release ID：418679687。
- 附件 UnityYAMLViewer-v1.2.6-windows-x64.exe，24,288,768 字节；GitHub asset.digest 与本地 SHA-256 一致：F8B69F36AF2F72F4B81C5DD74ED4506DEE36F2BC0901D2082E712840BC7F297B。
- 草稿阶段完成上传和摘要核验后转为正式发布；标签 v1.2.6 指向上述提交。未重新编译，未改变旧版本标签或附件。发布证据：target/v1.2.6-published.json。
- 23 项相关自动测试通过；GUI 验证由用户确认完成。未执行全部自动测试，未额外宣称全格式透明视频兼容性已验证。
- 发布后状态仅更新本地文档，未自动提交或推送。

---
# 当前交接：1.2.6 已构建，等待用户提交后通知发布（2026-10-21）

## 本轮 1.2.6 构建与验证（2026-10-21）

- 用户明确授权升级与编译，编译前检查程序未运行、目标 EXE 可独占访问，未自动关闭程序。
- cargo check --tests --locked --offline 通过；23 项相关测试实际执行并通过：连续图 18、字幕逻辑 3、本地化 2；未执行其他 311 项，不代表完整应用回归。日志：target/v1.2.6-asset_viewer-seamless-tests.log、target/v1.2.6-subtitle_player-tests-tests.log、target/v1.2.6-localization-tests-tests.log。
- cargo build --release --locked --offline 成功（23.07 秒，8 项应用警告）；日志：target/v1.2.6-release-build.log。Cargo.toml / Cargo.lock / EXE 版本均为 1.2.6；1126 条七语言字段与唯一键、关于版本顺序静态核对及 git diff --check 通过。
- 产物：target/release/unity_yaml_viewer.exe；大小：24288768 字节；SHA-256：F8B69F36AF2F72F4B81C5DD74ED4506DEE36F2BC0901D2082E712840BC7F297B。
- README 以 1c96245 精简版为模板，维持 101 行；不含版本日志或发布流程状态，细节移入功能参考。
- 未运行最终 GUI；关于展开 / 收起和重开、字体、透明视频、布局及背景恢复仍待运行验证。源码由用户自行提交 Git，等待用户提交后通知再发布；未提交、未推送、未创建标签或 Release、未上传附件。

- 版本记录：docs/versions/1.2.6.md；发布说明草稿：docs/releases/1.2.6.md。未来 Release 显示标题只能为 v1.2.6；发布前核对用户提交与本次构建源码一致。

---
# 当前交接：1.2.5 媒体详细信息与摘要本地构建（2026-10-21）

### 媒体详细信息与摘要本地构建（2026-10-21）

- 用户明确授权编译；编译前确认程序未运行、目标 EXE 可独占访问。cargo build --release --locked --offline 成功（23.68 秒，8 项应用警告）；日志：target/media-details-release-build.log。
- 包含文件 / 视频 / 音频 / 字幕分组详情、逐轨音频参数与音乐标签；视频页基础摘要及两行直接详细信息入口；纯音频所选音轨摘要、详细入口与音轨切换逻辑同步。
- 产物：target/release/unity_yaml_viewer.exe；文件版本：1.2.5；大小：24285184 字节；SHA-256：96C1194759813FEE5453B606AAFB4BB43AAF59BB713660CB328A9C13584F9AF6。
- git diff --check 通过；未启动 GUI、未重复执行测试；菜单布局、不同格式元数据、多音轨切换及七语言待运行验证。未上传或更新 GitHub Release。

---
# 当前交接：1.2.5 字幕与播放界面本地构建（2026-10-21）

### 字幕与播放界面本地构建（2026-10-21）

- 用户明确授权编译；编译前确认程序未运行，目标 EXE 可独占访问。cargo build --release --locked --offline 成功（21.54 秒，8 项应用警告）；日志：target/media-ui-release-build.log。
- 包含连续图另存 120 × 40 / 字号 16 且紧随两行文字、最近打开限高滚动及底部固定清空、关于作者署名、字幕样式系统字体选择与底部居中按钮 / 默认宽度 320，以及透明 GIF / 视频棋盘底图。缓存统计已按用户决定恢复自动逻辑。
- 产物：target/release/unity_yaml_viewer.exe；文件版本：1.2.5；大小：24216064 字节；SHA-256：15907B22629FAC6214B70D8E51B2B03442429CD110188FC34203658DB91D4630。
- git diff --check 通过；本轮未启动 GUI、未重复执行测试；系统字体实际应用、菜单滚动、透明 MOV / WebM 解码及界面布局待运行验证。未上传或更新 GitHub Release。

---
# 当前交接：1.2.5 统一背景设置与连续图布局本地构建（2026-10-21）

### 统一背景设置与连续图布局本地构建（2026-10-21）

- 用户明确授权编译；编译前确认程序未运行、目标 EXE 可独占访问。cargo build --release --locked --offline 成功（23.20 秒，8 项应用警告）；日志：target/shared-background-release-build.log。
- 包含各类预览共用背景模式与自定义颜色、初始自定义色黑色及持久化；连续图背景色选项移至模式后方，另存按钮与两行标题整体对齐。显示标签统一为背景色。
- 产物：target/release/unity_yaml_viewer.exe；文件版本：1.2.5；大小：24195584 字节；SHA-256：ACC0A4D78FB84B228B9D6558D865619C2F827A80F2DFB400D477F52098AA77B4。
- git diff --check 通过；未运行 GUI，跨窗口同步、重启恢复、记录写入失败及标题布局仍待运行验证。本轮未重复执行测试，未上传或更新 GitHub Release。

---
# 当前交接：1.2.5 主题 Tab 与工具栏布局本地构建（2026-10-20）

### 主题 Tab 与工具栏布局本地构建（2026-10-20）

- 用户明确授权，编译前确认程序未运行、目标 EXE 可独占访问。cargo build --release --locked --offline 成功（21.68 秒，8 项应用警告）；日志：target/preview-toolbar-release-build.log。
- 包含图片通道及三处背景的主题 Tab、图片工具按钮移至文件名后、静态预览排序轴主题 Tab 与紧凑辅助线开关；保留此前预览像素和背景修复。
- 产物：target/release/unity_yaml_viewer.exe；文件版本：1.2.5；大小：24238080 字节；SHA-256：39D9168B82467EC8D34817CDCD0913CCD078C3269F4BB8CE6EE3CE84C0A798CE。
- git diff --check 通过；未启动 GUI，布局、Tab 交互、辅助线开关、七语言及不同 DPI 待运行验证。本轮未重复执行已有测试，未上传或更新 GitHub Release。

---
# 当前交接：1.2.5 预览清晰度与背景选项本地构建（2026-10-20）

### 预览清晰度与背景选项本地构建（2026-10-20）

- 用户明确授权编译，编译前检查程序未运行且目标 EXE 可独占访问。cargo build --release --locked --offline 成功（23.95 秒，8 项应用警告）；日志：target/preview-background-release-build.log。
- 包含连续图小图保留原始像素、超限等比最近邻缩小和三栏棋盘格对齐；普通图片移除固定倍率按钮，普通图片 / 九宫格 / 连续图新增背景选择；连续图使用绿色另存大按钮。
- cargo test --locked --offline preview_pixel_tests 实际执行 2 项并全部通过（小图 RGBA 保真、超限等比且不插值）；其余 332 项未执行。日志：target/preview-pixel-tests.log。git diff --check 通过。
- 产物：target/release/unity_yaml_viewer.exe；文件版本：1.2.5；大小：24132608 字节；SHA-256：73A80E84EBCB96BFBEBBD00A9F0E6C5D0B55288F0D2A99BCBDF1BEE1590A777E。
- 未启动 GUI；三栏清晰度、背景切换、按钮布局、七语言与不同 DPI 待运行验证。未上传或更新 GitHub Release。

---
# 当前交接：1.2.5 像素对齐棋盘格本地构建（2026-10-20）

### 像素对齐棋盘格本地构建（2026-10-20）

- 用户明确授权，编译前确认程序未运行，目标 EXE 可独占访问。cargo build --release --locked --offline 成功（21.51 秒，8 项应用警告）；日志：target/pixel-grid-release-build.log。
- 包含普通图片最近邻采样、800% 起棋盘格每格对齐一个源像素、低倍固定格大小及每帧拖动位移修正；保留此前九宫格标签与覆盖保存修复。
- 产物：target/release/unity_yaml_viewer.exe；文件版本：1.2.5；大小：24113152 字节；SHA-256：07787D3AEF306DEE60BB06D25F366D0623A35534C87F714DEFCE76C57BE40339。
- git diff --check 通过；本轮未启动 GUI，阈值切换、缩放和平移对齐及不同 DPI 待运行验证。未上传或更新 GitHub Release。

---
# 当前交接：1.2.5 发布后预览与另存修复本地构建（2026-10-20）

### 预览调整本地编译（2026-10-20）

- 用户明确授权，编译前确认程序未运行且目标 EXE 可独占访问。cargo build --release --locked --offline 成功（21.30 秒，8 项应用警告）；日志：target/preview-release-build.log。
- 包含普通图片最近邻采样、连续图与普通预览棋盘背景无边缘抗锯齿、九宫格上下标签移至左右，以及前述覆盖保存修复。
- 产物：target/release/unity_yaml_viewer.exe；版本：1.2.5；大小：24118784 字节；SHA-256：E99B4749515F1F9D3460476B7138CFEA9B7C0A10EF5B260893DF12303717465A。
- 未启动 GUI，黑白细线是否消除、标签布局、确认弹窗及七语言实际显示仍待运行验证；未上传 Release。

---
# 当前交接：1.2.4 已正式发布（2026-10-18）

北京时间 2026-10-18 23:49:41，用户确认提交并明确授权发布后，GitHub v1.2.4 正式发布。标题仅 v1.2.4，非草稿 / 非预发布，latest API 已核对为 v1.2.4。

发布页：https://github.com/EkyoZZ/UnityYAMLViewer/releases/tag/v1.2.4 ，Release ID 416542539。远端 master 已实时核对，标签指向用户提交 981b6c39e846d4eecdc0818870a11ef412662033；与构建基线 bc0e243 之间仅文档变化。

沿用现有 Release EXE，未重新编译。附件 UnityYAMLViewer-v1.2.4-windows-x64.exe，23,726,080 字节，版本 1.2.4，SHA-256 A43EFC4E0372110CB3EE4148DC9EFDC99F0D4848EB0513BEC55DBBBDE0638887；GitHub asset.digest 与本地一致。证据 target/v1.2.4-published.json。

版本记录、索引、CHANGELOG、发布说明和本交接已更新真实发布状态；这些发布后文档改动尚未提交 / 推送，由用户自行同步。不重打标签或重传附件，原有 GUI / 测试执行与性能验证边界仍保留。下方待提交 / 未发布说明为历史阶段，以本节为准。

---
# 当前交接：1.2.4 文档与附件准备完成，等待用户提交（2026-10-18）

本节优先于下方历史阶段记录。用户确定本版功能范围，由用户自行提交 Git；用户表示提交后可以发布。**本轮只准备文档及现有 EXE 的同字节发布附件，不提交、不推送、不打标签、不发布。后续须等用户确认提交完成，并核实远端已包含目标提交。**

## 最终资料

- 整理前工作区干净，源码基线 bc0e243（增加 csv,tsv,psv 表格查看和编辑,格式验证,查找定位）。本轮仅修改文档并复制已有产物，未重新编译。
- 最终功能、限制和验证边界：[版本记录](docs/versions/1.2.4.md)；对外更新内容：[发布说明](docs/releases/1.2.4.md)。逐轮原始记录完整保留到 [开发归档](docs/versions/archive/1.2.4-development-history.md)。索引与 CHANGELOG 已同步。
- Cargo / EXE 版本 1.2.4。最新构建日志 target/table-json-kind-release-build.log；Release 构建成功，7 条既有应用警告。
- 原 EXE：target/release/unity_yaml_viewer.exe；发布附件：target/release/UnityYAMLViewer-v1.2.4-windows-x64.exe。
- 两份产物均为 23,726,080 字节，SHA-256 A43EFC4E0372110CB3EE4148DC9EFDC99F0D4848EB0513BEC55DBBBDE0638887。附件在 target 下，不需提交 Git。
- 用户多轮截图反馈已用于修正布局；代理未运行最终完整 GUI 回归，新增测试仅完成 cargo check --tests，未执行测试二进制。发布授权不能替代全部语言 / DPI、多轨字幕导出、大表性能等验证，边界保留在版本记录。
- README 保持中英文实际支持 / 限制，不添加发布流程或逐版本日志。关于窗口当前 1.2.4 / 上一版 1.2.3，其他历史默认折叠；七语言摘要保留，本轮未改源码或重打 EXE。

## 用户提交后的发布步骤

1. 用户确认已提交后，读取新的目标提交和工作区状态；检查本轮文档已包含，实时核实远端分支包含该提交，不仅依据本地 origin 缓存。若尚未推送，先让用户完成同步，不发布远端缺失的提交。
2. 复核 Cargo 版本、两份 EXE 的文件版本 / 字节数 / SHA-256、发布附件及 docs/releases/1.2.4.md。沿用现有 EXE，不自动重编译；若用户授权新编译仍需先检查占用。
3. 检查 v1.2.4 标签及 Release 是否已存在，避免覆盖。按照本会话用户提交后发布的授权，标签指向已核实的提交，使用上述更新说明和附件。Release API 的 name 只允许 v1.2.4，正式发布而非草稿 / 预发布。
4. 核对标签实际提交、Release 状态、Latest、附件名 / 大小及 GitHub asset.digest。真实发布成功后再更新版本记录、索引、CHANGELOG、发布说明与本交接的发布时间 / 链接，不把构建成功写成已发布。

---
# 当前交接：1.2.3 已正式发布（2026-10-18）

北京时间 2026-10-18 13:30:30，用户确认已推送后，GitHub v1.2.3 正式发布，非草稿 / 非预发布，已核对 latest API 为 v1.2.3。发布页 https://github.com/EkyoZZ/UnityYAMLViewer/releases/tag/v1.2.3 ，Release ID 416256040，目标提交 eab07a7b741eeb188c8b08a2b2eefa3a51c6d2df。

沿用验收 EXE，未重新编译。附件 UnityYAMLViewer-v1.2.3-windows-x64.exe，23,282,176 字节，SHA-256 F634207A4470CCFF9343787BA25288364D29F18AF15C02F0F6C44164A437F358，GitHub asset.digest 和本地一致。发布证据 target/v1.2.3-published.json。

版本记录、索引、CHANGELOG、发布说明和本交接已补记真实发布状态；这些是发布后的本地文档修改，未自动提交 / 推送，用户可自行同步。不需要重打标签或重发附件。此前等待推送 / 未发布描述为历史状态，以本节为准。验证边界与功能限制仍保留。

---
# 当前交接：1.2.3 发布准备完成，等待用户推送确认（2026-10-18）

本节优先于下方所有历史阶段状态。用户确认最新视频 / GIF 整框播放交互已验证并授权正式发布；为避免推送权限问题，用户自行提交 / 推送本轮文档。**当前不能创建标签或 GitHub Release，必须等用户明确确认推送完成。** 本轮未提交、未推送、未打标签、未发布，未重新编译。

## 文档与产物

- 源码基线提交 b161773；整理前工作区干净，本轮只修改文档。Cargo.toml / Cargo.lock 与本地 EXE 都为 1.2.3。
- 最终功能 / 限制 / 验证：[版本记录](docs/versions/1.2.3.md)；对外更新内容：[发布说明](docs/releases/1.2.3.md)。版本索引与 CHANGELOG 已链接，状态为待用户推送 / 未发布。
- 原版逐轮记录完整保留到 docs/versions/archive/1.2.3-development-history.md，升级前记录仍在 archive/1.2.3-development.md；旧记录的待实现 / 旧哈希只代表当时阶段。
- 沿用最后一次已验收 Release：target/release/unity_yaml_viewer.exe，23,282,176 字节，文件 / 产品版本 1.2.3，SHA-256 F634207A4470CCFF9343787BA25288364D29F18AF15C02F0F6C44164A437F358。构建日志 target/media-canvas-click-release-build.log，19.78 秒，保留既有警告。
- 已复制并复核发布附件 target/release/UnityYAMLViewer-v1.2.3-windows-x64.exe，同字节数 / SHA-256；target 通常忽略，不要求用户把 EXE 提交 Git。不得误用历史体验构建。
- 最新用户确认覆盖整框点击；此前定位文件 / 复制地址及页签堆叠有明确验收。其他复杂场景的待验证边界保留在最终版本记录，发布授权不等于全面回归通过。

## 用户推送后的发布步骤

1. 用户提交并推送本轮文档后明确告知。再检查工作区、远端 master 与本地目标提交一致，并确认包含 b161773 及整理后的文档；不要凭当前本地 origin/master 缓存宣称远端已同步。
2. 复核 Cargo 版本、EXE 版本 / 字节数 / SHA-256、附件命名及 docs/releases/1.2.3.md。不重新编译，除非用户再次明确授权；授权编译也必须先检查程序进程及 EXE 独占访问。
3. 检查 v1.2.3 标签 / Release 是否已存在，避免覆盖。创建指向已确认推送提交的 v1.2.3，使用本版发布说明和上述验收附件，正式发布而非预发布 / 草稿。
4. 核对发布页、最新正式版、目标标签提交、附件名 / 大小 / GitHub asset.digest。成功后才将版本记录、索引、CHANGELOG、发布说明和本交接更新为真实发布时间 / 链接；如后续文档仍需推送而无权限，交给用户处理，不伪报同步。

本轮只整理文档和复制已有附件，README 仍按实际已支持 / 限制维护，不加入内部发布流程。源码中的关于窗口保持默认 1.2.3 / 1.2.2，历史默认折叠，七语言保留；本轮没有改变源码或已有产物。

---

## 视频 / GIF 整框点击 Release 构建（2026-10-18）

- 用户明确授权后，相关程序进程检查及目标 EXE 独占读写检查通过；cargo build --release --locked --offline 成功（19.78 秒，保留既有警告）。
- 产物 target/release/unity_yaml_viewer.exe，版本 1.2.3，23282176 字节，SHA-256：F634207A4470CCFF9343787BA25288364D29F18AF15C02F0F6C44164A437F358。日志 target/media-canvas-click-release-build.log。
- 包含视频 / GIF 整个预览画布（含留白）左键单击播放 / 暂停，保持自由缩放拖动阈值和播放列表控件排除区域。
- 未启动 EXE，实际留白单击、拖动与控件交互待 GUI 验证；未运行测试断言，未提交或发布。
---

## 视频 / GIF 整框点击播放暂停（2026-10-18）

- 播放暂停的左键单击命中从实际画面扩大到整个可见预览画布，包括上下 / 左右留白，适应窗口、原尺寸、自由缩放和全屏共用。
- 自由缩放保持原有按下 / 移动 / 松开手势及拖动阈值，拖动画布不触发播放切换；松开在框外不触发。播放列表浮层 / 外部控件排除区域继续生效，进度条不在预览画布内。右键菜单和滚轮缩放保留。
- README 中英与当前关于摘要七语言同步。cargo check --tests --locked --offline、git diff --check 及翻译七列 / 唯一键检查通过，日志 target/media-canvas-click-check.log。未构建 EXE，实际留白单击、拖动、全屏和播放列表控件待 GUI 验证。

---

## 文件右键菜单用户验证（2026-10-18）

- 用户在最新文件右键菜单 Release 构建后明确反馈“已验证”，据此记录本轮右键菜单、打开文件所在目录并选中文件、复制文件地址功能用户验证通过。
- 对应 1.2.3 本地产物 SHA-256：AF8B9E49E2D72002E660F6E466A28FD457D708AFBCFF3D1ADE65D5605FBE9F80。该反馈不扩展为其他历史待验证功能、全部语言 / DPI 或所有路径场景均已验证；未发布。
---

## 文件右键菜单 Release 构建（2026-10-18）

- 用户明确授权后，相关程序进程检查及目标 EXE 独占读写检查通过；cargo build --release --locked --offline 成功（20.16 秒，保留既有警告）。
- 产物 target/release/unity_yaml_viewer.exe，版本 1.2.3，23281152 字节，SHA-256：AF8B9E49E2D72002E660F6E466A28FD457D708AFBCFF3D1ADE65D5605FBE9F80。日志 target/file-location-menu-release-build.log。
- 包含页签、堆叠文件项和预览文件名的右键定位 / 复制地址；定位使用资源管理器选中目标文件。
- 未启动 EXE，实际右键菜单、Explorer 选中与剪贴板操作待 GUI 验证；未运行测试断言，未提交或发布。
---

## 文件定位与地址右键菜单（2026-10-18）

- 页签（堆叠标题对应当前代表文件）、堆叠菜单每个文件名、图片 / PDF / 媒体预览文件名新增右键菜单：打开文件所在目录、复制文件地址。Explorer 使用 /select, 选中目标文件，含空格 / 中文路径通过独立参数传递，不使用 shell 拼接。
- 缺失文件禁用定位，仍可复制路径；网络资源对应本地缓存文件，不作为原始 URL。定位启动失败在菜单中显示错误。README 中英、关于与菜单七语言同步。
- cargo check --tests --locked --offline、git diff --check、七列及唯一键检查通过，日志 target/file-location-menu-check.log。未构建 EXE，实际 Windows Explorer 选中及多层菜单交互待 GUI 验证。
- 另完成真实 GIF 帧时长只读核验：D:/Image/66b3de17ly1hzt5zili3qg20b40b4x6u.gif 共 877 帧，原始 GCE 延时与 FFprobe 一致：0.030 秒 584 帧、0.040 秒 292 帧、0.200 秒 1 帧。前八帧 3,4,3,3,4,3,3,4 百分之一秒，显示可变帧时长符合源文件。

---

## GIF 进度格式 Release 构建（2026-10-18）

- 用户明确授权后，相关程序进程检查及目标 EXE 独占读写检查通过；cargo build --release --locked --offline 成功（22.46 秒，保留既有警告）。
- 产物 target/release/unity_yaml_viewer.exe，版本 1.2.3，23211008 字节，SHA-256：04EFD78F056953155BA48345A61807DFCF27660118D1FDCAF03602ECF2146F65。日志 target/gif-progress-release-build.log。
- 包含 GIF 进度和悬停提示格式 h:mm:ss.mmm(f00)/h:mm:ss.mmm(f00) · 0.030 s/f；f 前置，与视频一致，f / s/f 不翻译。原有按帧实际时长分布的进度条刻度保留。
- 未启动 EXE，实际进度文字、悬停、窄窗口与刻度显示仍待 GUI 验证；未运行测试断言，未提交或发布。
---

## GIF 进度时间与固定单位（2026-10-18）

- GIF 进度文字及悬停提示统一为 当前时间(当前帧f)/总时间(总帧数f) · 0.030 s/f。时间为 h:mm:ss.mmm，帧号从 1 开始、至少两位，不截断大帧号；f 在数字后，s/f 固定不翻译。视频 / 普通音频格式不变。
- 可变帧率 GIF 的 s/f 仍取当前帧实际时长；时间索引未就绪时保留时间和已知帧数，显示 — s/f，不用总时长猜测当前帧时长。
- README 中英及关于摘要七语言同步。cargo check --tests --locked --offline、git diff --check 及七列 / 唯一键检查通过，日志 target/gif-progress-check.log。未构建 EXE，实际窄窗口显示、播放 / 拖动与悬停提示待 GUI 验证，未发布。

---

## PDF 过渡菜单 Release 构建（2026-10-18）

- 用户明确授权后，相关进程检查及目标 EXE 独占读写通过；cargo build --release --locked --offline 成功（19.95 秒，保留既有警告）。本次恢复仅核对上次已完成产物，未重复构建。
- 产物 target/release/unity_yaml_viewer.exe，版本 1.2.3，23268864 字节，SHA-256：C7D471CA187BA40A3F3229B995E3731126904F1D4AC05B999FB436EB625B10E7。日志 target/pdf-transition-release-build.log。
- 包含单页隐藏自动翻页设置、翻页保留旧画面、超过 1 秒才显示加载提示，以及六项过渡菜单。中文首项仅显示“无”，不附加英文或默认标记；英文语言显示 None。
- 未启动 EXE，实际过渡动画、不同页面尺寸、加载提示与单页布局待 GUI 验证；未运行测试断言，未提交或发布。
---

## PDF 翻页过渡下拉菜单（2026-10-18）

- 按用户最新要求，循环后使用“过渡”下拉菜单，第一项 / 默认“无”（英文 None），其后为淡入淡出、左右滑动、推页、擦除、缩放淡入。不开启翻书效果。单页与页数未知时随自动翻页设置一起隐藏。
- 非无效果时，新页面就绪才捕获旧纹理并开始 0.25 秒平滑动画；保留原先等待时显示旧页及超过 1 秒才显示转圈。手动 / 自动 / 全屏共用效果；滑动、推页和擦除根据页码前后决定方向，循环末页回首页按向前页码方向处理。
- 动画最多额外保留一张旧页面纹理，结束或切换样式后释放；缩放刷新不触发翻页动画。不同尺寸页面在新页面矩形内过渡，旧纹理短暂适配到新矩形，不是纸张卷曲或透视翻书。关闭 / 重载按现有生命周期清理。
- README 中英、关于摘要与选项七语言同步。cargo check --tests --locked --offline、git diff --check 及七列 / 唯一键检查通过，日志 target/pdf-transition-check.log。未生成 EXE，实际五种效果、不同尺寸与 DPI、全屏和循环的视觉与性能待验证，未发布。

---

## PDF 翻页保持画面与延迟加载提示（2026-10-18）

- 翻页不再清空当前纹理 / 尺寸；独立记录请求页和已显示页，即使新旧页尺寸相同仍请求新页面。新页结果成功后统一更新纹理、尺寸、页码，并重置平移；加载期间保持上一页画面与页码，避免空白闪烁。自动 / 方向键 / 圆形按钮翻页共用此行为。
- 每次后台渲染记录单调时钟起点，等待达到 1 秒后才显示转圈；首次打开无画面时同样延迟，保留 100ms 重绘以便跨过阈值；有旧画面时转圈叠在画布左上，不替换旧页面。
- README 中英和关于摘要七语言同步。cargo check --tests --locked --offline、git diff --check、七列和唯一键静态检查通过，日志 target/pdf-page-transition-check.log。未生成 EXE，实际连续翻页、不同纸张尺寸、慢加载与全屏仍待 GUI 验证，未发布。

---

## 单页 PDF 隐藏自动翻页设置（2026-10-18）

- 仅页数大于 1 时显示文件名后的自动翻页开关、秒数 / 单位和循环开关。页数未知及单页隐藏整组设置，单页停止自动计时，避免无意义刷新。文件名及其他预览工具保留。
- README 中英及当前关于摘要七语言同步。cargo check --tests --locked --offline、git diff --check、七列与唯一键检查通过，日志 target/pdf-single-page-check.log。未构建新 EXE，实际单页 / 多页及加载过渡 GUI 待验证。

---

## PDF 循环与重载按钮修复 Release 构建（2026-10-18）

- 用户明确授权后，相关程序进程检查及目标 EXE 独占读写检查通过；cargo build --release --locked --offline 成功（19.86 秒，保留既有警告）。
- 产物 target/release/unity_yaml_viewer.exe，版本 1.2.3，23318016 字节，SHA-256：21102A7C73516DB6137C5B01D2F523E988B4EE07CF2549335C8BDD1506CEA4FF。日志 target/pdf-loop-release-build.log。
- 包含秒数后的循环开关、开启后末页回到第一页（全屏同样生效），以及缩放 / 翻页期间重载按钮保持稳定、在途渲染完成后处理合并的重载请求。
- 未启动 EXE，实际开关布局、循环 / 末页行为和重载按钮视觉待 GUI 验证；未运行测试断言，未提交或发布。

---

## PDF 自动翻页循环开关（2026-10-18）

- 在自动翻页秒数 / 单位之后新增“循环”，复用现有主题开关样式，默认关闭，不持久化。自动翻页开启时，循环开启会在末页停留完整间隔后回到第一页继续；关闭循环则在末页停止。单页 PDF 循环保持当前页，不重复渲染。
- 切换循环重置计时；循环本身不启动自动翻页，全屏沿用当前设置。README 中英及关于摘要七语言同步。
- cargo check --tests --locked --offline、git diff --check 及七列 / 唯一键检查通过，日志 target/pdf-loop-check.log。未构建 EXE，实际开关布局 / 全屏循环与末页行为待 GUI 验证，未发布。

---

## PDF 重载按钮闪烁修复（2026-10-18）

- 原因是缩放 / 翻页的每次后台渲染都将“重载”切换为禁用，任务完成后恢复启用。按钮改为保持启用与稳定样式；渲染期间点击重载只登记一次请求，当前任务结束后再重载，避免叠加原生任务或旧结果覆盖新状态。
- 当前关于摘要七语言同步；README 能力范围不变。cargo check --tests --locked --offline、git diff --check 及翻译静态检查通过，日志 target/pdf-reload-button-check.log。未构建新 EXE，连续缩放 / 翻页及渲染中重载的实际 GUI 待验证。

---

## PDF 清晰度与自动翻页 Release 构建（2026-10-18）

- 用户明确授权后，相关程序进程检查及目标 EXE 独占读写检查通过；cargo build --release --locked --offline 成功（21.28 秒，保留既有警告）。
- 产物 target/release/unity_yaml_viewer.exe，版本 1.2.3，23321600 字节，SHA-256：412A96CB4A19193B9CA0AD7B9A3730630743788B5DC3730B187FB1B29F240F4A。日志 target/pdf-auto-page-release-build.log。
- 包含 PDF 100% 的 96 DPI 基准换算、物理像素对齐、屏幕文字抗锯齿，以及文件名后现有样式的自动翻页开关、默认 5 秒及 1–3600 秒设置，全屏继续、末页停止。
- 未启动 EXE，实际清晰度与 Adobe 对照、定时翻页、末页停止和 GUI 布局待运行验证；未运行测试断言，未提交或发布。

---

## PDF 自动翻页（2026-10-18）

- 文件名同行后新增“自动翻页”，复用 theme::toggle_switch 开关，跟随当前主题；后接整数秒输入和单位，默认 5 秒，范围 1–3600 秒，默认关闭，不持久化。
- 开启后对当前显示的 PDF 定时向后翻页，全屏隐藏标题栏但继续计时；末页停留一个间隔后关闭自动翻页，不循环。渲染期间暂停计时，出现错误停止；修改开关 / 间隔或手动翻页重置累计时间。离开预览不后台翻页、不补跳漏过的页面。
- 自动翻页不改变文件，不执行 PDF 编辑。README 中英与关于摘要七语言同步。
- cargo check --tests --locked --offline、git diff --check 及七列 / 唯一键检查通过，日志 target/pdf-auto-page-check.log。未构建 EXE，实际定时 / 全屏 / 多页末页 / 鼠标输入与主题待 GUI 验证，未发布。

---

## PDF 100% 清晰度与 DPI 修正（2026-10-18）

- 修正 PDFium 返回的 1/72 英寸页面尺寸直接作为 UI 逻辑像素的问题：转换为 96 DPI 基准，再叠加当前窗口 pixels_per_point；100% 页面宽高约为此前的 4/3，适应窗口仍按可用尺寸计算，不承诺与 Adobe 自定义显示 DPI 设置完全一致。
- 页面绘制起点与显示尺寸对齐实际物理像素，减少半像素平移及纹理二次缩放模糊；启用 FPDF_ANNOT | FPDF_LCD_TEXT（屏幕文字抗锯齿）。来源依据 PDFium public/fpdfview.h 的页面单位与渲染标志定义。
- 单边 4096 上限保持；超过该上限仍会放大有限分辨率纹理，内嵌低分辨率扫描图无法恢复原本不存在的细节。文字与图片、不同 DPI 下的实际观感及 Adobe 同文档对照尚待运行验证，不能宣称已达到相同清晰度。
- README 中英及关于七语言同步。cargo check --tests --locked --offline、差异与翻译静态检查通过，日志 target/pdf-sharpness-check.log。未构建 EXE或执行 GUI，未发布。

---

## PDF 悬浮翻页与全屏 Release 构建（2026-10-18）

- 用户明确授权编译后，检查无相关程序进程，目标 EXE 独占读写通过；cargo build --release --locked --offline 成功（19.44 秒，保留既有警告）。
- 产物 target/release/unity_yaml_viewer.exe，版本 1.2.3，23296512 字节，SHA-256：952C8597A9F761B2884B0B728861545BC0F3890528EC6C8CA5D3B67B010789B2。日志 target/pdf-fullscreen-release-build.log。
- 包含底部页码 / 缩放悬浮显示、等高圆底矢量翻页按钮、上 / 左上一页及下 / 右下一页，以及重载后的全屏按钮、F11 切换和 Esc 退出，黑底全屏保留底部控件。
- 未启动 EXE，实际浮层布局、DPI、翻页及 Windows 全屏交互待 GUI 验证；未运行测试断言，未提交或发布。

---

## PDF 黑底全屏查看（2026-10-18）

- “全屏”按钮放在“重载”之后，F11 同样可进入。全屏隐藏主工具栏、页签和 PDF 顶部工具栏 / 说明，以黑色背景显示页面，保留底部页码 / 缩放浮层、圆形翻页按钮、方向键、滚轮缩放及拖动。
- 再按 F11 或 Esc 退出；切换到其他文件也退出 PDF 全屏。保留当前页码、缩放及平移状态，适应窗口模式随全屏可用尺寸重新计算。PDF 全屏使用独立状态，不改变媒体全屏标志。
- README 中英文、关于摘要七语言同步。cargo check --tests --locked --offline、git diff --check 和七列 / 唯一键静态检查通过；日志 target/pdf-fullscreen-check.log。未生成 EXE，实际 Windows 全屏、快捷键、底部控件和恢复窗口待 GUI 验证，未发布。

---

## PDF 底部悬浮翻页与方向键（2026-10-18）

- 移除顶部翻页 / 页码输入控件，底部居中显示“当前页/总页数 缩放%”；左右各独立半透明黑色圆底按钮，间隔 12，直径与信息底板高度一致。复用图片缩放浮层的 13pt 字体、水平 12 / 垂直 6 内边距及底部 8 间距。
- 三角形用矢量多边形绘制，以几何重心对齐圆心；边界或加载期间按钮置灰。左 / 上键上一页，右 / 下键下一页，不越界；输入控件获得键盘焦点时不抢方向键。翻页重置平移，保留缩放模式。顶部适应窗口 / 宽度、固定倍率及重载保留。
- README 中英及当前关于摘要七语言同步。cargo check --tests --locked --offline 通过（target/pdf-floating-nav-check.log），git diff --check 及七列 / 唯一键静态检查通过。未构建 EXE或运行 GUI，按钮中心、浮层位置、DPI、方向键及多页切换实际交互待验证。

---

## 第三方检测同步与主题标题 Release 构建（2026-10-18）

- 用户明确授权后，相关进程检查及目标 EXE 独占读写检查通过；cargo build --release --locked --offline 成功（19.65 秒，保留既有警告）。
- 产物 target/release/unity_yaml_viewer.exe，版本 1.2.3，23308288 字节，SHA-256：0963AA18B7529FB9A7EEB02CCE24D44D84CA75A32F4D3D455AD388C1776132F1。日志 target/third-party-refresh-release-build.log。
- 包含 PDFium / FFmpeg 安装后检测与重新检测结果同步、PDF 失败预览重试，以及深色亮蓝 / 浅色深蓝组件标题。关闭第三方窗口不再触发额外检测或刷新；已启动任务关闭后仍可完成结果同步。
- 未启动 EXE，实际安装 / 检测同步、PDF 渲染和深浅主题显示待 GUI 验证；未运行测试断言，未提交或发布。

---

## 组件检测结果同步时机调整（2026-10-18）

- 按用户最新要求取消第三方窗口关闭时的检测 / 主窗口刷新。FFmpeg 安装后执行检测，PDFium 下载登记后再次读取并校验实际安装；安装后检测及“重新检测”结果到达时同步主窗口一次。未安装 / 检测失败结果同样触发一次结果同步，不循环重试。
- FFmpeg 通知移至主线程接收结果时；PDFium 沿用 Manager 接收完成后的单次通知。已关闭窗口时后台任务仍可完成同步，关闭动作本身不触发同步。
- README 中英及关于摘要七语言同步。真实安装 / 重新检测及 GUI 待验证，未构建新 EXE或发布。本节取代上方历史关闭刷新行为。

---

## FFmpeg 检测生命周期迁移补齐（2026-10-18）

- FFmpeg 检测由第三方管理窗口打开 / 关闭触发，设置窗口只提供入口；后台任务在管理窗口关闭后仍由 Manager 轮询接收。安装中关闭不另启并行检测，沿用任务完成通知。
- 每次成功检测到 FFmpeg / FFprobe 都发送就绪通知，主窗口立即重试当前失败媒体，不再等待第三方窗口关闭。保留 PDFium 就绪 / 关闭重试逻辑。
- README 中英、当前关于摘要七语言同步。cargo check --tests --locked --offline 通过；实际 WinGet 安装、手动安装后重新打开 / 关闭窗口及主界面恢复仍待 GUI 验证，未重新构建 EXE或发布。

---

## PDF 组件就绪与窗口关闭刷新修复（2026-10-18）

- 修复 PDFium 安装完成后 PDF 页签仍停留于缺组件提示：安装或检测成功通知主窗口刷新并重试失败的 PDF 预览，不要求先关闭第三方支持窗口；关闭管理窗口也触发一次重试，以覆盖手动安装。
- 重试通知保留到已有后台渲染完成后再消费，防止旧任务稍后返回缺组件错误。成功预览不重新加载；无组件或文件仍有错误时只重试一次，不持续循环。FFmpeg 原有通知处理保留。
- README 中英文与当前关于摘要七语言同步。cargo check --tests --locked --offline 通过，日志 target/pdf-component-retry-check.log；实际安装 / 关闭窗口后的 GUI 刷新仍待验证。本次未重新构建 EXE，最新 EXE 不含本修复，未发布。

---

## PDFium 只读预览 Release 构建（2026-10-18）

- 用户明确授权编译后，检查无相关程序进程，目标 EXE 独占读写通过；cargo build --release --locked --offline 成功（20.38 秒，保留既有警告）。
- 产物 target/release/unity_yaml_viewer.exe，版本 1.2.3，23301120 字节，SHA-256：93A9EC56F241F80E2ABB7A711C1171A913C318CE0BA6AF40CF067D4BF6EDA254。日志 target/pdf-preview-release-build.log。包含第三方支持管理与 PDFium 只读多页预览。
- 未启动 EXE，真实 PDFium 下载 / DLL 加载、PDF 渲染及翻页缩放等 GUI 操作仍待验证；未运行测试断言，未提交或发布。

---

# 最新接续：PDFium 只读多页预览源码（2026-10-18）

已按用户要求接入只读 PDFium 预览，暂不做编辑。实现 src/asset_viewer/pdf_preview.rs，稳定 API 动态加载、后台串行渲染、当前页纹理、页码 / 翻页 / 缩放 / 拖动 / 重载、缺组件直达管理和手动重试，详情与限制见 docs/versions/1.2.3.md。真实 DLL 和 GUI 尚未运行验证；本轮未获生成 EXE 授权，未构建、提交或发布。最新 EXE 仍是下述 SVG 背景版，不含第三方管理和 PDF 预览。下方专项交接的“PDF 尚未实现”为此前状态，以本节为准。

---
# 最新接续入口：PDF 预览与编辑（2026-10-18）

请优先阅读 [PDF 专项交接](docs/handoffs/2026-10-18-pdf-preview-editing.md)。当前版本 1.2.3，第三方支持管理源码已接入，**PDF 预览 / 编辑尚未实现，最新 EXE 也不含第三方管理窗口**。下一会话从此处继续，保留现有未提交 / 未跟踪改动；不自动构建、提交或发布。组件目录在缓存清理范围之外。下方为历史交接记录，较旧标题不代表当前状态。

---

# 当前交接：1.2.1 已正式发布（2026-10-16）

用户确认此前 60 帧节点预览构建检查通过，明确授权升级 1.2.1、重新编译并发布 GitHub。更新内容为替换 AppIcon、优化 Material 和 Shader 预览操作体验。

Release 构建成功，文件 / 产品版本 1.2.1，21479936 字节，SHA-256：9D5A27D0F5381C8A02FECC5232323229EFF9485534B266EF84A7600E5474DBF7。附件 target/release/UnityYAMLViewer-v1.2.1-windows-x64.exe；日志 target/version-1.2.1-release-build.log。已核对版本顺序、默认两版、重新打开折叠逻辑与 704 条七语言目录；测试源码编译通过，断言未执行。升级后 EXE 未启动，实际关于界面待验证。北京时间 2026-10-16 17:54:57 已发布 GitHub v1.2.1 并确认为最新正式版，非草稿 / 非预发布；附件大小与 GitHub asset.digest 核对一致。发布页 https://github.com/EkyoZZ/UnityYAMLViewer/releases/tag/v1.2.1，标签指向 d970776ff4f31d1476bbc8c16204eb352724e6fa。

# 最新本地构建：Vert / Frag 单步预览（2026-10-15）

## Vert / Frag 单步预览本地构建（2026-10-15）

- 用户明确授权编译，构建前进程及目标 EXE 独占读写检查通过；cargo build --release --locked --offline 成功（23.95 秒）。
- 本地产物 target/release/unity_yaml_viewer.exe，版本 1.2.0，21143552 字节；SHA-256：06B678024FEAE8F8472B610FF18C7CA310B9B02B07C01DF360DE891CFBD50920。
- 包含 Vert / Frag 步骤节点、中间数值 / A 预览、最终输出切换；Vert 保留原几何并以插值显示。此前输入提交规则、透明 RGB 修正、Render State 和 Windows 拖图修正均包含在内。
- 日志 target/stage-step-preview-release-build.log，保留 Spine Runtime 158 条既有警告。未启动 EXE，单步 GPU 画面 / 交互及兼容性仍待运行验证；新增测试断言未执行。仅替换本地产物，GitHub 正式附件 / 标签未变，未提交或发布本次修正。

# 最新未发布源码：Vert 步骤值预览（2026-10-15）

Vert / Frag 均可选步骤预览。Vert 截取该步数值后继续原顶点计算，经空闲 Varying 插值显示，保留原几何；整结构体 / 多返回 / 通道不足拒绝。尚未生成 EXE，实际图像待验证；此前 Frag 首版待支持 Vert 的说明为当时状态。

# 最新未发布源码：Frag 步骤值预览（2026-10-15）

Frag 源语句以可选择的步骤节点展示，按原 Shader 执行前缀预览中间标量 / 向量，可看 A 或返回最终输出；诊断绕过 Blend，不改用户文件。本轮仅直线 Frag 语句级探针，完整算术拆解 / Vert / helper 内部 / 同时缩略图未实现。未重新生成 EXE，实际图像待验证。

# 最新本地构建：输入提交、颜色与 Render State（2026-10-15）

## 输入提交、颜色与 Render State 本地构建（2026-10-15）

- 用户明确授权编译，构建前进程及目标 EXE 独占读写检查通过；cargo build --release --locked --offline 成功（23.21 秒）。
- 本地产物 target/release/unity_yaml_viewer.exe，版本 1.2.0，21108224 字节；SHA-256：F0811596752373DEA76633AE20CC3086DA6513EB7683B5934E2D92F822A79410。
- 包含此前 Windows 拖放修正、颜色控件保留透明 RGB、稳定输入标识、键盘回车 / 失焦提交、鼠标左键 release 后刷新，以及 Frag → Render State → Output；Cull Off / Back 与 Blend 可临时调节，Lighting / 深度仍只读并标出限制。
- 日志 target/material-focus-state-release-build.log，保留 Spine Runtime 158 条既有警告。未启动 EXE，实际拖放、发黑修正、连续输入 / 拖动与状态模块仍待运行验证；新增测试断言未执行。仅替换本地产物，GitHub 正式附件 / 标签未变，未提交或发布修正。

# 最新未发布源码：输入提交与 Render State（2026-10-15）

节点输入保留稳定焦点，键盘回车 / 失焦生效，拖动左键 release 后刷新；新增 Frag → Render State → Output，支持临时 Cull / Blend，光照和深度只读标明限制。尚未生成新 EXE；颜色修正、输入与状态模块均不在下方最新本地构建中。

# 最新未发布源码：透明 RGB 被颜色控件清零的修正（2026-10-15）

材质节点的 RGB 拾色器改用临时副本，确认编辑才提交 RGB，A 独立，防止 OverlayColor=(0.5,0.5,0.5,0) 在显示时变黑。未改 Shader / 用户资源 / Blend，尚未重新生成 EXE；下方最新本地 EXE 仅含拖放修正，尚无此次颜色修正。

# 最新本地构建：Windows 纹理拖放修正（2026-10-15）

## Windows 纹理拖放修正本地构建（2026-10-15）

- 用户明确授权“可以编译”，构建前进程和目标 EXE 独占读写检查通过；cargo build --release --locked --offline 成功（24.97 秒）。
- 本地产物 target/release/unity_yaml_viewer.exe，版本 1.2.0，21000704 字节；SHA-256：E1E3D1DDBB514D2E39763972D97BE3F01FFE0ABFD03CB5329F9390968788FBB4。
- 包含 Windows 主窗口客户区鼠标坐标检测及拖放期间持续刷新，解决此前依赖普通鼠标事件而可能不出现节点蓝框、误开图片页签的问题。编译成功，实际 Windows / Unity 拖放仍待用户运行验证，测试断言未执行。
- 日志 target/texture-native-drop-release-build.log，保留 Spine Runtime 158 条既有警告。本地产物已替换，GitHub v1.2.0 附件 / 标签保持不变，未提交、未推送或发布本次修正。此前“尚未生成 EXE”指当时状态。

# 最新未发布源码：Windows 纹理拖放落点修正（2026-10-15）

修复预览纹理拖图依赖普通鼠标坐标的问题，改用主 HWND 客户区实际坐标并持续刷新悬停。已发布 1.2.0 不含本次修正；尚未重新生成 EXE，实际拖放待验证。同工作区 README 精简与使用指南迁移仍未提交，须保留。

# 最新正式发布：1.2.0（2026-10-15）

## 正式发布（2026-10-15）

- 北京时间 2026-10-15 17:12:42，GitHub v1.2.0 已正式发布并确认为最新正式版，非草稿、非预发布。用户已确认测试通过并授权发布；沿用已验收构建，无重新编译。
- 标签 v1.2.0 指向 4fc87f004541d1ce9ac7a8bf81ac8268e84b4a97（基于 c831301 的发布文档提交），包含此前全部源码。附件 UnityYAMLViewer-v1.2.0-windows-x64.exe，Windows x64、版本 1.2.0、21012480 字节；本地 SHA-256 与 GitHub asset.digest 一致：037FA1057426695C5B5C5CD892DCE8DCBA1C4046E12BBF9564743CB35EC095EE。
- 发布页 https://github.com/EkyoZZ/UnityYAMLViewer/releases/tag/v1.2.0，发布说明 docs/releases/1.2.0.md；最新正式版 API、远端标签提交、附件大小与摘要均已复核。在线更新附件命名与摘要字段符合现有更新器规则。
- 本条优先于下方历史未发布 / 待验证描述。用户确认测试通过，不扩展为所有资源、显卡、DPI 和语言组合全面验证；自动测试断言仍未执行，已记录的能力限制保留。

# 1.2.0 正式发布准备（2026-10-15）

用户已确认测试通过并授权正式发布。沿用已验收的最后一次 Release EXE（21012480 字节，SHA-256 037FA1057426695C5B5C5CD892DCE8DCBA1C4046E12BBF9564743CB35EC095EE），不重新编译。发布说明见 docs/releases/1.2.0.md；正式状态待上传 / 远端核对后更新。本节优先于下方待运行验证与未发布的历史描述，具体功能限制仍保留。

# 最新构建：比例布局、连线与图标 1.2.0（2026-10-15）

本节为最新产物，优先于下方未构建 / 旧构建描述。

## 比例布局、连线与图标 Release 构建（2026-10-15）

- 用户明确授权后，目标进程与 EXE 独占读写检查通过；cargo build --release --locked --offline 成功（39.13 秒）。
- 产物 target/release/unity_yaml_viewer.exe，版本 1.2.0，21012480 字节；SHA-256：037FA1057426695C5B5C5CD892DCE8DCBA1C4046E12BBF9564743CB35EC095EE。
- 包含预览 / Inspector 比例宽度、可手动调整分隔线、自适应贝塞尔控制柄、顶部 Frag 输出端口，以及直接打包用户提供的各尺寸 PNG；只读提取最终 EXE 图标资源确认全部 13 档（16 / 20 / 24 / 32 / 40 / 48 / 64 / 72 / 80 / 96 / 128 / 192 / 256）。此前纹理拖放与缓存容错仍包含在内。
- 日志 target/responsive-icon-release-build.log，保留 Spine Runtime 158 条既有警告。未启动 EXE，窗口缩放 / 连线视觉、Explorer DPI / 缓存和拖放等实际操作仍待运行验证；测试断言未执行。未提交、未推送、未发布。

# 最新源码：直接使用用户补充的图标 PNG（2026-10-15）

build.rs 直接打包对应尺寸的 13 档 PNG，移除自动缩放 / 颜色转换；本轮比例布局、连线和图标修改仍未重新生成 EXE。

# 最新源码：图标改为两级线性采样（2026-10-15）

新增四档图标改为线性颜色空间、预乘 alpha 的两级双线性缩小；原有九档保持不变。尚未重新生成 EXE，比例布局、连线与图标变更均未进入当前 Release。

# 最新源码：图标中间尺寸（2026-10-15）

build.rs 新增由高清源生成的 72 / 80 / 96 / 192 像素图标；本轮比例布局、连线和图标修改尚未重新生成 EXE，下方 Release 不含这些变更。

# 最新源码：窗口比例布局与连线（2026-10-15）

预览 / Inspector 已按可用宽度比例调整，保留分隔线拖动；节点贝塞尔控制柄按距离计算，Frag 输出端口固定在顶部附近。本次尚未重新生成 EXE，下方 Release 不含该修改。验证状态见 docs/versions/1.2.0.md。

# 最新构建：纹理拖放与缓存尺寸容错 1.2.0（2026-10-15）

本节为最新产物，优先于下方旧构建及未构建记录。

## 纹理拖放与缓存容错 Release 构建（2026-10-15）

- 用户明确授权后，目标进程与 EXE 独占读写检查通过；cargo build --release --locked --offline 成功（39.57 秒）。
- 产物 target/release/unity_yaml_viewer.exe，版本 1.2.0，20980736 字节；SHA-256：56D6F95E3AA6195E43E8C3F4C7616B22B3EB0DEDBA632419F3193AE5D3F56097。
- 已包含单张图片拖入可见 2D 纹理 Property 临时替换，以及缓存尺寸不支持时继续直接渲染 / 零像素裁剪区域跳过该帧；未改为固定 512×512 离屏渲染。
- 日志 target/texture-drop-release-build.log，保留 Spine Runtime 158 条既有警告。未启动本次 EXE，Windows / Unity 拖放、缩放裁剪与渲染恢复仍待实际运行验证；测试仅编译、未执行断言。未提交、未推送、未发布。

# 最新源码：纹理拖放与缓存尺寸容错（2026-10-15）

已增加单图拖到 2D 纹理 Property 临时替换，以及缓存尺寸无效时跳过缓存 / 零像素帧的容错。尚未重新生成 EXE；下方 Release 不含本次修改。Windows / Unity 拖放及渲染恢复待运行验证，检查结果见 docs/versions/1.2.0.md。

# 最新构建：画布内 2D / 3D 输出模块 1.2.0（2026-10-15）

本节优先于下方未构建及旧 EXE 描述，当前产物已包含最新画布输出模块与预置 3D 模型。

## 画布输出模块与 3D 模型 Release 构建（2026-10-15）

- 用户明确授权编译后，目标进程与原 EXE 独占读写检查通过；cargo build --release --locked --offline 成功（28.70 秒）。
- 产物 target/release/unity_yaml_viewer.exe，文件 / 产品版本 1.2.0，20973568 字节；SHA-256：C6C6F85BDBAB1CF0F51946A293E202D854D60FBBE71B263E03FE884F40E87CED。
- 已包含画布内输出模块、右下角拉伸、2D 棋盘格 / 纯色、3D 球体 / 圆柱体 / 立方体及模型旋转 / 重置，以及此前全部源码修改。
- 日志 target/material-output-node-3d-release-build.log，保留 Spine Runtime 158 条既有警告。未启动本次 EXE，实际模块操作 / 三种模型 / Shader 兼容及七语言待运行验证，测试断言未执行；完整深度、复杂位移 / 透明相交、HDRI / PBR 和自定义模型导入仍有限制或未实现。
- 未提交、未推送、未发布。此前“未重新生成 EXE”描述为修改当时状态，本节为最新产物。

---

# 最新源码：画布内 2D / 3D 输出模块（2026-10-15，未重新构建）

按用户截图，输出画面已放回画布模块，删除右侧 / 下方停靠区；模块标题拖动、右下角拉伸、顶部定位输出。2D 保持棋盘格 / 纯色；3D 可选择真实球体、圆柱体、立方体，拖动旋转并重置，复用当前材质参数与纹理。

当前是受限 Shader 的正交凸网格预览，原始三角形按视深排序，不是完整深度 / HDRI / PBR 渲染。复杂顶点变形、透明相交仍有限制，自定义模型导入与圆角模型未实现。测试编译检查、git diff --check 与 647 条七语言静态核对通过；实际界面与测试断言待运行。

本节未重新生成 EXE，下方模块内输入版 EXE 不含本次输出模块与 3D 变更；未提交、未发布。

---

# 最新构建：模块内输入与独立输出 1.2.0（2026-10-15）

本节优先于下方未重新构建 / 保留阶段分组 EXE 的历史描述；当前已包含最新模块交互和视觉源码。

## 模块内输入与独立输出 Release 构建（2026-10-15）

- 用户明确授权编译后，目标进程检查及原 EXE 独占读写检查通过；cargo build --release --locked --offline 成功（25.54 秒）。
- 产物 target/release/unity_yaml_viewer.exe，文件 / 产品版本 1.2.0，20968448 字节；SHA-256：90350BA1E1848F24EB9F7089121183BEF9495FA8C6225223EE61D1C7BCC6DA7D。
- 包含当前全部源码：参考 Amplify Shader Editor 的模块内输入、标量端口对齐与每个 Property 单独重置、RGBA / XYZW 逐行、独立可调输出区、棋盘格 / 纯色背景，以及此前阶段 / 函数 / v2f 分组与预览入口修正。
- 日志 target/material-amplify-inline-release-build.log，保留 Spine Runtime 158 条既有警告；未启动此次 EXE，实际输入 / 重置 / 拖动 / 输出布局与七语言待运行验证，测试断言未执行。球体等形状仍未实现。
- 未提交、未推送、未发布；上述源码“未重新构建”及保留旧 EXE 描述为当时状态，本节为最新产物。

---

# 最新源码：模块交互参考 Amplify Shader Editor（2026-10-15，未重新构建）

用户最新指定交互方向为 Amplify Shader Editor：参数直接在模块内输入，不另设节点参数 Inspector。标量行与 Out 端口对齐，四分量逐行保留；每个 Property 新增单独重置按钮，标题拖动区域排除按钮。独立输出区仍保留，仅显示预览与背景选择。原文件属性 / YAML 功能保留，临时参数不写回文件。

测试编译检查、git diff --check 与 640 条七语言静态核对通过；实际界面与测试断言待运行验证。既有阶段分组 EXE 保持供查看版本，本次未重新编译或覆盖 Release 产物，未提交、未发布。

---

# 最新源码：Designer 风格第一轮（2026-10-15，未重新构建）

用户指定顺序已完成：先生成下方阶段分组 1.2.0 EXE，再修改视觉源码。最新 EXE 保留，SHA-256 仍应为 1DFE3CDFF4DDFA0290A154476EB1981F0747A3395757571491646EDA6F84AE18。

后续源码增加独立停靠的输出区（窄下宽右、分隔条调节、隐藏 / 恢复、棋盘格 / 纯色背景），实时画面不随画布缩放；图形输出节点改为紧凑终端。节点、分组、连线和网格收敛为 Designer 参考风格，详细说明移入菜单。球体等新预览网格和 HDRI / PBR 尚未实现；当前仍仅平面预览。普通编译检查、测试编译检查、git diff --check 与 639 条七语言静态核对通过，真实界面与测试断言待运行。

本节源码未生成新的 EXE、未提交、未推送、未发布。请先用下方编译产物查看阶段分组版本。

---

# 最新构建：阶段分组预览 1.2.0（2026-10-15）

用户先验看此版 EXE，后续 Designer 风格改造仅修改源码。本节优先于下方“未构建”描述。

## 阶段分组预览 Release 构建（2026-10-15）

- 用户明确要求先编译供查看再继续视觉改造；目标进程检查与原 EXE 独占读写检查通过，cargo build --release --locked --offline 成功（25.54 秒）。
- 产物 target/release/unity_yaml_viewer.exe，文件 / 产品版本 1.2.0，20941312 字节；SHA-256：1DFE3CDFF4DDFA0290A154476EB1981F0747A3395757571491646EDA6F84AE18。
- 包含独立预览面板、Property 节点直接编辑与逐分量端口、Vert / Frag / 辅助函数与 Vertex Input / v2f 接口分组、播放列表标题 / 扳手及当前图标资源。此 EXE 为参考 Substance Designer 视觉改造之前的版本。
- 日志 target/material-stage-groups-release-build.log；保留 Spine Runtime 158 条既有警告。未启动此次 EXE，真实界面和测试断言待验证；未提交、未推送、未发布。后续源码视觉改造不覆盖本产物。

---

# 最新源码：Vert / Frag / 函数与 v2f 接口分组（2026-10-15，未重新构建）

已增加 Vert、Frag 与各辅助函数独立大框及源码语句卡片，直接 Property 引用连接至所属函数；明确标注函数调用关系。Vertex Input 与 Varyings / v2f 分开列出字段、类型及语义，不混同模型 UV 与插值 TEXCOORD 通道；声明展示不等于 GPU 支持。支持受预算和路径限制的 include 展开、共享入口识别、组标题拖动。当前仍仅展示及临时参数预览，不编辑连线或生成 Shader。

编译检查、测试编译检查、git diff --check 与 633 条七语言静态核对通过；真实界面及新增测试断言待运行。下方 1.2.0 EXE 不含本节与前述节点 / 面板修正，未重新生成 EXE、未提交、未发布。

---

# 最新源码：Property 节点直接编辑与分量逐行显示（2026-10-15，未重新构建）

已将临时参数编辑移进独立预览面板中的 Property 节点；RGBA / XYZW 各分量逐行显示，类型 / 上下文决定默认颜色视图，可手动切换。已知 RGB / A / 分量使用显示对应端口连接；Shader 内部运算仍折叠。节点标题可拖动，增加网格、类型色条和纹理缩略图。当前仅展示与临时输入，不创建 Property、不改连线、不生成或保存 Shader。

编译和测试编译检查通过，实际界面与测试断言尚未运行。下方已有 1.2.0 EXE 不含本节及独立预览面板修正，未重新生成 EXE；未提交、未发布。

---

# 最新源码：材质 / Shader 独立预览面板（2026-10-15，未重新构建）

用户运行截图要求节点画布不要放在 Inspector。当前源码已删除 Inspector 的节点模式和 Shader 正文内画布；统一“预览”开关在独立可调宽面板显示画布，材质 Inspector 保留属性 / YAML，Shader 保留源码，自动打开设置同步接入。cargo check、测试编译检查、git diff --check 与 623 条七语言静态核对通过；实际运行待验证，测试断言未执行。

下方 1.2.0 EXE 不包含此次入口修正；未重新生成 EXE、未提交、未发布。

---

# 最新构建：1.2.0 材质与 Shader 节点预览（2026-10-15）

本节优先于下方旧版产物信息；最新正式发布仍为 1.1.9，本地 1.2.0 尚未发布。

## 1.2.0 Release 构建（2026-10-15）

- 用户明确授权编译后，目标进程检查与原 EXE 独占读写检查通过；cargo build --release --locked --offline 成功（28.83 秒）。
- 产物：target/release/unity_yaml_viewer.exe，文件 / 产品版本 1.2.0，20779008 字节；SHA-256：5B11971D64E23304F09B390B1375337A44E0557624B427E7C7262A1DC2487029。
- 包含材质 / Shader 节点输入与临时参数预览、播放列表标题间距及矢量扳手、当前工作区图标资源和此前源码。构建日志：target/material-graph-1.2.0-release-build.log；保留 Spine Runtime 158 条既有警告。
- 未启动本次 EXE，节点布局 / 输入变化 / GPU 输出与七语言仍待运行验证；测试断言未执行。已构建不代表已发布，未提交、未推送、未发布。此前未生成说明代表对应修改当时状态。

---

# 正式发布：1.1.9（2026-10-15）

本节优先于下方未发布描述。用户验收通过并自行提交推送 master 后，已发布 GitHub v1.1.9 为最新正式版（非草稿、非预发布）。标签指向 fdcc3f3a691c060ce20342c2f2fdabae1cc80ffc。附件 UnityYAMLViewer-v1.1.9-windows-x64.exe，20600832 字节；GitHub asset.digest 与本地 SHA-256 均为 4A2B07EDD772D5FC7CA0BE6801F22B1E6CDD29AE1E3A377980A2AC00D15ACEB2，未因发布重新构建。

发布页：https://github.com/EkyoZZ/UnityYAMLViewer/releases/tag/v1.1.9，最新正式版接口、标签和附件已核对。用户验收不等于所有资源 / 显卡 / DPI / 七语言全面验证，测试断言未执行，手动宽高比调整仍暂缓。详情见 docs/releases/1.1.9.md 和 docs/versions/1.1.9.md。

本轮发布后仅维护本地发布状态文档，未自动提交 / 推送这些文档；交由用户后续提交。后续构建仍需明确授权与占用检查。

---

# 最新构建：弹窗唤醒与设置换行（2026-10-15）

本节优先于下方未构建说明。用户明确授权，进程及 EXE 独占检查通过，Release 构建成功（15.30 秒）。target/release/unity_yaml_viewer.exe，文件 / 产品版本 1.1.9，20600832 字节；SHA-256：4A2B07EDD772D5FC7CA0BE6801F22B1E6CDD29AE1E3A377980A2AC00D15ACEB2。

包含弹窗重新唤醒居中及显示 / 前置聚焦请求、预览开关右列多行文案，以及此前全部修改。未启动新版，实际系统窗口层级 / 居中及七语言布局待验证，测试断言未执行；保留 Spine 479 条警告，未提交、未发布。后续构建仍需明确授权及占用检查。

---

# 最新源码：弹窗重新唤醒与设置换行（2026-10-15，未构建）

统一宿主新增明确唤醒 / 恢复聚焦时重新居中及显示、取消最小化、Focus，设置 / 关于入口唤醒已有窗口，不永久置顶；预览开关文字限制右列多行显示，保留设置末尾排序。README 中英和关于七语言摘要同步。最新 EXE 不含本节修改，后续构建需明确授权与占用检查；实际前置、居中和多语言布局待运行验证。

---

# 最新构建：音频信息、区域箭头与模式标题（2026-10-15）

本节优先于下方未构建说明。用户明确授权，进程及 EXE 独占检查通过，Release 构建成功（16.55 秒）。target/release/unity_yaml_viewer.exe，文件 / 产品版本 1.1.9，20547072 字节；SHA-256：9799D62FC0F6EA092FF36E463392C1995670BF2F4C9DCDD318533D1F4F0F0549。

已包含音频底部留白减少、音频 / 视频当前音轨码率、窗口及全屏列表箭头由媒体区域鼠标移动唤醒并一秒静止 / 移出隐藏、音频标题当前模式，以及此前全部修改。未启动新版，实际布局和播放待运行验证，测试断言未执行；保留 158 条 Spine 警告，未提交、未发布。后续构建仍需明确授权及占用检查。

---

# 最新源码：音频间距与码率（2026-10-15，未构建）

音频波形移除额外 40 点底部空白，信息加入源音频流码率 kb/s（缺失为未知），普通音频及列表共用。README 中英、关于摘要和七语言标签同步；视频当前音轨信息也加源码率，切换音轨同步；窗口 / 全屏箭头仅由媒体画布内鼠标移动唤醒，一秒静止或移出隐藏，不改变列表状态。音频列表当前文件名和大小后显示当前播放模式，侧栏收起也可见。实际显示待运行验证。下方最新 EXE 不含此修订，后续构建需明确授权与占用检查。

---

# 最新构建：去掉非全屏列表线框（2026-10-15）

本节优先于下方未构建说明。用户明确授权，进程及 EXE 独占检查通过，Release 构建成功（16.24 秒）。target/release/unity_yaml_viewer.exe，版本 1.1.9，20517376 字节；SHA-256：20535BAEB41C31C603F3536D24C8E3B34197E898DD571927F7E4E99ED10DC619。

已包含线框撤回及此前全部源码修订。用户讨论的手动宽高比调整已明确暂缓，不属于已实现功能。未启动新产物，实际界面待验证，测试断言未执行；保留 Spine 479 条警告，未提交、未发布。后续构建仍需明确授权及重新检查占用。

---

# 最新源码：去掉非全屏列表线框（2026-10-15，未构建）

用户验证后撤回非全屏四边线框，源码已删除描边，保留布局及调宽，不恢复额外竖线。下方最新 EXE 仍包含线框；本轮未重新生成 EXE，后续构建需明确授权及占用检查。版本记录与 README 中英同步，实际显示待运行验证。

---

# 最新构建：普通列表四边框与紧凑秒数（2026-10-15）

本节优先于下方未构建说明。用户明确授权后，进程及 EXE 独占检查通过，Release 构建成功（15.49 秒）。target/release/unity_yaml_viewer.exe，文件 / 产品版本 1.1.9，20518912 字节；SHA-256：8C5E4FA5CDAB2EB6A143A7A2EECD9CAFD1ED1BF69F732971255FD4CBAB45D067。

包含普通列表四边线框、60×24 点秒数输入框及输入 / s / 按钮 2 点紧凑间距，以及前面所有源码修订。未启动此次产物，实际布局和播放行为待验证，测试断言未执行；保留 158 条 Spine 警告，未提交、未发布。后续构建仍需明确授权和重新检查占用。

---

# 最新构建：箭头、秒数与全屏浮层（2026-10-15）

用户明确授权，进程及 EXE 独占检查通过，Release 构建成功（15.15 秒）。产物 target/release/unity_yaml_viewer.exe，版本 1.1.9，20517376 字节；SHA-256：336D8BDD29E554D8C62035CE817215EE56B4687F0F2CD3734393F1E7110EFF22。包含下方此前未构建的 SVG 靠边箭头、整数秒、最小输入尺寸、滚动条靠右、全屏透明 / 圆角 / 自动隐藏 / 拖宽贴右 / 去额外竖线。未启动验证，测试断言未执行，未发布。

随后用户澄清线框针对非全屏列表，本轮补普通列表四边细框；另按截图将秒数输入框缩为 60×24 点，将输入 / s / 按钮并入同一紧凑横向组（2 点间距），避免按钮挤出。以上追加不在上述 EXE 中，后续构建需新的明确授权及占用检查。

---

# 最新源码补充：列表箭头靠边与 SVG（2026-10-15，未重新构建）

收起箭头改为贴媒体区域最右边缘、垂直居中，不跟随实际图像边缘；文字箭头换为居中 18×18 SVG 左右折线，仍只悬浮、不占视频宽度。全屏半透明列表同时增加 1 点低对比主题细边框；两行时间输入框最新改为显式 120×24 点最小尺寸，避免仅期望宽度被压缩；输入格式最终改为非负整数秒，固定单位 s，快捷取秒、重置为 0，旧分:秒设置读取时迁移成秒。创建与播放滚动区关闭横向自动收缩，滚动条固定右内边缘。全屏背板最新为 45% 不透明度、左侧 30 点圆角右侧直角；箭头 / 列表共用 1 秒隐藏计时，活动恢复，编辑 / 拖动保持可见；关闭浮层自动约束，拖宽右侧固定贴边；全屏左侧额外调宽分隔线不再绘制，拖动热区与外框描边保留。版本记录和 README 中英同步；实际显示待运行验证。下方最新 EXE 不含此修订，后续构建须明确授权及占用检查。

---

# 最新构建：播放列表布局与全屏浮层（2026-10-15）

本节优先于下方尚未重编译说明。用户明确授权，进程及 EXE 独占检查通过，cargo build --release --locked --offline 成功（17.18 秒）。target/release/unity_yaml_viewer.exe，文件 / 产品版本 1.1.9，20535808 字节；SHA-256：8ACB680D3A0A893EAE9D5891225E8204B1C2ACA2EA625D6BEF90150C1010DF98。

已包含所有截至本节的侧栏、保存按钮、箭头 / 边距、跳过片头片尾快捷设置 / 加宽 / 重置、全屏半透明居中浮层及对称调高、最大窗口宽度三分之一限制。未启动产物，实际界面和媒体待运行验证，测试断言未执行；保留 158 条 Spine 警告，未提交、未发布。后续构建仍需明确授权与占用检查。

---

# 最新源码补充：播放列表布局修订（2026-10-15，尚未重编译 EXE）

优先于下方构建范围描述。最新还将全屏列表改为整体半透明浮层（82% 不透明度），覆盖在完整视频画布上，不挤占视频宽度；窗口布局规则保留；全屏浮层默认半屏高、居中，上下边缘可对称调高并记忆，所有列表面板最大宽度统一为窗口宽度三分之一（最小目标 220 点，小窗口受上限约束）。用户运行截图后要求侧栏仅占视频画面，不挤占文件信息与底部时间轴；创建保存按钮底部居中并放大为 128×36；收起箭头仅覆盖视频，不占适应窗口宽度；侧栏内容左侧加 2 点内边距。后续还将“剧集模式”更名为“跳过片头片尾”，时间框后加片头 / 片尾按钮，分别捕获当前位置和总时长减当前位置，向下取整到秒；各列表独立保存；复选框后新增重置（同时将两项设为 0:00，不改开关）；两行时间输入框后续从 70 加宽到 100 点，普通 cargo check 与差异检查通过。源码已修改，README 中英、关于七语言和 1.1.9 版本记录同步。cargo check --locked --offline --tests、差异检查及七语言最新 596 条 / 40 模板通过。实际显示仍待运行验证，未生成包含修订的 EXE；后续构建须新的明确授权及占用检查。

---

# 最新构建：1.1.9 播放列表与 Next（2026-10-15）

本节优先于下方未生成 EXE / 旧产物说明。用户再次授权后，进程与 EXE 独占检查通过，cargo build --release --locked --offline 成功（16.70 秒）。产物 target/release/unity_yaml_viewer.exe，文件 / 产品版本 1.1.9，20519936 字节；SHA-256：E32F759FD077F6A1E5EC8A65F486B3CE91B78A8F357CD53241A562F2560153D2。

包含本轮播放列表及矢量 Next，以及前轮未构建的最近记录宽度、设置缓存布局与音量数字移除。单曲循环手动 Next 按顺序切下一曲，仍保持单曲循环；末项暂停。此前发现占用的一次检查停止后没有构建，本次重新检查通过才编译。

未启动新版，测试断言未执行，创建 / 覆盖 / 续播 / 模式 / 片头片尾 / 最后一集 / 窗口及全屏布局与七语言待运行验证；保留 158 条 Spine 警告。未提交、未发布。构建日志 target/playlist-release-build.log，详细记录见 docs/versions/1.1.9.md。后续生成 EXE 仍须明确授权及重新检查占用。

---

# 当前交接补充：1.1.9 播放列表源码（2026-10-15）

本节优先于下方“下一步创建播放列表”旧状态。用户已确认讨论方案并授权实现，当前源码已接入播放列表，版本仍为 1.1.9；没有生成 EXE 的授权，本轮只做 cargo check 与测试编译检查。

- 起始 HEAD 为 e145b8c，工作区原本干净；下方 862bf1d / 尚未提交说明已经过时。本轮源码与文档修改尚未提交，不自动提交或发布。
- 新增 src/playlist.rs，标准本地 M3U8 / M3U、侧栏创建（全部同类 / 前缀）、候选名称及覆盖保护、单页签 / 列表最近记录、独立播放器和进度。视频编号网格或名称单列，音频名称单列；窗口 / 全屏悬浮箭头、动画、边界调宽与滚动。
- 音频顺序 / 随机 / 单曲循环；每份列表独立剧集模式及分:秒片头片尾，最后一集暂停并显示中央确定提示。进度与设置分开存，十秒及退出等事件后台保存；清理进度不删列表文档 / 设置。
- 后续修订：列表控制栏的停止替换为圆角三角 + 竖条 SVG Next，窗口 / 全屏共用；手动在单曲循环中也切下一项，随机沿用随机队列。测试编译、差异检查及目录 589 条 / 40 模板通过，未生成 EXE，实际运行待验证。
- 用户特别确认：音乐始终竖向名称列表；电影合集前缀（如宫崎骏_）可移除显示前缀，列表标题不加“播放列表”或第几项；列表内切换不添加单个媒体最近记录，也不复用普通同路径播放器。
- 实现与限制见 docs/versions/1.1.9.md 本轮播放列表节；仍需真实媒体、窗口 / 全屏、七语言与混合资源运行验证。新增测试仅编译，未执行断言。cargo check --locked --offline / --tests 与 git diff --check 通过；七语言目录 587 条 / 40 个模板校验通过，保留 Spine 158 条既有警告及增量缓存复制提示。
- 未运行程序、未生成本轮 EXE、未提交、未发布；现有 20197888 字节 Release 仍为旧产物，不含播放列表及前次三项最终修订。后续构建须明确授权并重新检查进程 / 文件占用。

---

# 当前交接：1.1.9 界面与媒体体验，下一步创建播放列表（2026-10-15）

本节是新对话的当前入口，优先于下方历史交接。工程路径为 `C:\Work\Git\UnityYAMLViewer`。先阅读 `AGENTS.md`、本节和 `docs/versions/1.1.9.md`，不要沿用历史正文中的旧路径、旧版本或旧需求状态。

## 当前代码与 Git 状态

- Cargo.toml 当前版本为 **1.1.9**；本次未发布。下一阶段没有自动升级版本号的授权，版本决策另行处理。
- 交接时分支为 `master`，HEAD 为 `862bf1d docs: record v1.1.8 official release`；1.1.9 修改仍在工作区 / 暂存区，用户准备自行提交，尚不能认为提交已经完成。新对话必须重新检查 `git status` 和 HEAD，不重置、覆盖或自动提交用户修改。
- 最新源码与暂存区不完全一致，包含后续布局修正；交接时 `.codex-check-output.log`、`.codex-test-check-output.log` 为 `AD`（曾暂存、工作区已删除）。用户提交前需同步最终修改和日志删除，避免将临时检查日志提交。交接文档本身也需纳入用户此次提交。

## 本轮最终实现与用户偏好

- 查找栏使用矢量放大镜 / 清除图标，支持收起与窄窗口换行；收起时显示拖入文件提示及“格式支持”。最近记录可单项删除 / 清空，删除图标为矢量减号，右侧同列对齐；最新源码同步菜单内容宽度，修复删除长名称后框体仍过宽的问题。
- “格式支持”列出实际支持范围；该窗口与设置“文件关联”共用默认程序弹窗。后台查询 Windows 真实默认程序；每项复制后缀并打开系统默认应用总页，用户粘贴搜索后确认。**不自动注册程序，不直接改写关联，不宣称已定位到特定后缀。** `.skel.bytes` / `.json.txt` 按最终 `.bytes` / `.txt` 处理，`.json` / `.ts` 的用途冲突已说明。
- HTTP / HTTPS 文件直链下载后打开，最大 1 GiB、总超时五分钟；网页解析、认证、流媒体及边下载边播放未实现。网络缓存文件不进入最近文件 / 恢复页签，也不保存播放位置。
- **音视频打开就播放，没有自动播放开关。** 用户明确取消了开关方案，不应重新添加。打开已有媒体页签会继续播放；普通页签切换暂停，不自动恢复。音轨标题 / handler_name 回退及常见语言的七语言显示保留，未知标记不推测实际语音。
- 关闭媒体页签、切换页签、正常退出时保存播放位置，下次打开恢复并播放；最多 500 条、序列化文件最多 2 MiB，淘汰最久未更新记录。按路径、大小及修改时间确认文件身份；文件移动 / 改名不跟踪，内容修改、已播完或无效位置从零开始。无定时持久化，崩溃 / 强制退出不保证最后进度。视频无帧索引时近似定位，索引完成后校正，不保证任意资源的精确帧级续播。
- 软件缓存显示占用及“查看 / 清理”；**不显示两段固定说明，容量标签为 B / KB / MB / GB，保留每级 1024 的换算。** 查看直接打开文件管理器，旧缓存另提供对应目录入口。清理播放记录、可重建索引和未使用下载，保留设置、最近文件、页签恢复、未知文件、正在使用的文件及待安装更新 / 更新失败备份；不跟随目录链接，不删除用户工程、媒体原文件或 FFmpeg。
- 设置末段顺序固定为：**文件关联 → 软件缓存 → 最近打开记录 → 单个文件缓存撤销步骤 → 检查更新**。以后新增设置必须插在固定最后两项之前，两项相邻且检查更新始终最后。
- 统一应用弹窗新开 / 重开时，以完整外框（含标题栏）中心对齐主窗口外框中心；初始高度稳定后可手动移动。嵌套窗口仍以主窗口为基准，考虑不同 DPI 和副屏负坐标。系统文件选择器 / 系统消息框 / Windows 设置页面仍由系统管理位置。
- **音量弹窗只保留竖直滑条，不显示百分比数字，也不预留数字区域；按钮提示只显示音量名称。** 保留拖动、方向键微调、静音 / 恢复及音量记忆。
- 其他本轮改动包括输入框垂直居中、页签完整路径提示、350 点页签中间截断、浅色音频深灰峰值拖尾线，以及全屏按钮框体。全屏主题保留原行为，用户明确不希望强制深色。

## 最新产物与验证边界

- 已核对本地 `target/release/unity_yaml_viewer.exe`：文件 / 产品版本 1.1.9，**20197888 字节**；SHA-256：`29FEDA0530E30120A6AD99B0E19A56BB9F954E1464CEA85DC3AF8C453CA8A669`。
- 该 EXE 是用户明确授权且进程 / 独占检查通过后生成的 Release，包含默认程序、自动续播、缓存管理和弹窗居中等功能。
- **该 EXE 尚不包含最后三项源码修订：** 最近记录删除后的框体宽度同步；文件关联 / 软件缓存移到最近记录上方、缓存固定说明移除与 KB / MB / GB 标签；音量数字移除。不要将最新源码等同于已构建产物。
- `cargo check --locked --offline` / `cargo check --locked --offline --tests`、七语言目录生成器及 `git diff --check` 已通过。目录最近核对 524 条文案、40 个格式模板；保留 Spine Runtime 158 条既有警告及增量缓存硬链接失败后的复制提示。
- 新增 Rust 测试仅编译，**未执行断言**。用户提供了程序运行截图，可确认看到部分界面；不等同于续播、清理、混合 DPI、所有资源或七语言全面验证。具体待验证事项见当前版本记录。
- 本轮未发布，未打标签。后续生成可执行程序须再次遵守用户的构建授权与占用检查约定；此前构建授权不视为下一阶段持续授权。没有明确授权时使用 `cargo check`，不要执行 `cargo build/run/install` 或会生成测试可执行程序的测试命令。

## 下一步：创建播放列表

用户明确希望新对话继续做“创建播放列表”；本轮**未实现**播放列表，不要写成已有功能。

当前版本记录已有以下待实现需求，作为后续讨论的依据；首批范围和 UI 尚需在新对话确认：

1. 按目录生成音频、视频全部及剧集播放列表；保存列表文件，将列表文件加入最近打开。
2. 列表内切换媒体不受已有同文件普通页签影响，不把列表中的单个媒体写入最近打开。
3. 音频顺序 / 随机 / 单曲循环。
4. 视频剧集支持片头 / 片尾时间设置，最后一集结束后暂停并提示。

建议先讨论并绘制创建入口、列表面板和保存流程，再落地首批创建 / 保存 / 打开 / 切换；这只是下一阶段的实现建议，不能视为已批准的 UI 或文件格式。需要明确：

- 列表文件格式 / 后缀、用户保存位置、相对路径策略、目录是否递归、自然排序和缺失文件处理。
- 剧集如何分组与排序，避免未经确认用文件名推断错误剧集；是否允许预览 / 手动调整条目。
- 列表“继续播放”保存的是当前条目与位置，还是沿用独立文件记录；自动切到下一项是否从零开始，以及片头 / 片尾与续播的优先级。
- 音频模式、剧集设置是首批同时做，还是分阶段。新对话不要把未完成部分记录成已完成。
- **用户保存的播放列表属于用户文档，不能当作可删除缓存。** 清理缓存可以清掉播放进度，但不应删掉列表文件；列表保存建议提供用户选定位置，不直接把列表塞进会被清理的目录。

## 代码入口及接入注意点

| 文件 | 当前职责 / 下一步注意点 |
| --- | --- |
| `src/main.rs` | `open_file_with_directory_tracking` 按路径复用已有页签，随后调用 `request_media_playback`；`activate_tab` 暂停全部媒体；`remember_recent_file` 记录当前路径。列表打开 / 列表内选项需要独立分发，避免走普通文件的路径去重和最近记录逻辑。 |
| `src/asset_viewer.rs` | `Assets.media` 是按文件路径存储的 `HashMap<PathBuf, Preview>`。现有同路径播放器复用不能直接满足“列表不受普通同文件页签影响”，需明确列表会话 / 播放器所有权。 |
| `src/media_preview.rs` | FFmpeg 解码、播放时钟、暂停 / 停止 / 跳转、音量、音轨、帧缓存。`Preview::new` 恢复位置并申请自动播放，`deactivate` 保存位置，`Drop` 再保存；完成、暂停、停止和解码错误需要区分，下一首只能响应一次真实播放完成事件。 |
| `src/media_history.rs` | 播放位置与文件身份记录、500 条 / 2 MiB 限制、原子替换及清空；不要把列表文档混入此可清理数据。 |
| `src/recent_files.rs` | 路径去重、10～50 条上限、持久化与删除。未来应该记录列表路径，而不是列表切换产生的单个媒体路径。 |
| `src/remote_file.rs`、`src/app_cache.rs` | 新下载 / 更新缓存、旧目录兼容、占用统计与安全清理；清理只限明确的可丢弃目录，并保护正在使用文件。磁盘缓存写入和清理通过 `mutation_guard` 串行协调。 |
| `src/native_window.rs` | 应用弹窗统一宿主与首次居中定位；新创建列表窗口应复用。 |
| `src/translations.tsv`、`scripts/generate_localized_formats.py` | 七语言文案和格式化模板生成；运行时还容许空行，生成器要求每行七个非空字段，新增文案需完整同步。 |

推荐回归重点：列表重新打开与最近记录、同媒体已开普通页签时的列表播放、下一项只推进一次、暂停 / 停止 / 错误不误推进、快速连续切换取消旧解码任务、最后一项暂停、排序 / 相对路径 / 中文空格路径、清理不删列表。测试执行或新 EXE 构建仍须先获得符合 AGENTS.md 的明确授权。

## 新对话建议首条消息

> 请先阅读 C:\Work\Git\UnityYAMLViewer\AGENTS.md、HANDOFF.md 顶部当前交接和 docs/versions/1.1.9.md，核对 Git 工作区及源码 / EXE 差异。接下来做“创建播放列表”：先结合已记录的待实现需求讨论首批范围与 UI 布局，再实现。不要恢复自动播放开关，不要删除用户保存的列表，不要擅自生成可执行程序或升级版本号。

---

以下为历史交接与构建记录，按记录时间理解；当前状态以顶部交接及当前版本记录为准。

## 最新产物补充（2026-10-15）

- 当前版本为 1.1.9；以下旧交接正文属于早期 1.1.1 历史，不代表当前版本或最新产物。
- 用户授权且进程 / EXE 独占检查通过后，cargo build --release --locked --offline 成功。最新产物：C:\Work\Git\UnityYAMLViewer\target\release\unity_yaml_viewer.exe；20197888 字节，文件 / 产品版本 1.1.9 / 1.1.9。
- SHA-256：29FEDA0530E30120A6AD99B0E19A56BB9F954E1464CEA85DC3AF8C453CA8A669。
- 包含矢量减号、格式支持、默认程序引导、打开自动续播、受限播放记录、缓存管理、主窗口相对居中弹窗；完整范围与限制见 docs/versions/1.1.9.md。
- 编译及测试编译检查通过，测试断言未执行；未启动应用，实际界面 / 系统跳转 / 续播 / 清理 / 居中待验证，未发布。

# 正式发布：1.1.8（2026-10-14）

- 2026-10-14 18:36（北京时间）：用户确认已合并 master 并授权正式发布。GitHub v1.1.8 已发布为最新正式版（非草稿、非预发布），源标签指向 master 的 3188e4f80f0e790e00685c21c420c1d33e1c5471；沿用已核对的最新 Release 构建，不因发布重新生成 EXE。附件 UnityYAMLViewer-v1.1.8-windows-x64.exe，Windows x64 PE、文件 / 产品版本 1.1.8，19743232 字节；本地 SHA-256 与 GitHub asset.digest 均为 A0691B6D5ABCF13E521CC4C2DC7B78614ADD9341747BB89AE6221089C89EE361。发布页 https://github.com/EkyoZZ/UnityYAMLViewer/releases/tag/v1.1.8，最新正式版 API 与标签已复核。6 项粒子和 1 项 Prefab 源导航回归通过；此前粒子 Shader 回归及编译检查通过，部分真实资源有用户确认，未声称全部显卡 / 资源 / 七语言全面验证。发布说明见 docs/releases/1.1.8.md。

本节优先于下方未发布描述。当前分支 master，源代码已由用户提交并同步远程；本轮只维护发布文档。后续构建仍需明确授权及占用检查，复杂粒子、UI Canvas / 3D 等限制继续保留。

---

# 最新构建：1.1.8 灯塔粒子与 Prefab 打开（2026-10-14）

- 2026-10-14 用户关闭占用程序并再次明确授权后，进程 / EXE 独占检查通过。6 项粒子回归（含真实灯塔预热与继续播放 0.25 秒后的 Burst）及 1 项多实例 Prefab 源导航映射回归通过。首次灯塔断言错误地要求预热结束瞬间已有至少四个系统存活；真实两个 Burst 每周期 0.2 秒触发，已按该时间点修正验证，不改变实际发射计划。Release 构建前再次确认无占用，cargo build --release --offline --locked 成功（24.00 秒）。产物 target/release/unity_yaml_viewer.exe，版本 1.1.8，19743232 字节，SHA-256：A0691B6D5ABCF13E521CC4C2DC7B78614ADD9341747BB89AE6221089C89EE361。包含 Prefab 根节点打开源资源、有限预热与缓存重播、Billboard 独立宽高、ConeVolume 和粒子 straight RGBA 修复及此前累计修改。保留 Spine 158 条既有警告，未启动本次 EXE；实际灯塔效果、源页签打开 / 目标、排序 / 重播和七语言界面仍待运行验证，未发布。日志 target/lighthouse-particle-tests.log、target/prefab-open-tests.log、target/lighthouse-build.log。

本节优先于下方未构建和新断言未执行描述。下一步验证 Level_102 灯塔，鼠标移回画面继续播放；源 Prefab 打开不携带场景覆盖。后续构建仍需明确授权与占用检查。

---

# 最新源码：Prefab 打开与灯塔粒子（2026-10-14）

- 2026-10-14 Prefab 源资源入口与灯塔粒子阻塞修复：展开数据记录每个实例根节点的实际源 GUID，保留嵌套实例与 stripped 别名映射；Inspector 标题旁新增打开入口，独立打开源 Prefab / 模型资源，不写入或复制场景实例覆盖，源文件不可用时禁用。灯塔六个粒子系统均开启 prewarm，此前拒绝该配置导致没有粒子绘制。现支持循环系统预热一个周期（最多 60 秒、估算 2,000,000 particle-steps），后台初始化后缓存粒子 / 时间 / RNG / 发射累计状态，重播直接恢复缓存。Billboard 的 size3D 读取 X/Y 独立宽高，Z 厚度不使用；新增静态 ConeVolume 体积分布。粒子顶点保留 straight RGBA，由原 Shader 处理 Alpha / 混合，修正 One 混合中重复预乘。Velocity 等未支持模块仍提供提示，鼠标离开画面 / 离焦冻结规则保留。新增实例源导航映射、预热恢复和真实灯塔系统回归代码；cargo check --offline --locked --tests 通过，新增测试断言未执行，源资源导航、灯塔实际画面 / 排序 / 重播及七语言界面待验证。未生成本轮 EXE，现有基础粒子构建不含修复，未发布。

本节优先于下方记录。编译须明确授权并检查占用；下一步验证 Level_102 灯塔及独立打开源 Prefab。场景覆盖不复制到源资源。

---

# 最新构建：1.1.8 基础粒子实时预览（2026-10-14）

- 2026-10-14 用户明确授权后检查程序进程及目标 EXE 独占访问均通过，粒子模拟 / Shader / 属性回归共 7 项通过（包含真实 newitem Prefab 与材质 Shader）。受限环境首次真实 Include 路径检查拒绝访问，经正常权限重试全部通过；日志 target/particle-tests.log、target/particle-shader-tests.log。构建前重新检查主程序无占用，cargo build --release --offline --locked 成功（21.21 秒）。产物 target/release/unity_yaml_viewer.exe，文件 / 产品版本均为 1.1.8，19671040 字节，SHA-256：2BD63219E4918F8A644663755FFE6B2226FEEAC75429634D2910706962F7615E。包含场景 / Prefab 基础粒子播放、暂停 / 重播、Renderer GPU 材质及此前 Spine / Tilemap / 模型 / 空 Mesh 累计修改。保留 Spine 158 条既有警告。未启动本次 EXE；实际显卡编译、粒子画面、场景 / Prefab、暂停 / 重播 / 冻结、变换 / 排序与七语言界面待运行验证，复杂模块与 UI Canvas / 3D 限制仍保留，未发布。

本节优先于下方未构建 / 测试断言未执行描述。下一步在 board_item_newitem_effect.prefab 等资源及场景内检查粒子画面与控制，按实际诊断扩展尚未支持模块。后续构建仍须明确授权并检查占用；LineRenderer / TrailRenderer / Terrain 仍暂缓。

---

# 最新源码：场景与 Prefab 基础粒子播放（2026-10-14）

- 2026-10-14 场景 / Prefab 基础粒子实时预览：两者复用现有二维场景 GPU 路径，不新增独立粒子窗口。CPU 按固定 1/60 秒步进模拟，ParticleSystemRenderer 首材质执行既有限定 Built-in Shader，绑定真实主纹理、UV0、颜色、时间和每帧 Billboard 三角网格；材质 / 纹理缓存复用。提供播放 / 暂停 / 重播，共用预览时间用于 Shader _Time；重播恢复固定随机种子，遵循此前离焦 / 鼠标离开画面冻结规则。支持 duration / looping / 常量 startDelay、simulationSpeed 0..2、playOnAwake、持续 rateOverTime 和 Burst（数量 / 重复 / 概率）、初始寿命 / 速度 / 大小 / Z 旋转 / 颜色、MinMaxCurve 常量 / 曲线 / 双曲线 / 双常量及颜色 / 渐变；生命周期大小、颜色与 Z 旋转，曲线复用已有加权采样，旋转积分为 16 段数值近似。支持不启用 Shape，以及静态完整 Sphere / Cone 基底 / Box / Circle / Rectangle 的位置、旋转、缩放和半径厚度；只接入 View Billboard，静态父节点变换下采用既有层级矩阵，尚未播放发射器 Transform 动画，Local-only / Custom 缩放或空间、3D 初始大小 / 旋转等拒绝。默认重力取 -9.81，未加载项目 Physics 全局设置；速率曲线按步长中点积分，预览随机分布不保证与 Unity 相同。prewarm / ring buffer、部分 / 动态 Shape arc、Mesh / Stretch 等 Renderer、Custom Vertex Streams / TEXCOORD1/2 实值、UV 动画、Velocity / Force / Noise / Collision / SubEmitter / Trail 等模块未还原；启用未支持模块提供逐模块提示，仍允许其余基础行为，不能称为完整粒子还原。UI Canvas 与 3D 预览明确提示尚未接入；粒子逐粒子画面拾取未实现。未支持 / 缺失的材质 Shader 报告诊断，不能显示粒子真实效果。每场景最多 128 个系统、每系统最多 4096 粒子、每帧最多 65536 个可见粒子，生命周期预览最多 120 秒，duration 支持 0.001..3600 秒；超限或不支持行为明确提示，估计发射范围用于初始适应窗口，实际最大范围可能不同。新增 Burst 嵌套曲线不误拆、寿命 / 持续发射 / playOnAwake、确定性重播、原始几何 / Alpha 预乘和真实 newitem Prefab 初始 Burst 回归代码。cargo check --offline --locked --tests 通过（target/particle-check.log）；测试断言未执行，实际 GPU 粒子画面、材质、场景与单独 Prefab、暂停 / 重播 / 冻结、层级变换 / 排序和七语言界面待运行验证。源码仍为 1.1.8，未生成本轮 EXE、未发布。

- 本轮粒子 Shader 兼容补充：真实 newitem 材质为 PFW/UI Particles/Alpha Blended。二维世界粒子路径只移除未启用 UNITY_UI_CLIP_RECT 分支及其声明，保留原颜色 / 2 倍 Tint / AlphaScale / BSC 公式；启用裁剪关键字或嵌套裁剪条件明确拒绝，不声称支持 Canvas 遮罩。UnityUI.cginc 作为已知引擎引用保留至粒子专用预处理，非粒子路径仍拒绝未支持指令。当前无场景深度的世界预览把 unity_GUIZTestMode 设为 Always，ColorMask 按实际参数仅接受 RGB / RGBA。材质缓存区分粒子、Spine 和普通网格的编译模式。新增未启用裁剪 / 实际参数 / 启用关键字拒绝及真实粒子 Shader 回归代码；仅通过编译检查，未执行断言和实际显卡编译。

本节优先于下方构建记录。用户确认上一 Spine 构建已可用，随后要求粒子接入，并指定场景 / Prefab 共用实时预览和暂停 / 重播。现有 EXE 为下方 Spine GPU 构建，不含本轮粒子源码。下一步经明确授权并检查占用后构建，核对 board_item_newitem_effect.prefab 等真实资源及场景中嵌套粒子；复杂模块按实际反馈扩展，不把未支持事项写成完成。LineRenderer / TrailRenderer / Terrain 仍暂缓。

---

# 最新构建：1.1.8 场景与独立 Spine GPU Shader（2026-10-14）

- 2026-10-14 用户明确授权后，检查无 unity_yaml_viewer 进程且目标 EXE 独占访问通过，cargo build --release --offline --locked 成功（31.01 秒）。产物 target/release/unity_yaml_viewer.exe，文件 / 产品版本均为 1.1.8，19536896 字节，SHA-256：2FD4D52D93018779F268E88A6C4115E6DF4D27A01785228CFD3C49748F2D8A90。包含场景与独立 Spine 原始几何 / 图集 / 材质的受限 GPU Shader 接入、场景材质覆盖与初始皮肤传递、独立动画几何更新、有效空 Mesh 跳过，以及此前 Tilemap 材质、PF3D2 半透明模型与 FBX 轴向 / 缩放累计修复。编译检查、七语言与差异检查通过；保留 Spine 158 条既有警告，新增测试断言未执行。未启动本次 EXE，实际显卡 Shader 编译、Level_101 船屋夜景调色 / 透明边缘、多页材质、独立动画 / 皮肤切换、场景入口覆盖传递、控件层级、空 Mesh 提示和七语言界面仍待运行验证，未发布。

本节优先于下方未构建描述。下一步核对场景船屋调色与从场景进入独立 Spine 的材质、初始皮肤、动画、透明边缘及控件。特殊混合 / 双色染色、缺失映射或不支持 Shader 保留回退；LineRenderer / TrailRenderer / Terrain 仍暂缓。后续构建仍需明确授权并重新检查占用。

---

# 最新源码：场景与独立 Spine GPU Shader（2026-10-14）

- 2026-10-14 Spine GPU Shader 接入：场景 Spine 3.8 setup pose 保留运行时裁剪后的原始附件顶点 / UV / 索引、颜色及槽顺序，按 AtlasAsset 材质的 _MainTex 引用唯一匹配图集页与材质槽，并使用同 GameObject MeshRenderer 的材质覆盖。按原有场景变换 / 初始翻转 / 排序提交 GPU 绘制；保留 CPU 烘焙用于回退、边界与拾取，不把烘焙图再乘材质颜色冒充原始 Shader。独立 Spine 预览复用材质加载，动画每帧更新原始几何；从场景入口携带 Renderer 材质与初始皮肤，SkeletonDataAsset 直接打开使用 AtlasAsset 默认材质，原始骨骼文件仅在同目录索引能唯一找到配套 SkeletonDataAsset 时取得材质上下文，否则仍普通预览。材质 / 图集缓存复用，原始图集像素与 UV 保持原方向及源 Alpha 编码；One 混合的顶点 RGB 按 Alpha 预乘。船屋 Spine/Skeleton 的单颜色 Pass 按原公式编译，仅省略明确标记 LightMode=ShadowCaster 的 Pass；其他多颜色 Pass 仍拒绝，实际用到的 shader_feature 条件变体仍不支持，仅删除没有被代码引用的声明。特殊混合 / 双色染色、图集材质映射缺失、槽或 Shader 不支持时保留整对象普通回退及提示。场景仍静态姿态，独立动画继续使用已有 Spine Runtime；UI Spine / 3D 模式、阴影 / Stencil / 全局昼夜脚本未接入。GPU 几何上限每骨骼一百万顶点，图集 GPU 计入 2 GiB 源纹理预算；原 CPU 缓存和几何仍有额外占用。新增原始网格 / 图集像素 / 材质颜色绑定及颜色 Pass / 变体拒绝回归代码和真实船屋 Shader 检查代码；cargo check --offline --locked --tests 通过（target/spine-gpu-check.log），本轮测试断言未执行，实际 GL Shader 编译、船屋调色、透明边缘、多页材质、动画 / 皮肤切换、覆盖传递、控件层级、七语言界面仍待运行验证。未生成本轮 EXE，现有 Tilemap 修复构建不含 Spine GPU 和有效空 Mesh 修改，未发布。

本节优先于下方构建记录。有效空 Mesh 修改一并待构建。生成 EXE 须明确授权并检查占用；下一步核对 Level_101 船屋调色和从场景进入独立 Spine 的材质 / 皮肤及动画显示。LineRenderer / TrailRenderer / Terrain 仍按用户要求暂缓。

---

# 最新源码：有效空 Mesh（2026-10-14）

- 2026-10-14 有效空 Mesh 不再误报缺失 / 超预算：核对 Level_101.unity 的 MeshFilter 461402410 / 1148902295 / 1996789715，引用 Mesh 1939818100 / 1214895597 / 787006432，均为零顶点、零顶点数据、空顶点 / 索引缓冲、零索引数。空网格正常不绘制；非零缓冲或索引与零顶点矛盾仍报错，超一百万顶点单独报告预算错误。静态场景跳过确认的本地空 Mesh，模型烘焙也处理空几何，避免计算无效边界。独立 Mesh 保留 Inspector，不把 Hierarchy 的未关联分组等同资源缺失。新增空网格 / 矛盾数据 / 超预算回归代码；本轮仅编译检查，未执行测试断言，实际界面待验证，未生成本轮 EXE、未发布。

本节优先于下方构建记录，现有 EXE 尚不含本修复。后续构建须明确授权并检查占用。

---

# 最新构建：1.1.8 Tilemap 材质（2026-10-14）

- 2026-10-14 用户明确授权后，重新检查无 unity_yaml_viewer 进程且目标 EXE 独占访问通过，cargo build --release --offline --locked 成功（18.95 秒）。产物 target/release/unity_yaml_viewer.exe，文件 / 产品版本均为 1.1.8，19430400 字节，SHA-256：AC2E1B7CAD6BE11658CC642E1DB73D27329A3BBC94E164A7FD0418D53D3E036C。包含 TilemapRenderer 首材质 GPU Shader 接入，以及此前 PF3D2 透明模型、多材质槽、FBX 轴向 / 缩放等累计修复。cargo check --offline --locked --tests、七语言校验与 git diff --check 通过；新增测试断言未执行，保留 Spine 158 条既有警告。未启动本次 EXE，Level_101.unity 的 LandTilemap / sprite_night 调色、单元贴图 / 排序 / 点选及七语言界面仍待运行验证；未发布。

- 用户确认目前未使用 LineRenderer、TrailRenderer、Terrain，明确暂缓接入；相关代码未修改，不属于本次已完成能力。

本节优先于下方未构建描述。下一步验证 Level_101.unity 的 LandTilemap / sprite_night 效果。后续构建仍需明确授权并重新检查占用。

---

# 最新源码：Tilemap Renderer 材质（2026-10-14）

- 2026-10-14 Tilemap Renderer 材质接入：Level_101.unity 的 LandTilemap 使用 sprite_night（PFW/Sprite/SpriteDefault），此前 GPU 材质筛选遗漏 Tilemap，导致仅用普通贴图。现通过同 GameObject 的 TilemapRenderer 获取首材质，复用已有 Shader 编译、参数和纹理绑定路径；每个 Tile 单元继续提供自身 Sprite / 图集纹理、UV、Tile / Tilemap 颜色、变换、排序及 Tilemap 拾取 ID。按组件去重材质准备，材质缓存区分 Renderer 提供主纹理与 Mesh 材质主纹理绑定模式。Shader 不支持 / 编译失败仍提示并回退普通贴图；仅支持既有限定 Built-in Shader 范围，非 Unity 完整 Tilemap Chunk / Individual 渲染、遮罩或运行时脚本。真实材质参数 _Color=(0.50980395,0.6431373,0.7607843,1)，Shader 位于 Library/PackageCache，包含相对 CommonMath.cginc。新增双纹理单元共享材质、UV / 颜色 / 拾取 ID 回归代码，cargo check --offline --locked --tests 通过（target/tilemap-material-check.log）；测试断言未执行，真实显卡 sprite_night 调色、画面 / 排序 / 点选和七语言界面待运行验证。未生成本轮 EXE；现有透明模型修复构建不含 Tilemap 材质接入，未发布。

本节优先于下方构建记录。后续构建须明确授权并重新检查占用；下一步验证 Level_101.unity 的 LandTilemap / sprite_night 材质调色。

---

# 最新构建：1.1.8 静态模型透明度（2026-10-14）

- 2026-10-14 用户明确授权编译后，检查无 unity_yaml_viewer 进程且目标 EXE 独占访问通过，cargo build --release --offline --locked 成功（18.88 秒）。产物 target/release/unity_yaml_viewer.exe，文件 / 产品版本均为 1.1.8，19411456 字节，SHA-256：72097E277A26F55035D6992BD504A32852D3EB0D7779189FB8D7CE2C4857FD1B。包含本轮 PF3D2 主色 / Alpha / 颜色公式与静态 FBX 按名称匹配多材质槽修复，以及此前轴向 / 缩放等累计修改。编译检查、七语言翻译与 git diff --check 通过，保留 Spine 158 条既有警告；新增测试断言未执行。未启动新 EXE，海豚半透明、蜻蜓透明翅膀、材质槽效果及七语言界面仍待运行验证；完整多 Pass / 剔除 / 场景深度和透明表面叠加仍未还原，未发布。

本节优先于下方未构建描述。下一步在 Level_102.unity 核对海豚半透明与蜻蜓透明翅膀。后续构建仍需明确授权并检查占用。

---

# 最新源码：静态模型材质透明度（2026-10-14）

- 2026-10-14 静态模型半透明修复：用户确认上一构建的海鸥 / 海豚 / 蜻蜓尺寸与方向正确，但海豚和蜻蜓翅膀显示实色。定位到静态模型只读取 _Color，遗漏 PFCore/PF3D2_Default / PFCore/PF3D2_Transparent 的 _MainColor 与 _AlphaScale，且静态 FBX 代理只保留首个材质。现按 FBX 材质名称匹配 importer externalObjects 并保留全部槽；匹配不到保留空槽，不按顺序猜测。已识别的这两个 Shader 使用其纹理、主色、Tint、AlphaScale、亮度 / 饱和度 / 对比度、环境色和 Overlay 公式；未知 Shader 仍走原有近似材质路径。海豚材质主色 Alpha 约 0.102，翅膀 0.4，均与贴图 Alpha 相乘。仍是静态 CPU 最近表面烘焙，不代表完整 Shader 执行、多 Pass / Cull / ZWrite / ZTest、多个透明表面或跨对象场景深度的还原。新增材质名称 / 槽顺序与 Alpha 合成回归代码；cargo check --offline --locked --tests 通过（target/model-alpha-check.log），本轮未执行测试断言，实际半透明效果及七语言界面待运行验证。本轮尚未生成 EXE，现有 1.1.8 EXE 不含此修复，未发布。

本节优先于下方构建记录；后续生成 EXE 仍需明确授权并检查占用。下一步验证 Level_102.unity 的海豚半透与蜻蜓透明翅膀。

---

# 最新构建：1.1.8 渲染系统（2026-10-14）

- 2026-10-14 用户明确授权后，重新检查无 unity_yaml_viewer 进程且目标 EXE 独占访问通过，cargo build --release --offline --locked 成功（20.78 秒）。产物 target/release/unity_yaml_viewer.exe，文件 / 产品版本均为 1.1.8，19375616 字节，SHA-256：AD4621340B2A758FAE4238BD596BA351D746B5969FA5314FBD74E3930B244FE3。包含 FBX 轴向转换、静态蒙皮与蜻蜓根骨骼均匀缩放修复及此前累计修改。cargo check --offline --locked --tests 与 git diff --check 通过；保留 Spine 158 条既有警告。未启动新 EXE，实际场景朝向、尺寸、贴图、透明翅膀、深度 / 排序及七语言界面仍待运行验证，未发布。

本节优先于下方构建前交接。下一步请在 Level_102.unity 核对海鸥、海豚、蜻蜓朝向与蜻蜓尺寸，以及透明翅膀表现。后续重新构建仍需用户明确授权并重新检查占用。

---

# 新会话交接：1.1.8 静态 FBX 轴向与缩放（2026-10-14）

本节优先于下方历史交接。请先读工程 AGENTS.md；保留用户已有提交和未提交改动。

## 当前版本、分支与产物

- 工作目录：C:\Git\UnityYAMLViewer；分支 render_system；当前 HEAD：6bdcfc1（* 渲染系统）。不是所有渲染工作都未提交：用户已经提交此前工作。
- Cargo.toml / Cargo.lock 当前源码为 1.1.8，版本整理已在 HEAD 中。渲染系统记录迁至 docs/versions/1.1.8.md，1.1.7 保留此前媒体 / 界面记录；原已合并的旧 1.1.8 开发记录单独放入 docs/versions/archive/1.1.8-merged-into-1.1.7.md。
- 当前未提交文件：HANDOFF.md、README.md、docs/versions/1.1.8.md、src/main.rs、src/model_preview.rs、src/static_preview/prefab.rs、src/translations.tsv。开始工作时重新核对 git status。
- 现有 target/release/unity_yaml_viewer.exe 仍为 1.1.7，19378176 字节，SHA-256：972E85DAE0E9EA865C93855D8EB86E7EEAE3CA6CA0810688316F0492611D8F69。
- 现有 EXE 包含首次静态海鸥模型支持、Unicode 中文名称显示、Prefab 诊断复制、此前运行时 Shader 与预览修改；不含本轮 FBX 轴向 / 蜻蜓缩放修复，也不是 1.1.8 构建。尚未发布。

## 用户最新问题与已修改源码

用户在 C:\Git\g003_client\Assets\Scenes\Level_102.unity 中确认海鸥、海豚、蜻蜓已经出现，但角度不对，只有蜻蜓尺寸严重放大。截图已在本会话中给出。

1. src/model_preview.rs：新增 fbx_axes_point，依据 FBX right/up/front 把源坐标转换为 Y-up，再由 unity_point 转换手性并应用场景世界矩阵。真实三个 FBX 均为 right=PositiveX、up=PositiveZ、front=NegativeY，unit_meters=0.01；旧路径仅翻 X，没有处理 Z-up。
2. 静态导入路径新增 load_evaluated，开启 ufbx evaluate_skinning；读取 skinned_position，按 skinned_is_local 判断是否应用 geometry_to_world。普通模型与已有显式骨骼姿态路径维持原逻辑。
3. 蜻蜓：Assets/Res/Prefabs/Map/Npc/dragonfly_red.prefab 将 FBX 实例根缩放设为 20000，同时把源骨骼对象 3805688988141419503 三轴缩放覆盖为 1；实际 FBX RootBone 默认缩放约 100。此前静态代理未恢复骨骼覆盖，产生约 100 倍放大。
4. src/static_preview/prefab.rs 的 static_skin_template：只有一个完整非根均匀缩放覆盖、一个明显非单位且均匀缩放骨骼，并且全部蒙皮骨骼均为该骨骼后代时，才生成 preview_FbxBoneScaleRatio。本例为 0.01；烘焙围绕该骨骼世界枢轴应用比例。此方案依靠唯一性与结构确认，不是完整 Unity importer fileID 映射，不应扩展到存在歧义的多骨骼覆盖。
5. 本轮更新 README 中英能力限制、1.1.8 记录、关于摘要及七语言翻译。关于默认 1.1.8 / 1.1.7，其余历史折叠，重新打开恢复折叠。

## 验证状态

- cargo check --offline --locked 通过：target/axes-check.log。
- real_seagull_static_pose：真实海鸥模板、材质 / 贴图及非空静态烘焙测试通过，target/static-axes-test.log。
- inspect_static_fbx_axes：真实海鸥、蜻蜓、海豚轴声明和默认蒙皮数据检查通过，target/fbx-axes.log。默认骨骼姿态下 raw / evaluated 顶点范围基本相同，单独开启 skinning 不是蜻蜓尺寸修复原因；修复来自根骨骼覆盖比例。
- real_dragonfly_root_scale_override：验证实际生成比例 0.01，通过，target/dragonfly-scale-test.log。
- git diff --check 通过。既有 Spine 479 条警告，增量缓存 hardlink 警告非错误。
- 未运行实际新画面；模型朝向、尺寸、贴图、透明翅膀、深度 / 排序仍待用户检查。未生成本轮 EXE。

## 下一步

- 若用户要求编译：必须先检查 unity_yaml_viewer 进程及目标 EXE 独占打开，确认无占用后 cargo build --release --offline --locked；若占用，不能自动关闭或更换输出绕过，需用户关闭后再次明确确认。本次交接请求不含编译授权。
- 构建后更新 docs/versions/1.1.8.md 与 HANDOFF.md 的产物版本、大小、哈希，明确未运行验证 / 未发布。
- 让用户核对三类模型的朝向与蜻蜓尺寸；如仍有问题，继续追踪实际 FBX 与覆盖，不使用物种固定角度 / 倍率。
- 蜻蜓翅膀曾显示灰白，透明材质 / alpha 表现尚未核验，不能声称已修好。

## 既有能力与剩余限制

- 实时 GPU 渲染有限 Built-in 单 Pass CG/HLSL→GLSL，不是 Unity 完整编译器；URP / ShaderGraph、完整光照 / 深度、粒子模拟未接入。
- TEXCOORD1/2 标量、2～4 分量输入暂填零，用户明确接受，未来粒子 Custom Vertex Streams 接入真实数据。
- clip 片元裁剪已修复；Stencil 用户要求忽略遮罩但继续 Shader，并保留提示。复杂 multi_compile PIXELSNAP_ON / 条件实例化 Shader 仍有材质不可用，未完整解决。
- 单网格多材质 GPU 按槽绘制，多余材质叠加最后子网格；CPU / 3D 额外槽规则未全面还原。
- 嵌套 FBX 静态代理当前限单蒙皮网格且唯一 stripped 根 Transform / SkinnedMeshRenderer 源 ID。尚未完整展开骨骼层级 / 还原骨骼旋转与位置覆盖 / 动画；本次只新增满足严格条件的根骨骼均匀缩放。
- 原生三角文本 Mesh 支持本地 fileID；线拓扑仍不支持，模型 GUID 缺失与其他骨骼绑定问题仍可能存在。
- Prefab 模板 / 生成文本各 512 MiB、每层 50 万文档；真实 g001 new_home_decoration 从 11 恢复 14 个子节点，生成约 308 MiB / 90938 文档。诊断上限 256 条，预算诊断优先保留。
- 纹理总预算 CPU / GPU 各 2 GiB，并非进程总内存上限；纹理按路径共享，部分模型 / 烘焙缓存仍可能独立占用。
- GPU 首次渲染必须完成；后续鼠标离开画面 / 应用失去焦点复用最后帧，返回恢复。缓存颜色、DPI / 缩放 / 恢复实际运行验证仍有限。
- 项目索引优先磁盘缓存，后台每启动每项目扫描一次，手动可重扫；Assets / Packages / Library/PackageCache 索引。同项目不同目录用规范化路径 SHA-256 区分缓存。
- tests/fixtures 被测试 include_str! 引用，提交源码须带上；分发 EXE 不需带测试目录。

---
# 静态模型轴向 / 缩放修复（1.1.8 源码）

- 2026-10-14 静态模型轴向 / 缩放修复：按 FBX right/up/front 转换至 Y-up 后转换 Unity 手性，并计算静态蒙皮数据。真实海鸥 / 蜻蜓 / 海豚均为 Z-up、单位 0.01。蜻蜓 RootBone 缩放约 100，Prefab 覆盖为 1；仅在唯一完整均匀缩放覆盖、唯一缩放骨骼且全部蒙皮骨骼均为其后代时应用相对倍率（本例 0.01）与枢轴修正，不使用物种固定倍率。其他骨骼覆盖 / 动画仍未支持。真实轴向 / 蒙皮检查、海鸥烘焙与蜻蜓比例回归通过，cargo check 通过；实际场景朝向 / 尺寸 / 透明翼效果和七语言界面待验证，未生成 1.1.8 EXE。

---

# 1.1.8 渲染系统版本整理（2026-10-14）

源码版本已升级至 1.1.8；渲染记录迁入 docs/versions/1.1.8.md，1.1.7 保留非渲染历史，旧 1.1.8 合并历史单独归档。关于默认显示 1.1.8 / 1.1.7，其他默认折叠。未生成 1.1.8 EXE、未发布；现有 EXE 仍为此前 1.1.7 构建，哈希见下方历史。

---

# 最新静态模型测试构建（2026-10-14）

- 2026-10-14 用户再次明确确认编译，检查无主程序进程且 EXE 独占访问通过，Release 构建成功。版本 1.1.7，19378176 字节，SHA-256 972E85DAE0E9EA865C93855D8EB86E7EEAE3CA6CA0810688316F0492611D8F69。包含单蒙皮 FBX 静态导入姿态、中文 Unicode 名称显示、Prefab 诊断复制及此前累计修改。真实海鸥网格 / 贴图烘焙回归与 cargo check 通过，保留 Spine 158 条既有警告。未启动本次 EXE；实际场景模型朝向 / 大小 / 排序、剪贴板、中文名称及七语言界面待运行验证，骨骼覆盖和动画仍未支持，未发布。下方未生成描述属于构建前状态。

---

# 单蒙皮 FBX 静态导入姿态（2026-10-14）

- 2026-10-14 单蒙皮网格嵌套 FBX 静态导入姿态：通过唯一 stripped Transform / SkinnedMeshRenderer 源 ID 建立根节点与 Renderer，加载 FBX 默认几何姿态、导入单位缩放和外部材质映射，继续应用根变换 / 材质 / 排序覆盖；复用模型烘焙与 3D 合成路径。当前只支持一个蒙皮网格且源 ID 唯一的模型，未展开内部骨骼节点，未还原单骨骼覆盖及动画，保留明确提示，不代表完整 Unity 姿态还原。真实 g003 seagull_skin.fbx 模板 / 静态烘焙测试通过，cargo check 通过；实际场景大小 / 朝向 / 贴图 / 排序及七语言界面待运行验证，未生成本轮 EXE。

---

# 最新测试构建（2026-10-14）

- 2026-10-14 用户明确确认后检查无主程序进程且 EXE 独占访问通过，Release 构建成功。版本 1.1.7，19383808 字节，SHA-256 13B503D0EA2FC012B3D514EA89392CDBD58247A4B05B5FD612A316D09E3838D1。包含 TEXCOORD1/2 零值输入、片元 clip、单网格多材质、嵌套节点定位、512 MiB 展开预算及首次渲染后离焦冻结等累计修改。cargo check 与此前针对性回归通过，Spine 保留 158 条既有警告。未启动本次 EXE；实际显卡编译、画面、冻结恢复及七语言界面待用户运行验证，未发布。下方未生成描述为此前状态。

---

# 展开预算与离焦冻结（2026-10-14）

- 2026-10-14 提高 Prefab 源模板与生成文本预算至各 512 MiB，每层文档上限至 50 万，预算诊断优先保留。真实 Level_101_Scene 对照测试：旧 256 MiB 时 new_home_decoration 为 11 个子节点，新预算生成约 308 MiB / 90938 文档，恢复为 14 个子节点。GPU 首次加载与渲染完成后，鼠标离开画面或程序失去焦点时复用最后一帧，返回恢复；明确相机或内容更新允许刷新，冻结时 FPS 显示 —。窗口缩放保持缓存画面比例，缓存额外占用一张画面的 GPU 内存。6 项 Prefab 回归、真实场景预算对照、画面比例测试和 cargo check 通过；实际显卡颜色 / 方向、首次离焦渲染、DPI / 缩放、恢复交互及七语言界面待运行验证。未生成本轮 EXE。

最新 Release 仍为此前构建，本轮尚未生成 EXE。

---

# 展开预算与离焦冻结（2026-10-14）

- 2026-10-14 Prefab 展开预算与预览冻结：源模板及生成文本预算提高到 512 MiB，每层文档上限提高到 50 万；预算诊断优先保留，避免被其他提示截断。真实 g001 Level_101_Scene 对照测试：旧 256 MiB 时 new_home_decoration 有 11 个子节点，新预算生成约 308 MiB / 90938 文档，该组恢复 14 个子节点。GPU 预览首次加载与首次渲染完成后，鼠标离开画面或程序失去焦点时复用最后一帧，返回画面恢复更新；初次渲染和明确相机 / 内容更新允许刷新，冻结时 FPS 显示 —。缓存随场景替换释放，窗口缩放保持画面比例；额外缓存占用一张画面的 GPU 内存，不计作 2 GiB 程序总上限。6 项 Prefab 回归、真实场景预算对照、缓存画面比例测试及 cargo check 通过；实际显卡缓存颜色 / 方向、首次离焦渲染、DPI / 窗口缩放、恢复交互和关于七语言界面待运行验证。未生成本轮 EXE。

最新 Release 仍为此前缓存 / Packages 构建；本轮源码修改尚未生成 EXE。

---

# 片元 clip 兼容（2026-10-14）

- 2026-10-14 片元 clip 兼容：HLSL clip 调用重定向到独立 helper，标量 <0 或向量任意分量 <0 时执行 GLSL discard，零值不丢弃，不删除透明裁剪逻辑。共享 CG helper 同时进入两个阶段，顶点阶段提供未使用函数所需的空定义；先检查顶点入口可达调用图并合并重载调用，若顶点可达 clip 则明确拒绝，不静默取消顶点语义。16 项 Shader 回归与 cargo check 通过，含片元调用保留和顶点可达检查。日志中 TEXCOORD1 输入、复杂 instancing 条件宏、g001 外部模型 / 骨骼等仍待后续；Stencil ignored 属于继续 Shader 的提示，不是回退。实际显卡 Alpha 裁剪与关于七语言界面待验证，未生成新 EXE。

---

# 嵌套 Prefab 场景点选定位（2026-10-14）

- 2026-10-14 场景点选嵌套 Prefab 的 Hierarchy 定位：展开模式中把拾取的场景 PrefabInstance 代理 ID 映射到该实例独立的实际根 GameObject，stripped 引用也从展开数据定位，不再把实例文档 ID 当作树行 ID。选中展开节点后清除搜索过滤，自动展开祖先、滚动并高亮，Inspector 进入同一展开节点的只读属性。同源多个实例保持独立，不定位到另一副本；祖先集合每次定位按树数据统一计算，避免逐行反复查整个文档。节点映射 / 多实例隔离 / 祖先检查通过，cargo check 通过；真实 UI 的滚动、折叠动画、深层节点和关于七语言布局待验证，未生成新 EXE。

---

# GPU 网格多材质槽接入（2026-10-14）

- 2026-10-14 同一 Mesh 双材质修复：用户场景 MeshRenderer 213277026 对应 l102_river1.asset 只有一个三角子网格，旧 GPU 路径仅取首槽。现读取最多 64 个 MeshRenderer 材质槽并分别准备纹理 / 参数 / Shader，按槽序提交绘制：槽与子网格对应，多余槽复用最后子网格顶点 / 索引 Arc 并叠加绘制，维持 Renderer 排序。单槽失败保留其他槽、报告诊断；全槽不可用或几何失败保留既有整对象烘焙回退；材质槽不足时未匹配子网格不绘制并提示。GPU 解除单子网格限制，但 CPU 回退与 3D 预览的额外槽叠加仍未实现；多 Pass / 深度 / Stencil 等既有限制保留。一个子网格两材质回归检查通过，验证两次提交、独立颜色顺序及几何缓冲共享；实际水面第二层效果与关于七语言界面待验证，未生成新 EXE。材质多于子网格重复最后子网格规则参考 Unity MeshRenderer 手册：https://docs.unity3d.com/cn/2022.2/Manual/class-MeshRenderer.html 。

---

# 非实例化径向风与本地 Mesh 引用（2026-10-14）

- 2026-10-14 g003 最后两类提示排查：sprite_radial_wind 的 multi_compile_instancing 声明在当前逐 draw 预览中忽略，保留非实例化风动顶点公式，补充标量 rsqrt，实际绑定主纹理提供 _MainTex_TexelSize；依赖 instancing 条件 / 缓冲宏的其他 Shader 仍可能拒绝，非 GPU 批量实例化支持。场景 MeshFilter 295257948 实际引用本文件 Mesh 2123986730（Canvas_NoFill_Object，topology=3），并非缺失 GUID；2D 烘焙 / 3D 场景 / GPU 原始路径按本地 fileID 解析文本 Mesh，支持既有三角拓扑范围，线拓扑明确报告限制、不误报 GUID。15 项 Shader 回归和模型预览回归通过（含本地三角 Mesh 与线拓扑诊断），cargo check 通过；实际风动形变 / 坐标 / 混合与关于七语言界面待运行验证，线网格渲染未实现，未生成新 EXE。

---

# 索引磁盘缓存与 Package 支持版已构建（2026-10-14）

- 2026-10-14 用户明确确认后检查无主程序进程及 EXE 独占访问通过，Release 构建成功。版本 1.1.7，19365376 字节，SHA-256 `7308F53BCF205EEE69C1F7A1648E2BC25FDFFC2B682CB1FBE9E45C25ACB667B3`。包含项目索引磁盘缓存优先加载 / 后台刷新、Packages 和 PackageCache Shader / Include 引用、sincos、Blend Off 及已知标量分量截取兼容。此前 17 项脚本 / 缓存回归、14 项 Shader 回归及 cargo check 通过。未启动本次 EXE；真实重启缓存速度、后台更新 / 手动扫描、g003 显卡画面仍待运行验证，未发布。下方未生成描述为构建前状态。缓存文件以规范化项目根目录路径的 SHA-256 命名，不同目录副本分别保存。

产物：target/release/unity_yaml_viewer.exe。

---

# PFW.VisualFX 等包引用与水面兼容（2026-10-14）

- 2026-10-14 按后续 g003 / PFW.VisualFX 包结构接入 Shader 路径：编译入口允许 Assets、Packages、Library/PackageCache；相对 Include 和 Packages 虚拟路径可解析到同源 / 唯一缓存包，真实路径仍须位于上述项目资源目录，同名多版本无法确定时报错，不放开任意外部文件。组件脚本 GUID / 类 / 属性索引原有扫描已经包含 Packages 与 PackageCache，本次磁盘缓存也保留这些结果；不能执行 Unity 脚本生命周期或还原仅 DLL 的未知类型。增加标量 / 向量 sincos 输出参数兼容、Blend Off 使用 One/Zero，并针对水面 dis(float4)参与 uv.y 标量算术赋值按已知类型截取首分量。14 项 Shader 回归通过，包含包入口、相对 Include、PackageCache 虚拟路径及越界拒绝（因受限环境拒绝 Windows canonicalize，使用正常权限验证成功）；实际 g003 显卡效果、复杂包依赖 / instancing 仍待验证。尚未生成新 EXE，当前 Release 不含索引缓存及本轮包兼容。

---

# 项目索引磁盘缓存接入（2026-10-14）

- 2026-10-14 项目索引磁盘缓存：保存资源 GUID 路径、脚本 GUID、类 / 继承 / 字段 / Range、枚举及 Shader 属性索引到 APPDATA/UnityYAMLViewer/project_indexes，以项目路径哈希区分，校验缓存格式版本、应用版本和项目标识。首次访问项目由后台线程优先读取旧缓存并提供资源与脚本查询，继续后台扫描；刷新完成前保留旧目录与属性索引，完成后一次替换。会话内项目状态保留，同项目文件切换不自动重扫，每次启动每项目最多一次自动扫描；手动“重新扫描项目索引”可再次扫描，进行中禁用重复请求。缓存写入使用临时文件 / flush / sync / rename，损坏、错项目或不兼容缓存忽略并重扫；扫描有异常时不覆盖已有磁盘缓存，写入失败提供提示。旧缓存可能暂时含已删除或更改的引用；缓存上限 256 MiB，不是纹理预算。17 项脚本属性 / 缓存回归及 cargo check 通过，包含往返、已有文件替换、错项目 / 损坏拒绝、异常扫描保留旧缓存及刷新期间类型可查询。真实大项目重启读取速度、后台扫描替换、手动刷新和关于七语言实际界面待验证；尚未生成新 EXE。

缓存加载 / 保存均在工作线程，既有内存索引在手动刷新时继续可用。当前 Release 仍为此前海水 Shader 修复版，未包含本次索引缓存。

---

# 海水 Shader 兼容修复版已构建（2026-10-14）

- 2026-10-14 用户明确确认编译后，检查无主程序进程且 EXE 独占访问通过，Release 构建成功，保留 158 条 Spine 既有警告。版本 1.1.7，19161088 字节，SHA-256 `91F9CAB83AA9A7D808255B02577BB4D31FEB3B39163E5A4C50D2BBD3795D852D`。包含海水向量构造 / 截取、float2x2 / float3x3 类型、函数内 uniform 局部副本、缺省 Blend One/Zero、简单 Include Guard 等最新兼容修复。12 项 Shader 回归与 cargo check 此前通过。未启动本次 EXE；实际海水显卡编译和画面待用户验证；instancing 条件宏、模型 GUID / 骨骼绑定等仍未完整支持，未发布。下方未生成描述为构建前状态。

产物：target/release/unity_yaml_viewer.exe。

---

# 海水向量 / 局部 uniform / 默认状态兼容（2026-10-13）

- 后续海水 Shader 兼容：缺省 Blend 按 Unity 不透明默认 One/Zero 处理，显式但无法解析的 Blend 仍报错；支持简单外层同名 #ifndef/#define/#endif Include Guard 及数字常量 #define（非完整预处理器）；补充 float2x2 / float3x3 类型映射。向量初始化通过显式构造器截取 / 标量广播；函数内检测到 uniform 写入时先创建局部副本，保持 GPU uniform 只读；单分量赋值里的裸 _Time 按 .x 处理。12 项 Shader 回归通过，实际显卡编译、矩阵约定、重复 Include 与复杂条件宏仍需验证；instancing 指令及其宏仍未完整接入，模型 / 骨骼问题未修复，未生成新 EXE。

---

# 紧凑状态与水面兼容修复版已构建（2026-10-13）

- 用户明确要求编译后，检查无主程序进程、EXE 独占访问通过，Release 构建成功，保留 158 条 Spine 既有警告。版本 1.1.7，19111424 字节，SHA-256 `159CAD1B94EC05FE9FB4E39983F074D9921B11435F51C5FA790636242F34E630`。包含 Cull[_Cull] / ZWrite[_ZWrite] 紧凑状态解析及同一行状态处理、水面 _Time 标量截取 / Luminance(vec3) / lerp 类型兼容、无雾宏处理、未使用标量忽略和未知已引用标量默认 1。11 项 Shader 回归与 cargo check 此前通过。未启动本次 EXE；实际剩余回退及画面待用户验证，instancing 宏、模型 GUID / 骨骼绑定等仍未完整支持，未发布。下方未生成描述为构建前状态。

产物：target/release/unity_yaml_viewer.exe。

---

# 水面类型、紧凑状态与缺省标量兼容（2026-10-13）

- 修复紧凑 ShaderLab 参数语法 Cull[_Cull] / ZWrite[_ZWrite]，逐命令解析避免同一行其他状态被吞并；修复已知裸 _Time 向量赋给标量时按 HLSL 首分量 .x 截取（不擅自改为 .y），保留显式时间分量。增加 Luminance(vec3) 与标量 / 向量 lerp 重载；Unity 雾传递 / 应用宏在当前无雾预览中为空操作，不宣称还原雾。11 项 Shader 回归通过。用户指出 pf_river_2d 的 _Shininess 仅声明，确认无引用，不再因该缺值回退；按用户要求，对未知且已引用、没有材质 / Shader 默认值的标量绑定 1 并提示，已知显式值保留，不能从文件恢复 Unity 脚本运行时 Global。Instancing 条件宏、模型 GUID / 骨骼绑定等仍待支持。实际显卡水面效果、缺省参数影响及关于七语言布局待验证，未生成新 EXE。

---

# 材质 Blend 与 Stencil 忽略版已构建（2026-10-13）

- 用户明确确认后检查无主程序进程、EXE 独占访问通过，Release 构建成功，保留 158 条 Spine 既有警告。版本 1.1.7，19078144 字节，SHA-256 `2D7271573E2D2A02854BE98D5EF771492DF6C0E94A45E8E0312C270F26D2E2A5`。包含材质参数式 Blend / Cull / ZWrite / ZTest 解析、完整常用 Blend 因子映射，以及忽略 Stencil 遮罩并报告提示的策略。10 项 Shader 回归与 cargo check 此前通过。未启动本次 EXE；实际剩余 Shader 回退、混合效果和界面待用户运行验证，其他不支持 CG 指令 / 状态、模型 GUID / 骨骼绑定问题仍未解决，未发布。下方未生成描述为构建前状态。

产物：target/release/unity_yaml_viewer.exe。

---

# Stencil 预览忽略策略（2026-10-13）

- 按用户要求，预览忽略 ShaderLab Stencil 块，不再仅因 Stencil 而回退普通贴图；保留 Shader 公式和 Blend 执行，材质准备成功时报告遮罩未还原的诊断。其他不支持状态、CG 指令、材质缺失或 GPU 编译失败仍可能回退，尤其 pf_sprite_add_light 的 instancing / 关键字预处理兼容尚未完整实现，不宣称忽略 Stencil 后所有 Shader 均可运行。10 项 Shader 回归通过（含公式未被替换检查），实际显卡 / 遮罩差异与关于七语言界面待验证；未生成新 EXE。

---

# 材质驱动 Blend 状态接入（2026-10-13）

- 材质参数式 ShaderLab 状态接入：运行时 Shader 编译前读取属性标量默认值及材质保存标量（含 m_Floats / m_Ints 条目），以保存值优先解析 Blend / Cull / ZWrite / ZTest 的方括号参数。Blend 支持 Unity 0..10 因子映射并由 GPU 执行；缺失 / 非整数 / 越界状态值报告错误，不猜测。Cull 仍仅 Off/Back、ZWrite 仍仅 Off；ZTest Off/Always 可在当前无深度测试的 2D 路径执行，已有 LEqual 为排序预览兼容，完整深度与 Stencil 尚未支持。9 项 Shader 回归及 cargo check 通过。实际工程材质准备检查通过，但本执行环境部分 Include 路径解析拒绝访问，相关路径仍回退，不能确认完整效果。实际显卡材质混合与七语言界面待验证；模型 GUID 和骨骼绑定错误未修复，未生成新 EXE。

---

# Prefab 展开优化与 Shader 兼容版已构建（2026-10-13）

- 用户明确确认编译后，检查无主程序进程及 EXE 独占访问通过，Release 构建成功，保留 158 条 Spine 既有警告。最新版本 1.1.7，19082240 字节，SHA-256 `3668062BC658E1C8CCE17AE930D14BAEC31BBF0C6DAFAA05200D3179E90FC002`。包含嵌套 Prefab 引用索引 / 模板共享优化、已知向量乘标量缩窄转换、Assets 内相对 Include 路径兼容，以及此前 2 GiB 预算 / 夜色 / FPS / 鼠标缩放。4 项普通 Prefab 回归、3 项实际工程 Prefab 回归和 8 项 Shader 回归此前通过。未启动本次 EXE；真实地图展开耗时、显卡编译和画面待验证；模型 GUID / 骨骼绑定及其他不支持状态仍有回退，未发布。下方未生成记录为构建前状态。

产物：target/release/unity_yaml_viewer.exe。

---

# Shader 窄化及相对 Include 兼容（2026-10-13）

- 针对后续 vec4→vec3 / Unsafe include 日志：新增已知向量函数参数乘已知标量的缩窄初始化转换，生成 .xy / .xyz，未扩展为完整 HLSL 表达式类型推导；8 项 Shader 回归通过。相对 Include 允许父目录引用，但先 canonicalize 并验证实际目标仍在项目 Assets 中（含链接解析）；绝对路径及越界引用继续拒绝，缺失引用报告具体路径。其他 Shader 指令 / 渲染状态可能仍回退，模型 GUID / 骨骼绑定缺失尚未修复。关于七语言、README 中英同步，实际显卡编译与 Include 路径运行验证待完成，未生成新 EXE。

---

# 嵌套 Prefab 展开性能优化（2026-10-13）

- 嵌套 Prefab 展开性能优化：每层一次建立 m_PrefabInstance 引用索引，替代每个实例扫描全部文档；同源已解析模板使用 Arc 共享，避免每实例复制模板文档列表。实例输出仍独立重映射 fileID、应用覆盖和移除对象，保留取消 / 深度 / 资源预算限制。4 项普通回归与 3 项实际工程回归（海滩 FBX、失效覆盖、场景花坛 SortingOrder）通过，cargo check 通过。真实大场景展开耗时改善尚未测量，不宣称具体倍数；关于摘要七语言及 README 中英同步，实际界面未验证，未生成优化版 Release EXE。

---

# 2 GiB 纹理预算与预览交互修复版已构建（2026-10-13）

- 用户再次确认编译后检查无主程序进程、EXE 独占访问通过，Release 构建成功，保留 158 条 Spine 既有警告。最新版本 1.1.7，19054080 字节，SHA-256 `3DB16A3313B9042B31E19235901A5D65432F5CBB95C1C5A8AF43C2C6E2207ED4`。包含 2 GiB 场景纹理总预算、UTF-8 BOM 夜色绑定修复、悬浮 FPS 与鼠标位置缩放。未启动本次 EXE；大地图资源完整性、实际内存占用、夜色 / FPS / 缩放交互及关于窗口七语言仍待运行验证，未发布。下方未生成描述为此前构建前状态。

产物：target/release/unity_yaml_viewer.exe。

---

# 场景纹理总预算提高到 2 GiB（2026-10-13）

- 按用户要求将场景预览纹理总预算由 256 MiB 提高到 2 GiB：世界 2D CPU 加载 / 缓存、GPU 场景源纹理，以及静态模型 / Spine 合成总缓存和常规预览上传预算同步采用共享常量；超限提示同步。单贴图尺寸、解码器分配限制、单份 Spine 解码及额外 Shader 材质纹理预算保持原有独立限制。CPU / GPU 仍各自计量，2 GiB 不代表程序总内存上限，也不解决模型缺失或其他 Shader 编译错误。cargo check 通过；真实大地图加载、内存占用与关于七语言实际界面待验证。未生成本轮 EXE，前次占用阻塞后尚需用户再次明确确认构建。

---

# 夜色绑定 / 悬浮 FPS / 鼠标位置缩放（2026-10-13）

用户确认泡沫已经可渲染。黑色原因定位到昼夜 Include 的 UTF-8 BOM，使首项 _GlobalDayNightColor 未转为 uniform；转换前清除 BOM，昼夜全局颜色在材料读取后设 RGBA=1。海岸 uniform 检查与 8 项 Shader 回归通过，白色绑定 / 鼠标锚点 / FPS 采样检查通过。

画布左上角悬浮 FPS 每半秒更新预览提交帧率，不代表 GPU 完成时间；滚轮围绕鼠标缩放。README 中英、当前版本记录、关于七语言已同步。实际画面和交互待运行验证。

Release EXE 独占访问失败，本轮未生成新 EXE；需要关闭占用程序并由用户再次确认编译，随后重新检查。当前 Release 仍为上一轮向量截取修复版。

---
# 海岸 Shader vec4→vec2 隐式截取修复，测试版已构建（2026-10-13）

用户显卡日志对应 `float2 inuv = v.uv`。已按函数参数结构类型与字段维度，为确认的向量缩窄初始化添加 `.xy` / `.xyz`，不替换 Shader 效果公式。8 项 Shader 测试通过，七语言摘要同步。

用户再次确认后，重新检查无程序进程及 EXE 独占访问通过，Release 构建成功，保留 158 条 Spine 既有警告。最新 target/release/unity_yaml_viewer.exe 版本 1.1.7，19,046,912 字节，SHA-256 `E214492DB8BA2FB60892E93A1712FCB3E587E37CCF87EEF5DE0E1D29B2F6554A`，包含本次转换修复。未启动应用，实际用户显卡编译 / 海岸效果仍待验证，未发布。其他未支持材质状态尚未处理。

---

# FBX GPU 原始网格格式分流修复（2026-10-13）

最终测试构建已完成：按此前授权检查无程序进程及 EXE 独占访问通过后，Release 构建成功，保留 158 条 Spine 既有警告。最新 `target/release/unity_yaml_viewer.exe` 为 1.1.7，18,999,808 字节，SHA-256 `770E43EDA187DB2B47DFD5A2A80A9152840139799D0EEE870A0777EEF6D62A85`。包含 FBX GPU 分流、Shader 缺省纹理与 5 秒按钮延迟；未启动本次 EXE，实际效果待验证，未发布。下方未生成描述为构建前状态。

同轮追加预览按钮延迟：忙碌满 5 秒显示暂停 / 退出，完成后重置，已暂停时立即显示继续 / 退出。5 秒 / 重置 / 暂停检查通过；状态行固定高度保持。实际运行交互待验证。

修复八条海滩实例 UTF-8 错误：FBX 由 ufbx 二进制解码，原生 .asset 由文本 Mesh 解码。单一未蒙皮网格的原始三角形 / UV0 / 颜色 / 法线进入现有 Shader 绘制，实例世界矩阵沿用展开后的 Transform。Shader 默认纹理可绑定 white / black / gray / bump，海岸空 MainTex 用 Shader 缺省白色，不用烘焙图代替。

四份真实海滩 FBX 原始几何测试通过，Rust 检查通过；当前未生成本轮 EXE、未验证海岸实际效果。参数式状态、Stencil、多节点 / 蒙皮 / GPU 多子网格、完整切线等仍有限制。下方旧产物不包含此修复。

---

# GameObject Active / 状态布局与覆盖诊断（2026-10-13）

后续测试构建已完成：按用户此前授权检查无程序进程、目标独占访问通过，Release 构建成功，158 条 Spine 既有警告。`target/release/unity_yaml_viewer.exe` 版本 1.1.7，18,997,248 字节，SHA-256 `FA6B5261F9E7CB69BC94290C81419FBD3351CDAB274A54E72C048F932D1F0386`。7 项 Shader 测试、固定状态行测试、真实源资源失效覆盖检查通过；未启动本次 EXE，Active 点击 / 保存、窗口布局及Shader实际画面待验证。未发布；下方未生成状态为构建前描述。

用户确认海滩 FBX 层级已还原。1395338311 的三条剩余 m_IsActive 覆盖指向源文件已不存在的对象，诊断补充 fileID / 路径 / 失效原因，保留警告而不生成假节点。

GameObject 新增属性 / YAML 视图，本地 Active 在编辑模式复用撤销与保存链路；展开 Prefab/FBX 仍只读，不支持新建实例覆盖。固定 GPU 路径与合成状态两行，布局检查通过；ShaderLab 支持值大小写不敏感、float4 UV0 与多纹理 ST 已接入，但 FBX 原始网格 GPU Shader 尚未完成。实际 UI 编辑、状态稳定性与海岸效果待验证；当前未生成本轮 EXE。

---

# 单节点 FBX Model Prefab 层级接入（2026-10-13）

后续已按此前授权构建测试版：无主程序进程、EXE 独占访问通过，Release 构建成功，158 条 Spine 既有警告。最新产物 `target/release/unity_yaml_viewer.exe` 为 1.1.7，18,979,328 字节，SHA-256 `E7F36CFB0572AD76EB57AE5342804FC234047117378EDD91545DADBED508EEB7`。未启动本次应用，实际层级与网格显示待验证，未发布；下方未生成描述为构建前状态。

最新源码展开四份海滩 FBX：验证单网格节点后，用已有覆盖 / stripped 类型引用唯一确定源对象，生成 GO/Transform/MeshFilter/MeshRenderer，并按实例 remap 和应用变换、排序、名称、材质槽覆盖。根 Transform 直接接回父节点，不再插入空包装 Transform。

真实场景层级集成检查通过（含用户标出的 Transform、BeachMesh 父级与材质替换）；4 项 Prefab 回归通过。多节点 FBX、复杂导入器映射、FBX GPU 原始网格 / 海岸泡沫 Shader 尚未完成，实际结构与静态显示待运行验证。未生成本轮 Release EXE。此前未解析的 1395338311 overrides 未在本轮修复。

---

# pow 兼容函数遮蔽修复（2026-10-13）

6 项 Shader 回归测试实际运行通过；按此前用户授权检查无程序进程、EXE 独占访问通过后，Release 构建成功（Spine 158 条既有警告）。最新 `target/release/unity_yaml_viewer.exe` 版本 1.1.7，18,958,336 字节，SHA-256 `E67D31854770E08E85764B7EDA209198728D8A7ECCD36B86C8DE966764C16D0B`。未启动本次 EXE，用户显卡编译与海水画面待验证，未发布。

用户提供显卡日志明确定位：同名 pow 兼容函数遮蔽了 GLSL 内建重载，导致海水、焦散等 Shader 失败。已使用独立 unity_compat_pow 名称并提供标量 / 向量重载，源码运算语义不变；新增防遮蔽回归检查。实际显卡编译与画面待验证。默认 Sprite、wave、reflection 等其他未支持材质状态未在本次处理。

---

# GPU 回退隔离与诊断修复（2026-10-13）

后续已按用户此前授权完成测试构建：无主程序进程、目标 EXE 独占访问通过，`cargo build --release --offline --locked` 成功，Spine 保留 158 条既有警告。最新 `target/release/unity_yaml_viewer.exe` 为 1.1.7，18,936,320 字节，SHA-256 `A02B8F9FCA13C81AFC8F30D01240979F72394E9D2C2348D8721A6179357D136A`。未启动此 EXE，实际 GPU 编译日志和效果待验证，未发布；本节下方未重新生成的描述为构建前状态。

用户反馈新测试版显示 GPU 未启用、错误无法展开。已新增可展开 / 复制的诊断、将全局 GPU 错误移至画布上方；Shader 编译失败按程序隔离回退，避免单份失败使全部材质退回 CPU。修复首次多纹理上传覆盖当前单元绑定的问题。

实际工程材质准备检查通过，Rust 编译检查通过；尚未取得用户显卡的具体 GLSL 日志，不能确认截图根因或声称海水已恢复。未重新生成本轮 Release EXE，实际界面、GPU 日志、隔离回退及首帧纹理绑定待验证。下方产物信息为此前版本。

---

# 海水运行时 Shader / 原生 Mesh 测试构建（2026-10-13）

用户再次明确授权编译；重新检查无主程序进程、目标 Release EXE 独占访问通过。`cargo build --release --offline --locked` 成功，保留 158 条 Spine 既有警告。

- 产物：`target/release/unity_yaml_viewer.exe`；文件 / 产品版本 1.1.7；18,983,936 字节；SHA-256：`741BDCC08C533A4BDC2FBDB3ED752D2B2C54AFD8505928AA0F64247FC7E36A83`。
- 包含运行时海水 / 焦散源码转换、多纹理与材质参数、白色昼夜颜色默认值、原生文本 Mesh 及此前移动变形修复。
- 12 项渲染相关测试已通过；未启动本次 EXE，实际 GLSL GPU 编译、海水 / 焦散画面、动态流动、网格方向与移动交互待验证。未发布、未同步发布附件；下方待构建说明及旧产物信息仅代表历史状态。

---

# 海水运行时 Shader / 原生 Mesh 开发，待构建验证（2026-10-13）

最新源码已扩展 Include 展开、多纹理与材质默认值 / 保存值绑定、通用 varying 和常用 CG 到 GLSL 兼容；运行时源码编译范围仍受限，不是任意 Unity Shader 自动编译。昼夜全局颜色按用户确认默认为白色。

海水与焦散 MeshRenderer 已准备内置 Quad 原始几何 / UV / 世界矩阵；原生 `.asset` Mesh 支持未压缩单 stream Float32 / UNorm8、UV0、颜色 / 法线 / 切线、16 / 32 位三角形索引及 fileID。GPU 多子网格、压缩 / 二进制 Mesh、UV1+、URP 等仍未支持。详见 docs/versions/1.1.7.md 与 docs/render-system.md。

12 项渲染相关测试通过，Rust 编译检查通过；未生成本轮 Release EXE、未运行海水实际画面，也未验证上一轮拖动修复。此前 Release EXE 被占用后的等待确认仍未解除授权要求；须用户再次确认，重新检查占用后构建。下方产物哈希仅代表历史版本。

---

# GPU 移动变形修复，待解除占用后编译（2026-10-13）

用户确认上一测试构建的 Shader 效果正确，同时反馈移动时画面变形。已将 GPU 回调视口固定到预览面板，并把缓存图像的平移 / 缩放写入投影，避免窗口边界截断视口造成拉伸。相关 5 项测试实际运行通过；关于摘要补充七语言修复条目，实际交互与布局待验证。

Release EXE 独占访问失败，此次未启动 Release 构建。等待用户关闭程序 / 解除占用后再次确认编译，再重新检查。现有 EXE 不包含本次移动修复；下方哈希为历史产物。

---

# render_system 光斑反馈修复测试构建（2026-10-13）

用户再次明确授权编译，重新检查无 unity_yaml_viewer 进程、目标 EXE 独占访问通过；`cargo build --release --offline --locked` 成功，Spine Runtime 保留 158 条既有警告。

- 最新产物：`target/release/unity_yaml_viewer.exe`；文件 / 产品版本 1.1.7；18,820,608 字节；SHA-256：`25F929161AA7F4F1461E66610DBEB8374B7018EE1B626E3AE2783024EA230D89`。
- 包含 256 MiB GPU 原始纹理预算、显式 Glow 后端以及 GPU / 普通贴图路径状态提示。
- 未启动本次产物；样例画面、实际 GPU 编译及渲染性能仍待用户验证。未发布，未同步发布附件。下方待授权和旧构建信息仅代表历史状态。

---

# render_system 光斑反馈修复，待解除占用后重新编译（2026-10-13）

额外 GPU 原始贴图预算已由 128 MiB 对齐至 256 MiB，预览增加 GPU / 普通贴图路径状态，显式选择 Glow。样例转换 3 项测试实际运行通过，Rust 编译检查通过；未验证实际 GPU 效果。静态资源统计约 129.48 MiB，不能确认截图必然由预算超限导致。

重新构建前发现 Release EXE 被占用；检查脚本异常未及时终止，构建误启动后已中止。等待用户解除占用、再次明确确认后重新检查与构建，不自动关闭程序或更换输出路径。下方成功构建与哈希仅代表此前版本，不包含本次修复。

---

# render_system 分支测试构建（2026-10-13）

本节优先于下方历史交接。用户明确授权编译；构建前未发现 unity_yaml_viewer 进程，目标 Release EXE 当时不存在，无目标文件占用。`cargo build --release --offline --locked` 成功，Spine Runtime 保留 158 条既有警告。

- 产物：`target/release/unity_yaml_viewer.exe`；文件 / 产品版本 1.1.7；大小 18,818,560 字节；SHA-256：`511F99CEC626E9FE12E01D879B4BF37B187A930AC19B030A03C010F0A9D950EA`。
- 包含有限 Built-in Sprite Shader CG 转换、Glow GPU 预览与材质输入绑定；不是完整 Unity Shader / URP 兼容实现。
- 未启动本次 EXE，未执行测试断言或 GPU GLSL 编译，样例效果、运行性能、回退和退出释放待验证；未发布、未更新发布附件。构建日志在 `target/render-system-build.log`，target 内容不受 Git 跟踪。

---

# 合并修订 1.1.7 Release 构建（2026-10-13）

本节优先于下方历史交接。源码及 target/release/unity_yaml_viewer.exe 均为 1.1.7，包含原 1.1.8 合并功能。用户授权后检查无程序进程、目标独占访问通过，cargo build --release --offline --locked 成功；Spine Runtime 保留 158 条既有警告。未启动本次程序、未重新上传发布。

- 文件 / 产品版本：1.1.7；大小：18655232 字节；SHA-256：248D938DEDF76529BCA9737A7A5A258189998017FD0A9EA1301DED6AFC9C1FB2。
- 发布说明已更新本次构建信息。target/publish/v1.1.7 的旧附件未在本轮同步，应在发布前另行更新核对。下方旧版本状态与哈希仅代表历史。

---

# 合并至 1.1.7 重新发布准备（2026-10-13）

用户要求将 1.1.8 内容合入 1.1.7，功能代码保持不变。Cargo.toml / Cargo.lock 当前为 1.1.7；版本记录、发布说明与关于摘要已合并，关于默认显示 1.1.7 / 1.1.6。原 1.1.8 文档归档保留。本次未编译、未上传或重新发布；旧 EXE 与发布目录产物不能作为新版 1.1.7，需用户明确授权后检查占用并构建，重新核对哈希和附件。

---

# 测试通过并恢复 1.1.8（2026-10-13）

本节优先于下方历史交接。用户确认最新临时 1.1.6 测试版验证通过，Cargo.toml / Cargo.lock 已恢复为 1.1.8，保留全部开发改动。本次没有重新编译 1.1.8 EXE；此前测试产物及哈希仅代表其构建时状态，不作为正式 1.1.8 产物。未发布，不将本次用户确认扩展为全面回归通过。后续生成 EXE 仍须明确授权及占用检查。

---

# 最新临时 1.1.6 测试构建（2026-10-13）

本节优先于下方历史交接。源码及 target/release/unity_yaml_viewer.exe 继续临时保持 1.1.6，已包含更新窗口自动收缩高度及“FFmpeg 已安装”七语言文案，保留其他 1.1.8 开发改动。用户明确授权后检查进程及 EXE 独占访问通过，cargo build --release --offline --locked 成功，Spine Runtime 158 条既有警告。等待用户验证后要求恢复，不自动恢复 1.1.8。

- 文件 / 产品版本 1.1.6；大小 18655744 字节。
- SHA-256：AD6DBCF37601DC8FBF30CF0A298816744AEAF30FEEDE2680FDAA6B2601724A28。
- 未运行本次程序，布局及更新流程待验证；非历史 1.1.6 发布产物，下方旧哈希仅代表历史状态。

---

# 解码器状态文案（2026-10-13）

按用户要求仍保持临时 1.1.6，等待验证后再恢复。视频解码就绪标签改为“FFmpeg 已安装”，提供七语言翻译；编译检查通过，未重新生成 EXE。本次文案及此前更新窗口高度修复均尚未包含在测试产物中。

---

# 软件更新窗口高度修复（2026-10-13）

当前源码临时保持 1.1.6。更新窗口已启用内容高度自适应，去除按钮下方默认高度造成的空白；编译检查通过，未重新生成 EXE，运行验证待完成。

---

# 临时 1.1.6 更新检查测试（2026-10-13）

本节优先于下方历史交接。按用户要求，Cargo.toml / Cargo.lock 及 target/release/unity_yaml_viewer.exe 当前均临时为 1.1.6，保留实际 1.1.8 开发功能（系统代理、独立弹窗、历史与布局改进、设置内联显示自动 / 手动检查结果）。等待用户更新检查完成后再恢复 1.1.8，不自动恢复。此产物不是历史 1.1.6 发布版；关于历史保留真实开发版本摘要。

- 构建前进程及文件独占检查通过，cargo build --release --offline --locked 成功；Spine Runtime 158 条既有警告。
- 文件 / 产品版本 1.1.6；大小 18655744 字节；SHA-256：A36B40AD71D9A8EC3BD9467B59BFA262ECE9DD7ABCC1C0BF933241A5AB9CC3DB。
- 未运行本次测试；详情在 docs/versions/1.1.8.md 记录，下方源码版本及旧产物描述仅代表历史状态。

---

# 自动检查结果保留（2026-10-13）

当前 1.1.8 源码自动检查也保留结果：无新版本显示最新版本提示，失败显示错误及链接；未检查不显示结果。关闭自动检查不清除已完成结果，自动发现新版本不主动弹窗。编译检查通过，运行验证待完成；未重新生成 EXE。

---

# 检查更新结果内联显示（2026-10-13）

1.1.8 源码将手动检查结果显示在设置按钮下方；最新版本不显示链接，失败才显示手动更新链接。新版本仍打开与 New 共用的更新窗口；下载 / 安装错误沿用提示。编译检查通过，运行验证待完成，未重新生成 EXE，下方构建不包含此次改动。

---

# 1.1.8 默认两版历史构建交接（2026-10-13）

本节优先于下方历史交接。最新 target/release/unity_yaml_viewer.exe 默认只展示 1.1.8 / 1.1.7，其余版本统一折叠，保留七语言历史。用户明确授权后检查进程及文件占用通过，cargo build --release --offline --locked 成功；Spine Runtime 保留 158 条既有警告。未运行本次程序，实际折叠交互及多语言显示待验证，未发布。

- 文件 / 产品版本：1.1.8；大小：18654208 字节。
- SHA-256：4698FBC7C27C238DDE4C2D18013681886B940E92D8C819CCE0899BBC31714429。
- 关于维护规则已加入 AGENTS.md；下方旧产物信息仅代表历史状态。

---

# 关于历史默认折叠修复（2026-10-13）

源码 1.1.8 默认只展示 1.1.8 / 1.1.7，其他版本统一在“查看更多历史”中展开。保留完整摘要和翻译。编译检查通过，运行验证待完成；未重新生成 EXE，下方构建不包含本次修复。

---

# 1.1.8 历史与布局修正构建交接（2026-10-13）

本节优先于下方历史交接。target/release/unity_yaml_viewer.exe 已包含关于窗口版本摘要补齐与七语言翻译、设置标签列固定宽度、关于窗口内容高度自适应，以及此前独立弹窗和系统代理等改动。用户授权后已检查无主程序进程、目标 EXE 独占访问通过；cargo build --release --offline --locked 成功，Spine Runtime 保留 158 条既有警告。未运行本次程序，多语言布局与历史显示待验证，未发布。

- 文件 / 产品版本：1.1.8；大小：18654208 字节。
- SHA-256：DDE5806A10D417D0C26BF4E4343E07E7DE16DF2B2424E7D7D1FE4160B377C004。
- 下方旧产物哈希及未构建说明仅代表历史状态。

---

# 关于窗口历史补齐（2026-10-13）

当前 1.1.8 源码已补齐关于窗口 1.1.3～1.1.7 摘要，并修正 1.1.8 条目，新增摘要提供七语言翻译。编译检查、翻译列数与重复键检查通过；未重新生成 EXE，下方旧产物不包含本次历史补齐及此前边距 / 关于高度调整。实际显示待运行验证。

---

# 多语言边距与关于窗口高度调整（2026-10-13）

当前源码 1.1.8 固定设置标签列宽，统一多语言右侧留白；关于窗口按内容自动调整高度，宽度可调整。cargo check --offline --locked --tests 通过，运行验证待完成，未重新生成 EXE；下方最新构建不包含本次调整。

---

# 1.1.8 独立弹窗构建交接（2026-10-13）

本节优先于下方历史交接。应用弹窗统一使用独立原生窗口（设置、关于、更新相关、加载进度、编辑确认 / 提示、颜色 / 渐变），可移出主窗口并在内容溢出时滚动。放弃编辑确认保留主窗口输入保护；无关闭状态的窗口仍通过原操作按钮处理。源码及 target/release/unity_yaml_viewer.exe 均为 1.1.8。

- 用户授权处理后直接编译；构建前无主程序进程且目标独占检查通过。cargo check --offline --locked --tests、cargo build --release --offline --locked、git diff --check 通过，Spine Runtime 保留 158 条既有警告。
- 文件 / 产品版本 1.1.8；大小 18660352 字节；SHA-256：389FD57E36E878D3DA0D4211DE030733F08773D936545BDEB22E72C8DC1CB70E。
- 未启动程序，多窗口关闭重开、颜色渐变编辑、语言主题、解码刷新、不同 DPI 布局待运行验证，未发布。下方旧产物说明仅代表历史状态。

---

# 1.1.8 最新布局构建交接（2026-10-13）

本节优先于下方历史交接。target/release/unity_yaml_viewer.exe 已重新编译，包含清空记录按钮靠右及中间滑条按本地化按钮宽度自适应调整。用户明确授权、构建前无主程序进程且目标 EXE 独占检查通过，cargo build --release --offline --locked 成功。Spine Runtime 保留 158 条既有警告。未启动程序，多语言布局待运行验证，未发布。

- 文件 / 产品版本：1.1.8；大小：18546176 字节。
- SHA-256：88A1156A1B94F41E930BFEA997843AC6CD5BAF71307594D8C86186F10CF51733。
- 下方同版本旧哈希及未构建说明仅代表历史状态。

---

# 最近记录布局修改（2026-10-13）

当前源码 1.1.8 已将清空记录按钮右对齐，并按本地化按钮实际宽度分配剩余滑条宽度。cargo check --offline --locked --tests 通过；未重新生成 EXE，下面的 Release 产物不包含本次布局修改。多语言运行验证待完成。

---

# 1.1.8 Release 构建交接（2026-10-13）

本节优先于下方历史交接。源码及 target/release/unity_yaml_viewer.exe 均为 1.1.8，包含最近记录设置与系统代理修复。用户明确授权编译，进程及目标文件独占检查通过，cargo build --release --offline --locked 成功；Spine Runtime 保留 158 条既有警告。未启动本次产物、未全面回归、未发布。用户此前确认临时 1.1.6 通过系统代理升级到线上 1.1.7 成功；最近记录设置运行验证待完成。

- 文件 / 产品版本：1.1.8；大小：18546176 字节。
- SHA-256：8FEED97E2E0D49CBCC8410FDACE9CC77BC4FD646472A9402927CD9ECCDC94FE7。
- 完整记录：docs/versions/1.1.8.md。

---

# 在线更新测试交接（2026-10-13）

本节优先于下方历史交接。当前源码为 1.1.8；此前生成的 target/release/unity_yaml_viewer.exe 是临时标记为 1.1.6 的测试程序，包含系统代理修复和最近记录设置，用于由用户验证升级到线上 1.1.7。cargo build --release --offline --locked 成功，构建前无主程序进程且占用检查通过。用户已确认系统代理联网及 1.1.6 → 线上 1.1.7 更新测试通过，并要求恢复 1.1.8；已核对 Cargo.toml / Cargo.lock 均为 1.1.8，未重新构建 1.1.8 EXE。测试产物不作为历史 1.1.6 或正式 1.1.8 发布产物。升级成功后程序会被线上 1.1.7 替换，其中不包含本轮 1.1.8 开发改动。

- 原始测试产物核对（更新前）：文件 / 产品版本 1.1.6，大小 18546176 字节，SHA-256：18F8BCBE3AA65CC609A5B5A3EF361C5C97DD5D8385311B79A6345E7D00EC007D。

---

# 1.1.7 发布准备交接（2026-10-13）

本节优先于下方历史交接。当前源码与已构建 EXE 均为 1.1.7；用户准备自行发布，尚未上传、创建发布标签或正式对外发布。

## 当前成果

- 版本：Cargo.toml / Cargo.lock 1.1.7；README、中英版本摘要、关于窗口与七语言更新条目已同步。
- 视频全屏图标、F11 / Esc、纯黑背景、上下约 50% 不透明度浮层，鼠标静止 1 秒后隐藏控件与指针。
- 三种视频缩放模式、自由缩放 5 个逻辑像素点击 / 拖动区分、全屏物理像素边界对齐、音视频空格播放控制。
- 音频峰值线宽 2 个物理像素，上升立即跟随、下降每秒 5 dB；用户后续未要求再降低速度。
- FFmpeg 检测读取最新用户 / 系统 PATH 与 WinGet 包目录；检测成功后关闭设置自动重试当前失败媒体页。用户重新安装后确认没有问题。

## 文件与产物

- 完整当前记录：docs/versions/1.1.7.md；对外发布说明：docs/releases/1.1.7.md。
- 发布目录：target/publish/v1.1.7，包含版本命名 EXE、SHA256SUMS.txt、release-notes.md；target 被 Git 忽略，换电脑要额外复制。
- 程序原输出：target/release/unity_yaml_viewer.exe。大小及 SHA-256 见下方本次产物核对。
- 本轮提交标题：发布 v1.1.7：完善音视频交互与 FFmpeg 安装体验。完整提交包含此前工作区的相关改动；用 git log -1 核对提交号。不自动推送或创建标签。

## 验证与限制

- cargo check --offline --locked --tests、Release 构建、git diff --check 通过，七语言列数核对通过；测试源码仅编译，未运行测试断言。本次没有启动应用或进行全面回归。
- 用户确认最近一次 FFmpeg 安装与关闭设置后的自动刷新；更早第一次安装失败缺少日志，不能声称所有安装问题均已解决。
- FFmpeg 仍为外部组件；全屏、不同 DPI、输入焦点、自动隐藏与峰值动画的全面回归仍待发布前核对。非整数缩放仍有插值，100% 沿用逻辑尺寸。
- 统一 Shader 渲染系统、粒子、场景整体动画、字幕渲染、HDR 输出与精确声卡时钟同步尚未实现。
- Spine Runtime 保留 158 条已有编译警告；不沿用 1.1.4 的 98 项测试结果作为本版验证结论。

## 发布步骤

1. 使用 target/publish/v1.1.7 的 EXE 做最后运行核对；如修改源码需重新授权编译、检查占用、构建并更新副本 / 哈希。
2. 推送确认过的提交并创建 v1.1.7 标签；发布 GitHub Release，使用 release-notes.md 作为说明并上传版本命名 EXE 与 SHA256SUMS.txt。
3. 确认 GitHub 附件提供 SHA-256 digest，核对附件名、架构、大小；源码 ZIP 不是更新包。在线更新器仅替换 EXE。
4. 只有实际上传与对外发布完成后才修改发布状态；当前文档与构建不代表已经发布。

## 工程规则

- 文本保持 UTF-8；当前版本用户可见改动同步维护 docs/versions/1.1.7.md。
- 生成 EXE 前必须取得用户明确授权，并重新检查进程和目标文件独占访问；不得自动关闭程序或换目录绕过占用。
- 设置最后两项固定为单个文件缓存撤销步骤、检查更新，顺序及相邻关系保持。

## 本次产物核对

- 文件版本 / 产品版本：1.1.7
- 大小：18547712 字节
- SHA-256：2D0FE14F4E1931E4320D0A4AC1F31402B29596FC30AA9F35C66492ADB9F2AAED

---

# 1.1.4 开发交接（2026-10-11）

本节优先于后面的历史交接。源码版本已升级到 1.1.4；尚未正式发布，本次版本修改未生成 EXE。已有可执行文件不能视为已包含新版本号。

- 相对 1.1.3 的功能与正式发布日志草稿记录在 docs/versions/1.1.4.md，CHANGELOG.md 提供各版本索引；后续发布 1.1.4 最终版时以此为基础完善发行说明。
- 后续每次新增功能、修复或改变用户可见行为，同步维护当前版本功能记录；具体约定见 AGENTS.md。
- 本轮包括紧凑右上角主题与 SVG 图标、GameObject 层级与可折叠组件 Inspector、最近 10 个文件菜单、脚本/图片标签与基础高亮（Shader、.lua.txt）、图片通道/居中/拖动/缩放/半透明比例提示、工程字体回退、MeshRenderer 和 SpriteAtlas 属性显示。
- 新增模块和 assets/icons 必须一起提交或迁移。保留所有现有未提交修改。
- AtlasCache 样本已成功解码，但具体缓存定位尚未确认；用户明确暂缓 Atlas 打包图预览。不要列为已实现功能，也不要删除 Unity 缓存。
- 正式生成 1.1.4 EXE 前仍需本次明确编译授权及占用检查；发布附件与 SHA-256 应在最终构建后重新准备，不沿用历史 1.1.3 哈希。

---
# 换电脑交接：1.1.3 与更新弹窗后续修正

交接日期：2026-10-10。以下总览优先于后面的历史记录；历史中的未实现、旧版本和旧显示方案可能已被后续修改取代。

## 当前状态与下一步

- 当前源码版本 1.1.3。当前 HEAD：c291ec1，提交标题为「* 更新1.1.3 支持部分Prefab静态预览,暂不支持Spine和3D对象」。
- 1.1.3 已正式编译过，发布副本已准备好；用户随后提供了 1.1.2 检测到 v1.1.3 的更新弹窗截图，说明版本检测已走通。是否已完成下载、覆盖、重启，以及任务栏启动，尚未确认。
- 最新更新弹窗修正还在未提交工作区，未重新编译进现有 EXE。下一台电脑应先带齐这些文件，再检查源码，获得新的明确编译授权后重新构建并更新发布副本和校验文件。
- 未提交文件：HANDOFF.md、src/main.rs、src/translations.tsv、src/updater.rs；未跟踪的新文件：src/release_notes.rs。仅拉取 Git 仓库无法带走这些改动，尤其不能漏掉 release_notes.rs。此次交接没有自动提交、推送或发布。

## 换电脑要带走什么

1. 推荐复制整个工程工作区，保留 .git 和所有未提交文件。若仅同步 Git，需要自行提交或另外复制以上五个文件。
2. target 是构建输出，不应假设 Git 会同步。要保留现有发行附件，请额外复制 target/publish/v1.1.3；否则在新电脑按规则重建。
3. 运行验证用 Unity 项目也需另外同步，包含 prefab、贴图及 .meta、脚本。只带 prefab 无法解析外部 GUID 图片引用。
4. 旧版 1.1.2 EXE 和原任务栏快捷方式环境是在线升级测试的重要条件；要验证任务栏固定项，最好在同一台已有固定项的电脑验证。
5. 软件配置位于 APPDATA/UnityYAMLViewer，包括打开标签、语言、主题、最后目录和更新偏好。路径依赖本机位置，换电脑后可能需要重新打开文件。LOCALAPPDATA/UnityYAMLViewer/open_requests 是运行时命令转交目录，不必迁移。

## 必须遵守的工程规则

- 文本文件保持 UTF-8。
- 生成 EXE 前必须取得用户对本次编译的明确授权；此前授权不代表换电脑后可自行重编译。
- 编译前重新检查 unity_yaml_viewer 进程和目标 EXE 的独占 ReadWrite 访问。占用时告知用户关闭，等待再次明确授权并重新检查。不得杀进程或换输出目录绕过检查。
- cargo check --offline、cargo check --offline --tests 可用于检查；后者只编译检查测试代码，不代表测试实际执行通过。
- 任务结束时未运行程序、未自动更新安装、未改变任务栏固定项。

## 已完成并进入此前 1.1.3 的功能

- Prefab 静态 2D 预览：SpriteRenderer 的原始贴图、切片、pivot、PPU、颜色、翻转及层级位置/旋转/缩放。Polygon Sprite 可用原图矩形近似显示。不支持 Spine 与 3D 对象。
- UI：Image 普通、九宫格和横向/纵向填充，RawImage，Text/TMP 近似静态文字；RectTransform 锚点布局，CanvasGroup 透明度。字体与富文本不保证完全一致；动态布局、遮罩、平铺和径向填充尚未完整支持。
- 所有根节点三轴 Scale 全为零时仅在预览按 (1,1,1) 回退；子节点零缩放不改。屏幕模式根 Canvas 使用参考尺寸及有效缩放。文件和 Inspector 保存值保持原样。
- UI 默认和适应窗口以参考范围居中。最终视觉规则为左下角、右上角两个灰色十字，四条贯穿线围住参考范围，不绘制独立矩形框；不同 pivot 下按两角定位。
- 预览点击选择 SpriteRenderer / UI Graphic，并同时显示所属 Transform / RectTransform。层级双击将节点及可见子图形居中，保持缩放，不编辑节点位置。
- 层级眼睛/手开关控制预览显示和可选状态，父节点影响子节点；仅本机视图状态，不写入 YAML。
- 列表支持独立属性 / 表格切换；数值支持聚焦后的左右拖动，已有编辑和预览刷新优化。
- 命令行可传多个中文、带空格或相对路径。Windows 已有窗口时用独占锁和文件队列转交请求，切换标签并请求激活窗口；无参数再次调用激活已有窗口。

## 未提交的更新弹窗修正

- src/release_notes.rs：识别发行说明中的 HTML img src 和 Markdown 图片语法，后台 HTTPS 加载，等比例适配显示；失败提供原图链接。下载限制 8 MiB，尺寸限制 8192，解码分配限制 64 MiB。这是图片识别，不是完整 Markdown/HTML 渲染器。
- src/updater.rs：新增图片状态，切换发行版本时清空；page_url 使用固定项目 URL 和编码后的 tag 路径。
- src/main.rs：更新 / 取消按钮 120x36 居中；确认弹窗固定 320 宽、说明和未保存路径换行、确认 / 取消按钮 120x36 居中。
- 发行说明弹窗以及应用内检查/下载/安装启动失败消息提供「打开发布页面，手动更新」；已知版本打开指定 tag，否则打开 latest。后台安装脚本失败的系统 MessageBox 尚未增加可点击链接。
- src/translations.tsv：补充相关七语言文本。行必须保持七列。
- 用户截图来自旧版 1.1.2。新版改动无法改变已经运行的旧版更新弹窗；新版安装后才会影响未来更新提示。

## 构建输出与发布

现有构建尚未包含上面未提交的弹窗改动：

- 原输出：target/release/unity_yaml_viewer.exe。
- 发布附件：target/publish/v1.1.3/UnityYAMLViewer-v1.1.3-windows-x64.exe。
- 大小：13264896 字节。
- SHA-256：1aee00e31e58450e6fcb6b5d7d621c14aa7f26e561c3c1ba0b097c0fe5a34a40。
- 同目录有 SHA256SUMS.txt 和 release-notes.md。重新编译后必须重新复制发布附件并计算哈希；旧哈希不能沿用。
- 发布说明：支持 Prefab 预览，目前仅支持 2D，Spine 和 3D 对象暂不支持。
- 标签 v1.1.3，附件名称需符合上述命名或 unity_yaml_viewer.exe。更新源：https://api.github.com/repos/EkyoZZ/UnityYAMLViewer/releases/latest。
- 当前安装代码使用 current_exe() 原路径覆盖，保留原文件名，不按发行附件改名。任务栏快捷方式理论上保留目标路径；若原名包含版本号，名字仍会保留旧版本数字。实际固定项仍需运行验证。
- 升级会校验附件大小、GitHub digest SHA-256 和 PE 架构，下载后需用户确认，未保存改动会阻止安装；后台等待旧进程退出、备份、覆盖和重启。

## 验证状态与建议顺序

已通过多次 cargo check --offline，早期功能也通过 cargo check --offline --tests；没有实际执行测试程序。更新说明图片尚未通过在线加载或窗口视觉验证。GitHub 网络在本次工具环境不可用，不能据此断言用户电脑不可访问。

新电脑建议：

1. 检查上述未提交文件都存在，运行编译检查与 git diff --check。
2. 核对确认窗换行、按钮布局、图片加载失败入口；获得授权并完成占用检查后构建最新版。
3. 用 1.1.2 实测检测 v1.1.3、下载/哈希验证、取消、未保存阻止、确认、覆盖、重启、关于版本显示和任务栏启动。截图目前仅确认检测及弹窗出现。
4. 用包含新修正的程序检查后续发行说明，验证 HTML 图片、Markdown 图片、中文文本、宽图缩放、加载失败、两个弹窗的按钮居中。1.1.3 同版本不能触发自身更新，可使用后续实际发行版测试；不要误称旧版弹窗已经修复。
5. 若 1.1.3 已正式发布，是否替换附件或发布后续补丁版本由用户决定，不擅自更改线上附件或版本。

## 样例及关键文件

实际样例是 C:/Git/g003_client/Assets/Res/Prefabs/UI/Panel/ui_tips_panel.prefab，注意是 g003_client；之前误用 q003_client 导致无法读取。根 Canvas RenderMode=1，根 Scale=(0,0,0)、SizeDelta=(0,0)、Pivot=(0,0)，参考分辨率 864x1536，子 CanvasGroup alpha=1。两张图片位于 Res/Textures/UI/BoardV2/ui_boardv2_lucky_word.png 和 ui_boardv2_lucky_super_word.png。用户最新截图已显示图片文字及双十字参考范围，仍提示四项不支持/不可见，需要按详情判断，不应直接忽略。

关键源码：src/static_preview.rs、src/ui_preview.rs（渲染/布局），src/hierarchy_controls.rs（节点开关），src/command_line.rs（启动参数/转交），src/script_properties.rs 和 src/editing.rs（属性/编辑），src/updater.rs 与 src/release_notes.rs（更新），src/main.rs（窗口和交互）。

---

# 历史工作记录

## 2026-10-10 更新弹窗补充调整

确认更新弹窗固定 320 宽，说明及未保存路径换行，确认 / 取消按钮 120x36 居中。发行说明弹窗新增发布页超链接，更新消息弹窗（含下载和安装启动失败）也显示入口；已知版本链接到项目 releases/tag/<tag>，无版本时链接到 releases/latest。URL 固定项目域名并按路径段编码 tag。外部安装脚本自身失败的 Windows MessageBox 暂沿用旧提示。图片说明渲染和按钮修复仍未重新编译到发布 EXE，现有发布副本为之前的 1.1.3。cargo check --offline 已通过。

## 2026-10-10 更新弹窗图片和按钮修复（1.1.3 未重新构建）

新增 release_notes 模块解析 Release 说明里的 HTML img src 和 Markdown 图片语法，后台 HTTPS 加载并限制 8 MiB 下载、8192 尺寸及 64 MiB 解码，等比例适配说明宽度，失败显示提示和原图链接。更新 / 取消按钮统一 120x36 并居中，下载中布局一致。切换发行版本时清除图片缓存。cargo check --offline 通过，尚未重新生成发布附件。注意截图由旧 1.1.2 渲染，新版修复无法改变已发布旧程序的弹窗；需更新后才能用于后续版本说明。

## 2026-10-10 正式编译 1.1.3 完成

用户明确授权正式编译并准备自行发布。进程及目标 EXE 独占访问检查通过，cargo build --release --offline 成功（1.1.3）。原输出 target/release/unity_yaml_viewer.exe；发布副本 target/publish/v1.1.3/UnityYAMLViewer-v1.1.3-windows-x64.exe，附 SHA256SUMS.txt 和 release-notes.md。尚未上传或发布 GitHub Release，1.1.2 到 1.1.3 在线升级及任务栏快捷方式仍待实测。

## 2026-10-10 版本升级到 1.1.3

按用户要求更新 Cargo.toml 和 Cargo.lock 的应用版本为 1.1.3。关于窗口新增 1.1.3 更新内容：支持 Prefab 预览，目前仅支持 2D，Spine 和 3D 对象暂不支持；在线更新历史明确归到 1.1.2。README 中英当前版本与新增更新说明同步，应用说明补齐七语言。cargo check --offline 与 git diff --check 通过。未生成 1.1.3 EXE，现有 release EXE 仍为先前 1.1.2。

## 2026-10-10 最新 Release 构建（UI 双十字范围）

用户明确授权后，通过进程及目标 EXE 独占访问检查，cargo build --release --offline 成功。版本 1.1.2，输出 target/release/unity_yaml_viewer.exe。UI 参考范围不再绘制独立矩形，左下角和右上角各绘制灰色贯穿十字，四条辅助线围出参考范围，按范围两角定位而非固定原点，支持不同 Pivot。未自动启动或验证交互画面。

## 2026-10-10 UI 参考矩形改为右上角十字辅助线

按用户最新截图和补充要求，去掉 UI 参考范围闭合矩形，改为参考范围右上角的横竖贯穿预览辅助线，与原点十字使用同样灰色。参考范围仍用于默认居中与适应窗口，辅助线同步尺寸、缩放和平移。cargo check --offline 通过，未生成新版 EXE。

## 2026-10-10 最新 Release 构建（根 Canvas 空白修复）

用户明确授权后重新通过进程及 EXE 独占访问检查，cargo build --release --offline 成功，版本 1.1.2，输出 target/release/unity_yaml_viewer.exe。包含屏幕模式根 Canvas 参考布局、根节点全零 Scale 预览回退 (1,1,1)、独立 UI 参考框及不可见原因诊断。未自动启动程序，实际画面待用户验证。

## 2026-10-10 根节点零缩放预览回退

按用户要求，在公共 local(doc, root) 变换计算中，根节点 LocalScale 三轴全部为零时仅预览回退到 (1,1,1)。适用于普通 Sprite、RectTransform 和世界 Canvas 根节点；非零根缩放及子节点零缩放保持原值，不修改 YAML 或 Inspector 显示值。新增根/子零缩放区别的回归检查，cargo check --offline --tests 通过，未生成 EXE，未执行运行验证。

## 2026-10-10 ui_tips_panel 空白预览根因修复

实际文件位于 C:/Git/g003_client/Assets/Res/Prefabs/UI/Panel/ui_tips_panel.prefab（此前路径 q003_client 不存在）。根 Canvas RenderMode=1，根 RectTransform LocalScale=(0,0,0)、SizeDelta=(0,0)、Pivot=(0,0)，CanvasScaler 参考尺寸 864x1536，子 CanvasGroup alpha=1。零根缩放将全部图形压为零面积。新增 seed_screen_canvases 为启用且激活的屏幕模式根 Canvas 预设布局，参考尺寸作为大小、归一化根缩放为 1，保持根旋转/pivot、子节点原始变换，不改文件；世界空间 Canvas 保持原逻辑。参考框改为独立参考平面，不受活动和缩放影响。跳过图形新增布局、尺寸、零面积、透明度诊断。两张引用图片 GUID 已在 Res/Textures/UI/BoardV2 下匹配 lucky_word 和 lucky_super_word。新增屏幕模式零缩放回归检查，并验证世界模式不归一化（仅编译检查，不执行）。尚未生成新 EXE 或验证运行画面。

## 2026-10-10 最新 Release 编译完成

用户关闭占用程序并再次明确授权后，重新通过进程及目标 EXE 独占访问检查，cargo build --release --offline 成功。版本 1.1.2，输出 target/release/unity_yaml_viewer.exe；包含命令行文件打开及现有窗口转交、列表属性 / 表格切换、双击层级节点居中、UI 参考尺寸灰色边框及参考范围默认居中。未自动启动程序，交互效果仍待实际运行验证。

## 2026-10-10 UI 参考范围边框和默认居中

UI 预览以首个根 RectTransform 的 pivot 和矩阵放置参考尺寸矩形，使用与十字轴线一致的灰色线条。默认视图及适应窗口以参考矩形的边界中心和尺寸计算，超出参考范围的图形不影响默认中心或缩放；非 UI 保留原图形边界算法。边框同步参考尺寸、缩放和平移，双击节点仍通过平移居中目标。cargo check --offline 通过，未生成 EXE 或运行验证。

## 2026-10-10 双击层级节点居中预览

GameObject 和组件标签双击会打开静态预览并请求定位所属节点及可见子图形的联合边界中心。支持 SpriteRenderer、UI Image、RawImage 和 Text/TMP；保持当前缩放，只调整预览平移，不编辑 Transform 或 YAML。目标集合沿 Transform/RectTransform 子层级构建，有环时集合增长终止。纹理尚未加载时最多等待 10 秒，无可见图形不改变视图。cargo check --offline --tests 通过，未生成新版 EXE，未运行交互验证。

## 2026-10-10 Inspector 列表属性 / 表格切换

在 typed_field_inner 的可表格化数组及 List 列表中增加属性 / 表格切换，默认保留表格。各列表按 UI ID 独立记忆当前会话选择；属性模式按索引折叠展开各元素并逐字段显示，复用原 typed_field 和编辑 with_row 范围，因此类型控件、引用跳转、编辑及还原沿用现有逻辑。表格宽度、滚动和冻结表头状态保留。原始列表 YAML 仍可展开，packed 数据和无法表格化的复杂嵌套结构沿用原显示。新增七语言按钮翻译。cargo check --offline --tests 通过，未生成 EXE 或运行验证。

## 2026-10-10 命令行打开及 Windows 单窗口转交

新增 src/command_line.rs，读取所有文件路径参数（绝对化及规范化），启动恢复标签后打开传入文件。Windows 使用 LOCALAPPDATA/UnityYAMLViewer/open_requests 下独占 instance.lock 文件锁及原子 JSON 请求文件队列，现有窗口每 250ms 接收请求、打开标签并请求恢复和聚焦窗口；再次无参数调用仅激活窗口。锁随窗口释放，转交时原窗口退出可接管，5 秒未响应显示错误。非 Windows 仅支持启动路径参数。新增直接依赖 serde_json（已有缓存）。已完成 cargo check --offline；未生成新版 EXE，未运行验证。旧版窗口必须关闭后首次启动新版。

## 2026-10-10 最新 Release 构建完成（UI Prefab 预览）

用户明确授权编译后，已通过进程和目标 EXE 独占访问检查，并完成 cargo build --release --offline。版本 1.1.2，输出 target/release/unity_yaml_viewer.exe。包含 UI Image、九宫格、RawImage、Text/TMP 近似静态预览及 Graphic 点击选择；字体、动态布局和遮罩等限制见后续实现记录。未启动程序，尚未进行实际 UI Prefab 运行验证。

## 2026-10-10 UI Prefab 首批静态预览（未重新构建）

用户明确要求支持 UI Prefab，并追加 Text/文本框显示；接受字体效果暂不完全一致。新增 ui_preview.rs：识别 uGUI Image/RawImage/Text 与 TMP，计算 RectTransform 锚点、父尺寸、sizeDelta、anchoredPosition、pivot、TRS，按 m_Children 兄弟顺序建立 UI 绘制/点击顺序，Canvas 启用及 CanvasGroup alpha 继承。根尺寸缺失优先 CanvasScaler 参考分辨率，默认 1280×720；预览工具提供 UI 参考尺寸调整。

static_preview.rs 支持 Image Simple/Sliced（meta Border、PPU/Canvas reference PPU/multiplier、Fill Center、尺寸小于边框时等比压缩）、线性 Filled、RawImage UVRect，空 Sprite 白色矩形及 Unity 内置 Sprite 颜色矩形近似并提示。Text/TMP 使用系统字体绘制内容、字号、颜色、对齐、换行与旋转，基础富文本标签剥除；输入框显示其子 Text/TMP 内容。文字与图像按相同 UI 层级顺序绘制/命中，点击选择 Graphic，眼睛/手继承继续生效，Sliced 选中只绘制一圈矩形边框。

main Inspector 对 UI Graphic 联合显示所属 RectTransform，script_properties.rs 增加已知 uGUI 常见字段的编辑，不依赖 package 脚本成功解析；显示名识别 Image/RawImage/Text/TMP。暂存修改经现有 rendered 缓存实时更新。

限制：Tiled、径向 Filled、Mask/RectMask2D 裁剪、LayoutGroup/ContentSizeFitter 等动态布局、嵌套 Prefab、精确 TMP SDF/字体材质/富文本特效未实现；文字非均匀缩放及倾斜透视仅近似。没有 Unity 环境或用户实际 UI 样本，尚未运行界面验证。cargo check --offline --tests 及空白检查通过，锚点/九宫格/文字测试仅编译，未执行断言，未重新生成 EXE。版本仍 1.1.2；构建须明确授权并检查占用。

## 2026-10-10 预览点击目标改为渲染组件（未重新构建）

按用户最新要求，预览点击 Sprite 改为选择 SpriteRenderer 的 fileID，Inspector 显示 Sprite 属性并保留已有所属 Transform 联合显示，Hierarchy 定位对应组件；选中轮廓随渲染组件同步。预览命中结果携带渲染组件 ID，为后续 UI Image 等 Graphic 选择沿用同一约定。当前 UI 图形渲染尚未实现，不能声称已支持 UI 预览/点击。尚未重新生成 EXE。

## 2026-10-10 最新 Release 构建完成（预览点击选中）

用户明确授权可以进行编译；unity_yaml_viewer 进程检查和目标 EXE 独占读写检查通过。cargo build --release --offline 成功（15.12 秒），target/release/unity_yaml_viewer.exe 为 1.1.2，已包含预览点击 Sprite 选择所属 Transform/RectTransform、透明像素和禁选过滤、层级定位与选中轮廓。尚未启动此构建验证预览点击及重叠选择交互，测试断言未执行，未提交或发布。

## 2026-10-10 预览点击选择 Transform（未重新构建）

用户指出预览应能点击图层选中所属节点 Transform，实际位置修改仍仅通过编辑模式的属性窗口进行，无需预览拖动修改对象。已将画布 Sense 改为 click_and_drag，单击按绘制顺序逆序命中 Sprite 矩形，逆变换处理旋转/镜像并检查源图 alpha，跳过透明像素与手图标禁选对象；返回所属 Transform/RectTransform fileID，由 main 同步 Inspector 属性页及 Hierarchy 展开定位，清除搜索过滤。选中的 Transform 图形显示细蓝色矩形轮廓。拖动仍只平移预览，不改变对象位置。

纹理缓存保存 alpha 字节以命中测试，缓存预算按每像素 5 字节统计。新增旋转/镜像/退化矩形命中测试源码，cargo check --offline --tests 和差异空白检查通过，测试断言未执行，尚未运行预览点击/重叠/禁选交互或重新生成 EXE。

## 2026-10-10 最新 Release 构建完成（数值拖动及性能优化）

用户明确授权进行编译，unity_yaml_viewer 进程与目标 EXE 独占读写检查通过。cargo build --release --offline 成功（9.99 秒），target/release/unity_yaml_viewer.exe 为 1.1.2，包含数值框聚焦后水平拖动、Shift/Ctrl 速度调整、拖动合并撤销、暂存修改实时预览、减少层级 YAML 重复解析及文件检查，以及无边框预览入口和紧凑层级间距。尚未启动此构建验证数值拖动、输入、撤销和实际流畅度，测试断言未执行，未提交或发布。

## 2026-10-10 数值框拖动与编辑性能优化（未重新构建）

用户要求数值编辑更流畅，并在聚焦输入框后按住左键左右拖动改值，保留文本输入、不使用滑条。已在 editing.rs 的通用数值及向量分量 TextEdit 接入水平 scrub：整数默认每像素 1，浮点每像素 0.1；Shift 慢调、Ctrl 快调；沿用类型/范围验证，单次拖动 change_grouped 合并一次撤销，失焦/Enter 文本提交保持原有行为。Euler 拖动仍转回四元数；超出 f64 精确整数范围的 64 位整数保留键盘输入。向量输入 ID 不再随 session revision 变化。

卡顿静态排查发现 node_label 对每个组件/对象反复调用 document_text，经 controller_source 完整解析 YAML；已仅在 GameObject 名称时读取已知文档范围，避免每个节点解析全文。parse_unity_yaml 正则改 OnceLock 缓存。预览文件 metadata 检查降为每秒一次。预览此前读取原始 documents，已改读取 Session.rendered 并缓存解析结果，确认文本/拖动修改实时反映到图形且不修改源 offsets。

另有尚未构建的 UI 微调：预览按钮无底色无边框、绘制细线左右箭头，悬停浅背景；左侧图标保留宽度 30，去掉额外 4px 留白，GameObject 树缩进改 14px。

cargo check --offline --tests 与差异空白检查通过。新增暂存向量预览/原始范围不变/单次撤销测试仅编译，未执行断言；拖动行为、实际流畅度、数字键盘输入尚未运行验证，未重新生成 EXE。后续构建仍须明确授权并检查进程和 EXE 占用。

## 2026-10-10 最新 Release 构建完成（预览修正）

用户明确授权可以进行编译；unity_yaml_viewer 进程检查与目标 EXE 独占读写检查通过。cargo build --release --offline 成功（10.26 秒），target/release/unity_yaml_viewer.exe 为 1.1.2，包含图标左侧固定两列及缩小、预览展开/收起箭头、灰色坐标轴、预览问题详情、Polygon Sprite 矩形兼容和 Hierarchy 双轴滚动黑条修正。尚未启动此构建验证两棵树恢复、图标布局或黑条消失，测试断言未执行，未提交或发布。

## 2026-10-10 层级/预览之间间歇黑条排查（未重新构建）

用户截图显示层级与预览之间偶发黑色竖条。检查 egui 0.31 SidePanel/ScrollArea 源码发现：Hierarchy 使用仅纵向 ScrollArea，长名称/深层缩进使非滚动轴内容宽度增大，Frame/SidePanel 按内容实际宽度推进下一个面板，但 SidePanel 仍裁剪于配置宽度，因而两面板之间可能留下未绘制区域并露出默认黑色窗口底色。将 Hierarchy 改为双轴 ScrollArea 并指定独立 ID，使长名称通过横向滚动查看，视口宽度保持面板约束。实际旧 EXE 黑条尚未运行复现/验证修复，未重新生成 EXE。

## 2026-10-10 Polygon Sprite 矩形预览兼容（未重新构建）

用户补充缺失树使用多边形轮廓，应仍可按矩形预览。检查发现 region 仅支持 spriteMode 1/2，直接拒绝 Unity Polygon 模式 3。已将模式 3 与 Single 一样按完整源图矩形、spritePivot/Pixels Per Unit 绘制，忽略 outline/physicsShape 的网格裁剪，保留图像 alpha。不修改资源导入设置。Multiple/Tight 已按 rect 取图，不依赖多边形轮廓。

新增 Polygon 带 outline/physicsShape 及自定义 pivot、Multiple/Tight 带 outline 的测试源码，仅做编译检查；尚未取得用户树资源验证实际 spriteMode，因此这是已修复的明确兼容漏项，不能断言两棵树已实际验证恢复。未重新生成 EXE。

## 2026-10-10 预览布局与缺失资源诊断调整（未重新构建）

按用户截图将眼睛/手缩至 15 宽按钮，放在 Hierarchy 左侧固定两列，树箭头及名称在独立缩进区域，不再随节点缩进挤占名称；预览按钮加入 ◀（展开中）/▶（收起）箭头，坐标轴改为低对比灰色。增加可展开预览问题详情，显示对象/纹理路径/fileID 与 GUID 缺失、绘制模式不支持、解码失败或切片无效等原因。

用户截图两棵树未显示且报 4 项缺失/不支持；当前环境无法读取 C:/Git/q003_client 示例工程，因此尚未确认这两棵树的实际失败原因，不得声称已修复树渲染。需提供对应资源或由用户查看新版问题详情。源码编译检查通过，尚未重新生成 EXE，后续构建仍须明确授权并检查占用。

## 2026-10-10 最新 Release 构建完成

用户明确授权进行编译，构建前未发现 unity_yaml_viewer 进程，目标 EXE 当时不存在。cargo build --release --offline 成功（18.21 秒），生成 target/release/unity_yaml_viewer.exe，版本 1.1.2，包含静态 Prefab Sprite 组合预览、Sprite/Transform 联合 Inspector 及眼睛/手父子继承开关。尚未启动验证界面或执行测试断言，未提交或发布。

## 2026-10-10 层级可见性与选择开关（未生成 EXE）

GameObject 节点前新增绘制的眼睛/手图标，开启与斜线禁用状态、悬停说明支持七语言。眼睛控制静态预览是否渲染，手控制层级节点与其组件是否允许选中；父节点关闭会沿 Transform/RectTransform 层级对子节点生效，子节点本地偏好独立保留，父节点恢复后继续按子节点本地开关生效。禁选当前对象或祖先会清除当前选择，展开箭头与图标仍可操作。开关不修改 Unity 的激活状态、Renderer Enabled 或源 YAML。按文件在本次打开会话中隔离，关闭标签清除。

新增 `src/hierarchy_controls.rs`（状态、父级继承、绘制图标及测试源码），`main.rs` 接入自定义层级标题和选择限制，`static_preview.rs` 读取有效可见性过滤 Sprite。`cargo check --offline --tests` 通过，测试断言未运行，未生成 EXE、未验证界面。

用户询问 Spine：当前预览不支持其动态 MeshRenderer 网格。将来需解析 skeleton JSON/binary、atlas/纹理、皮肤和附件并接入兼容运行时/骨骼网格计算；不需要安装 Unity/Spine 编辑器本身。当前没有加入 Spine 渲染实现。

## 2026-10-10 静态 Prefab 预览首批实现（未生成 EXE）

用户确认以整个 Prefab 为原点，按层级 Transform/RectTransform 的坐标、缩放、旋转构建 Sprite 静态组合；选中 SpriteRenderer 时同时显示所属节点的 Transform 属性。

新增 `src/static_preview.rs`，XY 正交投影，根位置归零，保留根缩放和旋转；父子完整 TRS 矩阵累积，绘制普通 SpriteRenderer，包含 Sprite 裁剪、pivot、Pixels Per Unit、颜色、Flip X/Y、启用及对象激活状态、Sorting Layer 索引与 Order。通过现有 GUID 索引定位源纹理与 meta；现代 internalID 与旧 name/fileID 映射均可定位切片。图像后台解码，最多两项同时加载，限制尺寸、分配和缓存总量，纹理及 meta 时间戳变更时重新加载。

Prefab 含非空 Sprite 引用时在 Inspector 标题前出现预览按钮；展开/收起、可拖动分隔线、展开隐藏属性类型列，支持适应窗口、滚轮缩放及拖动平移。选中 SpriteRenderer 时，Transform/RectTransform 折叠组与 Sprite 属性共用滚动区；编辑分别发布对应文档范围，沿用撤销及保存，预览随已确认暂存修改刷新。

限制：尚未展开嵌套 Prefab/variant；仅 Simple 绘制模式，Sliced/Tiled 跳过并提示；不还原自定义 Shader、材质、SpriteMask、SortingGroup 或 Unity 透明排序。RectTransform 使用序列化 Local TRS，不计算 Canvas/anchor 布局；暂不渲染 UI Image/Text。源图支持 PNG/JPEG/TGA/BMP/WebP，无法解码或切片定位失败会计入缺失/不支持提示。

版本保持当前 1.1.2。`cargo check --offline --tests` 与差异空白检查通过，新增变换/循环父引用/切片边界测试仅编译，未执行断言。尚未生成 EXE、运行界面或验证真实工程样本，未提交或发布。后续生成 EXE 必须重新获得明确授权并先检查进程与目标文件占用。

# Unity YAML Viewer 交接：1.1.1 收尾 → 静态图形预览

交接日期：2026-10-10。工程：`C:\Git\UnityYAMLViewer`。

最新构建完成：用户明确授权“可以编译”，程序进程及目标 EXE 独占读写检查通过，`cargo build --release --offline` 成功（9.98 秒）。当前 1.1.2 的 `target/release/unity_yaml_viewer.exe` 已包含撤销数字框左侧对齐及滑轨占满剩余宽度、更新结果弹窗宽度 260 且保留原有 16 / 20 / 10 留白。尚未运行此次构建验证显示效果。下面未构建说明为历史记录。

提示尺寸修正：用户要求保留上下留白，更新结果弹窗恢复 16 / 20 / 10 的上 / 中 / 下间距，仅保留宽度 260 的调整。尚未重新生成 EXE。

最新未构建提示尺寸调整：用户反馈更新结果弹窗过大，将内容宽度从 360 缩至固定 260，上 / 中 / 下留白从 16 / 20 / 10 缩至 10 / 14 / 6，保留文字和 112×34 确定按钮居中，长提示仍换行。尚未重新生成 EXE。

最新未构建微调：撤销步数使用右列内从左至右布局，独立固定 40 宽数值框贴齐右列左边缘，隐藏滑块自带数值框并把剩余宽度全部分配给轨道；数值仍限制 50～1000，并保持设置持久化和编辑会话撤销上限更新。尚未重新生成 EXE。

最新构建完成：用户明确授权“可以编译”，程序进程与目标 EXE 独占读写检查通过，`cargo build --release --offline` 成功（9.29 秒）。1.1.2 的 `target/release/unity_yaml_viewer.exe` 已包含更新结果提示文字 / 确定按钮居中，以及设置右列统一宽度、复选框多语言换行和检查更新按钮独立一行。尚未运行此次构建验证显示效果。下面未构建说明为历史记录。

最新未构建排版调整：更新结果提示文字按整行居中，确定按钮在完整宽度行内显式计算居中矩形，保持 112×34；设置右列关于按钮、语言下拉、主题分段及检查更新按钮统一 208 宽，检查更新按钮单独一行，启动检查复选框使用 Wrap 模式支持多语言。尚未重新生成 EXE。

最新构建完成：用户明确授权“可以进行编译”，Get-Process 进程检查和目标 EXE 独占读写检查通过，`cargo build --release --offline` 成功（9.29 秒）。当前 `target/release/unity_yaml_viewer.exe` 为 1.1.2，包含统一滑块样式、设置多行内容整体居中、更新提示弹窗加宽和确定按钮放大居中。尚未启动此构建进行视觉及更新替换验证；下面未构建说明为历史记录。

最新未构建样式修改：统一普通滑块为 `theme::slider(ui, enabled, slider)`，设置撤销步数、MonoBehaviour Range 属性（含只读禁用状态）、缩放及颜色通道全部复用。轨道灰色提高对比度，启用态蓝色填充 / 描边，禁用态提供独立的清晰滑块颜色；局部作用域避免影响按钮和输入框。删除原有重复样式，保留数值范围和编辑权限。`cargo check --offline` 与差异空白检查通过，未重新生成 EXE，未运行进行视觉验证。

最新未构建界面修改：撤销与更新右侧多行内容通过 `settings_group` 缓存实际组高度，让网格以整组高度和左侧标签垂直居中对齐；高度变化时请求重新布局，兼容语言变化及更新检查状态。检查更新结果提示弹窗最小宽度 360，增加上下留白，“确定”按钮 112×34 并居中。`cargo check --offline` 与差异空白检查通过，尚未生成此次修改的 EXE 或运行验证。

最新构建：用户再次明确要求“进行编译”，Get-Process 进程检查及目标 EXE 独占读写检查均通过，`cargo build --release --offline` 成功（9.01 秒）。`target/release/unity_yaml_viewer.exe` 为 1.1.2，已包含下述设置两列布局及撤销说明间距调整。尚未启动此构建进行界面验证。下述“尚未重新生成 EXE”为此次构建前记录。

最新界面调整（在 1.1.2 构建之后，尚未重新生成 EXE）：设置窗口从 332 加宽至 348，右列从 192 加宽至 208；撤销滑块和说明合并为同一右列单元，间距 4；检查更新加入原有两列设置网格，左列标签对齐，右列纵向放启动自动检查复选框、检查按钮及检查状态。`cargo check --offline` 与差异空白检查通过。重新生成 EXE 仍须用户明确授权和占用检查。

## 最新源码：1.1.2 在线更新（尚未生成 EXE）

后续构建状态（2026-10-10）：用户明确要求“编译”，目标 EXE 独占读写检查通过，CIM 进程查询不可用后改用 Get-Process 补查确认没有 Viewer 进程；`cargo build --release --offline` 成功（38.22 秒）。最新 `target/release/unity_yaml_viewer.exe` 已包含 1.1.2 在线更新及此前调色板修改。尚未启动新版进行交互或替换重启验证。下面“未生成 EXE”描述是本次构建前的历史状态。

用户指定在线更新为 1.1.2 主要更新，Cargo 版本已升至 1.1.2。新增 `src/updater.rs`：GitHub 最新正式 Release 检查、后台下载、大小 / 必须提供的 SHA-256 digest / PE 架构校验，Windows PowerShell 等待当前进程退出后备份、替换及重启，失败尝试恢复并显示错误及备份路径。支持当前发布命名 `UnityYAMLViewer-v版本-windows-x64.exe`，以及通用 `unity_yaml_viewer.exe`；更新仅替换单个 EXE。

设置底部加入默认开启并持久化的启动检查及手动检查。后台发现新版本后设置前显示红色 New，点击显示发行说明；手动检查最新版提示并清除 New。下载进度、取消下载、保存提醒和二次确认已接入；任何编辑会话有未保存修改时禁用确认更新，可取消并保存后再确认。关于界面、七语言文案和 README 已补充 1.1.2 更新记录。

已实读本仓库 Releases API，当前最新 v1.1.1，附件名称与 digest 字段符合要求。最终 `cargo check --offline`、`git diff --check`、翻译七列及重复键检查通过。未生成 EXE、未运行新程序、未实际执行替换重启测试、未发布或提交；现有 1.1.1 EXE 不含更新器，首次升级至 1.1.2 须手动安装。后续生成 EXE 仍须明确授权并先检查程序占用。保留已有未提交编辑修改。

## 最新源码追加：动画颜色调色板（尚未构建）

用户反馈编辑模式的动画 RGBA 色块无法点击编辑。已接入既有 `color_property::show` 调色板，当前时刻 R/G/B/A 均有实际关键帧时可点击，编辑通过 `editing::set_animation_values` 原子批量修改各分量及对应曲线副本，支持撤销与保存。只读模式调色只用于预览；分量关键帧不齐时色块仍只预览，不隐式新增关键帧。`cargo check --offline` 通过，**现有 EXE 尚未包含此次调色板修改**。后续构建需要用户明确授权并检查占用。下面“无待构建修改”是此次追加之前的历史构建记录。

## 最新追加修改及构建状态

2026-10-10，用户再次明确授权，程序进程及 EXE 占用检查通过，`cargo build --release --offline` 成功。版本保持 1.1.1，最新 `target\release\unity_yaml_viewer.exe` 已包含以下追加修改，无待构建的已知源码修改：

- End 标签文字与 35、45 等普通刻度数字处于同一高度，40 / 41 等结束帧均一致；保留文字在色块内居中。
- 动画 RGB / RGBA 预览复用 `src/color_property.rs::paint_swatch`：上方 RGB 色带、底部 4px 黑底白色 Alpha 条，与材质颜色样式一致。只有 A 分量时继续只显示数值，不绘制颜色。

最新 EXE 尚未运行做交互回归，测试断言仍未执行。后续构建依然需要明确授权和占用检查。

## 当前结论

用户准备封存 1.1.1，在新窗口开始「静态图形预览」。用户最新明确要求：版本号保持 1.1.1，不升级到 1.2.0；这条要求覆盖之前的阶段命名及升级建议。静态预览尚未开始实现。

**1.1.1 最终 release 构建已完成。** 用户明确授权后，检查进程及 EXE 占用通过，执行 `cargo build --release --offline` 成功（2026-10-10）。`target\release\unity_yaml_viewer.exe` 已包含最后的独立分量选择 / 拖动修复。尚未运行最终 EXE 做交互回归，也未执行测试断言；没有 Git 提交、标签或发布。

## 必须遵守

- 先阅读工程 `AGENTS.md`，所有修改保持 UTF-8。
- 必须获得用户明确确认才可生成可执行程序。普通修改、封版本、交接请求不自动授权 `cargo build/run/install`、测试程序构建或打包。
- 构建前检查 `unity_yaml_viewer` 进程，以及目标 EXE 的独占文件访问。被占用时告知用户关闭，等待再次明确确认后重新检查。不得自动结束进程或改输出路径绕过占用。
- 可以执行 `cargo check` 或 `cargo check --tests`，但这些只检查编译，不执行测试断言。
- 当前工作区有大量未提交修改及未跟踪文件，包含之前所有工作。不得清理、回滚或覆盖；本轮没有提交、打标签或发布。
- 字体使用系统字体。用户已明确把自定义字体选择器推迟，不属于 1.1.1 收尾。

## 1.1.1 已实现

- Clash Verge 参考深浅主题；浅色 / 深色 / 系统三段切换，正确左右顺序及外侧圆角。
- 简中、繁中、英语、日语、韩语、德语、法语；即时切换，持久化偏好。
- 设置紧凑左右布局，行内垂直居中、标签靠左、控件靠右；撤销步数 50～1000，说明在滑条下。
- 系统字体回退；工具栏短按钮最小宽度；移除搜索框多余外框。
- 编辑模式 Inspector 头部蓝底，放弃红底、保存绿底；Controller State 圆角增加。
- 属性 Inspector 的纵向滚动条靠右；关于历史滚动条靠右。属性名保留层级缩进，类型和值列补偿缩进以对齐。
- 材质依据 Shader Properties 声明区分 Color 与 Vector4；未知类型保持只读。ShaderGraph / 内置 Shader 类型尚未完整解析。
- 关于默认显示最新历史，按钮展开旧版本；1.1.1 中英 README 与七语言历史包括 AnimationClip 时间轴编辑。

## AnimationClip 功能及行为

- 属性分量可编辑；属性编辑 / 曲线编辑双 Tab。
- 帧刻度，每 5 帧较高刻度与数字；长动画按显示密度减少绘制。
- 点击选帧，空白处左键拖动框选，拖动多选关键帧保持相对间距并按帧吸附；Ctrl / Shift 可辅助多选，但直接框选不需要键盘。
- 刻度右键新增关键帧，按现有曲线插值；分割加权曲线段以保持形状。右键删除选中关键帧，支持撤销及保存。
- 曲线切线手柄、切线与权重数值；自动钳制、自动、自由平滑、平坦、断开、左右 / 双侧自由、线性、常量、加权菜单。
- 分量颜色：X/R 红、Y/G 绿、Z/B 蓝、W/A 金色。
- 横向时间缩放、纵向曲线缩放、滚动；缩放滑条轨道灰蓝 / 蓝，5px 高；时间轴与曲线左右各留 12px。
- 时间轴显示整个动画结束点后额外 10 帧；拖动期间冻结横向范围，松手后按新时长继续预留 10 帧。
- 刻度橙色标签 `End 40`，用首字母大写 End，文本居中，色块下移。位置基于整个 AnimationClip，不是当前属性。
- 拖动更新 `m_StopTime`：所有时间字段结合本次移动结果求最大值；从 42 回到 40 时，没有其他更晚帧则 End 回到 40。不会只看当前属性。
- 删除的代码目前不主动重新缩短 `m_StopTime`，不要声称删除也已自动回缩。
- 最后修复：**独立存储的分量不再因同时间自动联选；实际共用运行时向量时间字段的分量仍联动**，避免运行时与编辑曲线不一致。该区别是当前实现限制，不能宣称所有 Transform 向量分量均可独立移动。
- 曾发生点击 m_Alpha 卡死：`data_mut` 回调内调用 `selection_id` 再次锁定 egui Context。已修复为锁外计算 ID。继续修改时避免嵌套 Context 数据锁或 Session 锁。

## 文件导航

- `src/main.rs`：ViewerApp、设置 / 关于、动画解析、帧尺 / End 标签、Inspector 路由。
- `src/timeline_edit.rs`：时间轴选中、框选、拖动、吸附、联动规则、冻结显示范围。最后的独立分量选择修复在此文件，已包含在最终构建中。
- `src/animation_curves.rs`：Unity 关键帧 YAML 块、曲线采样、加帧 / 删除、切线 / 权重、曲线图。
- `src/editing.rs`：编辑 Session、批量时间修改、结构修改、撤销、保存、总时长重算。
- `src/theme.rs`：主题、三段按钮、可见缩放滑条。
- `src/localization.rs`、`src/translations.tsv`：七语言文本。
- `scripts/generate_localized_formats.py` → `src/localized_format.rs`：校验 / 生成格式化翻译。
- `src/script_properties.rs`：脚本及内置属性、材质类型识别、列对齐；`ProjectIndex` 含资源 GUID、Shader 类型索引，可作为预览入口。
- `src/controller_graph.rs`、`src/color_property.rs`、`src/gradient_property.rs`：已有编辑及绘图组件。
- `Cargo.toml`、`Cargo.lock`：1.1.1，Rust 2024，eframe / egui 0.31，rfd、regex、encoding_rs。

## 验证状态与收尾

- 多次 `cargo check --offline` / `cargo check --offline --tests` 和 `git diff --check` 通过。七语言目录最近校验 240 条、33 个格式化模板。
- 新增 Rust 测试源码覆盖选择、不重入锁、移动限制、曲线插值 / 分割、同步修改和撤销；**测试只做过编译检查，未执行断言**。
- 用户运行 EXE 验证过部分界面，并反馈了卡死、滑轨、滚动条、边距、End 更新及分量联选问题。不要把这些等同于全面回归验证。
- 多次 release 编译成功，最新最后一次成功 EXE 在 `target\release\unity_yaml_viewer.exe`；最后的分量联选修复已包含在最终 release 构建中。
- 下一窗口可先验证同帧 X/Y 单独选择、框选移动及 End 更新，再开展静态图形预览。最终构建已完成，无需重复构建；后续生成 EXE 仍需明确授权和占用检查。不要擅自打 Git 标签或发布。
- 工具路径（若 PATH 无 cargo / python）：
  - Cargo：`C:\Users\ekyo\.cargo\bin\cargo.exe`
  - Python：`C:\Users\ekyo\.cache\codex-runtimes\codex-primary-runtime\dependencies\python\python.exe`
- 构建曾出现路径 canonicalize 与增量缓存硬链接警告，未阻止成功检查 / release 构建。

## 下一阶段：静态图形预览（版本号保持 1.1.1）

用户只确定「静态图形预览」，尚未确定完整支持范围。以下是建议入口，不是已批准或已完成的需求清单：

1. 先明确首批预览对象：纹理原图、SpriteRenderer 的 Sprite、图集切片，或 Prefab/UI 静态组合。不要直接扩展成完整 Unity 渲染器。
2. 优先复用 ProjectIndex 的资源 GUID → 路径及 `fileID` 解析，定位原图和 `.meta`；评估 Sprite 裁剪矩形、pivot、packed / rotated atlas 的支持。
3. 增加只读预览区域，考虑透明棋盘背景、适应窗口、缩放 / 平移、资源缺失提示；遵循现有主题和七语言框架。
4. 目前 `image` 仅在 build-dependencies 用于图标生成；运行时解码如需要它，须明确增加到 dependencies，并检查离线依赖可用性。
5. 预览缓存按资源与文件变更管理，避免解码 / 扫描阻塞主线程；关注大图内存、纹理释放及 DPI。
6. 用户不希望记录琐碎小修改；后续更新历史按主要能力归纳。按用户最新要求，不升级版本号到 1.2.0；版本号保持 1.1.1。

建议新窗口首条消息：
「请先阅读 C:\Git\UnityYAMLViewer\HANDOFF.md 和 AGENTS.md。1.1.1 最终 release 已构建，接下来讨论并实现静态图形预览。版本号保持 1.1.1，不升级到 1.2.0；后续构建须明确授权并检查程序占用。」

## 独立阶段节点后续源码（2026-10-15）

已实现 In / 步骤 / Out 依赖布局、仅颜色节点快照、纯计算紧凑节点及显式范围成员。普通与测试编译检查通过，测试断言 / GPU / 交互未运行。本轮未生成 EXE，最新本地 EXE 仍为此前 Vert / Frag 单步版本，SHA-256 06B678024FEAE8F8472B610FF18C7CA310B9B02B07C01DF360DE891CFBD50920；未更新 GitHub。细节见 docs/versions/1.2.0.md。

## 独立阶段节点本地构建（2026-10-15）

- 用户明确授权编译；构建前进程及目标 EXE 独占读写检查通过，cargo build --release --locked --offline 成功。
- 本地产物 target/release/unity_yaml_viewer.exe，版本 1.2.0，21360640 字节；SHA-256：034B87C46CDEAAF43A7F7B77A80E39CA26B3EB13990DFA7200A8F3886AE5E180。
- 包含独立 Vert / Frag In → 步骤 → Out、颜色节点快照、纯计算无预览区与可选范围框。日志 target/stage-flow-release-build.log。
- 未启动程序；实际 GPU 画面、节点拖动及范围成员交互待运行验证，测试断言未执行。仅更新本地产物，未更新 GitHub 正式发布。

## 普通函数拆分后续源码（2026-10-15）

Helper 已使用独立 In / 步骤 / Out，调用 / 返回连线接具体步骤。数值参数的唯一直接阶段调用可生成颜色快照，复杂上下文仅展示并提示限制。普通与测试编译检查通过，断言及 GPU / 界面未运行，未生成本轮 EXE；本地 EXE 仍为上一轮独立阶段节点版本（SHA-256 034B87C46CDEAAF43A7F7B77A80E39CA26B3EB13990DFA7200A8F3886AE5E180），GitHub 未改。

阶段 / 函数区域底色修正：In / 步骤 / Out 按实际位置绘制淡底色和边界，调用线仍接具体步骤，不改变范围框成员。cargo check 通过，尚未生成新 EXE，实际视觉待验证。

## 函数拆分与区域底色本地构建（2026-10-15）

- 用户明确授权编译；构建前进程与目标 EXE 独占读写检查通过，cargo build --release --locked --offline 成功（24.14 秒）。
- 本地产物 target/release/unity_yaml_viewer.exe，版本 1.2.0，21403136 字节；SHA-256：69BB02007DA2EFF06FCCC55B09E7944BBCB81E48811BA6F1D5AD2302C13A0EB6。
- 包含普通函数 In / 步骤 / Out、可确定调用上下文的颜色快照、具体步骤的调用 / 返回连线，以及阶段 / 函数区域淡底色和边界。日志 target/helper-scope-release-build.log，保留 Spine Runtime 158 条既有警告。
- 未启动程序；函数 GPU 快照、连线、深浅主题区域视觉与交互待运行验证，新增测试断言未执行。仅更新本地产物，GitHub 正式发布未改。

## 统一分组块源码（2026-10-15）

原阶段 / 函数底色区域成为唯一可移动 / 拉伸分组块，移除重复范围框与开关；In / Out 和明确成员随块移动，非成员保持画布位置，节点可拖出边界。普通与测试编译检查通过，断言 / 实际交互未运行。未生成本轮 EXE，最新本地 EXE 仍为上一轮函数拆分与底色版本，SHA-256 69BB02007DA2EFF06FCCC55B09E7944BBCB81E48811BA6F1D5AD2302C13A0EB6。

Out 文本已改为按内容宽度换行、节点内裁剪，悬停查看全文。cargo check 通过，实际视觉待验证；与统一分组块修改均未生成新 EXE。

## 统一分组块与 Out 换行本地构建（2026-10-15）

- 用户明确授权编译；构建前进程与目标 EXE 独占读写检查通过，cargo build --release --locked --offline 成功（27.33 秒）。
- 本地产物 target/release/unity_yaml_viewer.exe，版本 1.2.0，21387264 字节；SHA-256：1515AFB08490F90725180C71FC0A0087827AE725EE5CA03C7AEC7B73090BCF09。
- 包含统一可拖动 / 拉伸分组块、移除重复范围框、成员随动 / 非成员保持位置，以及 Out 文本自动换行、内容区裁剪和全文悬停。日志 target/unified-block-output-wrap-release-build.log，保留 Spine Runtime 158 条既有警告。
- 未启动程序；实际分组拖动 / 拉伸、成员交互及长文本视觉待运行验证，新增测试断言未执行。仅更新本地产物，GitHub 正式发布未改。

## ASE 布局与分组常量修正源码（2026-10-15）

默认节点按依赖横向分层，分开输入落点、淡化底色，输出 / 阶段间距随内容宽度计算；缩放最低 10%。分组成员连通判断补入参与输入计算链的上游常量，avgColor 不再漏掉，无关常量仍排除。普通与测试编译检查通过，断言 / 实际运行未验证；未生成新 EXE，本地产物仍为统一分组块 / Out 换行版，SHA-256 1515AFB08490F90725180C71FC0A0087827AE725EE5CA03C7AEC7B73090BCF09。

## ASE 参考布局本地构建（2026-10-15）

- 用户明确授权编译；构建前进程与目标 EXE 独占读写检查通过，cargo build --release --locked --offline 成功（31.15 秒）。
- 本地产物 target/release/unity_yaml_viewer.exe，版本 1.2.0，21457920 字节；SHA-256：B1C437D63F46018EBEB862C7F64ADBEF798AC653C97034E466A230900632A14C。
- 包含依赖横向分层布局、输入分点连线、淡化分组底色、10% 最小缩放，以及参与计算的局部常量随分组移动修正。日志 target/ase-layout-release-build.log，保留 Spine Runtime 158 条既有警告。
- 未启动程序；实际布局、缩放、常量随动和 GPU 画面待运行验证，新增测试断言未执行。仅更新本地产物，GitHub 正式发布未改。

## 2026-10-16：紧凑运算节点源码

已自行实现表达式解析及紧凑运算图（src/material_graph/operations.rs），宽 200 点，源码悬停，颜色快照默认收起、按需展开，直接 RGB / A 端口及声明宽度转换保留。复杂表达式回退源码语句；引用目录仅供阅读，未复制 ASE 实现。普通与测试编译检查通过，新测试断言、UI / GPU 与交互未运行。没有本轮 EXE；最新本地产物仍为 2026-10-15 ASE 参考布局版，SHA-256 B1C437D63F46018EBEB862C7F64ADBEF798AC653C97034E466A230900632A14C，GitHub 未更新。详见 docs/versions/1.2.0.md。

## 紧凑运算节点本地构建（2026-10-16）

- 用户明确授权编译；构建前进程与目标 EXE 独占读写检查通过，cargo build --release --locked --offline 成功（36.39 秒）。
- 本地产物 target/release/unity_yaml_viewer.exe，版本 1.2.0，21565952 字节；SHA-256：C833532E0701D43270946C0E7FA5CA864F7A365962CF0C448F9E30A4E781C40A。
- 包含常见表达式运算节点、紧凑布局、源码悬停详情、RGB / A 等对应端口连接、声明宽度转换、按需展开颜色快照和复杂语句回退。日志 target/operation-nodes-release-build.log，保留 Spine Runtime 158 条既有警告。
- 未启动程序；实际紧凑排版、展开 / 收起、拖动、性能和 GPU 画面待运行验证，新测试断言未执行。仅更新本地产物，GitHub 正式发布及 ref 参考目录未改。

基础运算节点收窄源码：基础节点 140 点、其他节点 200 点，默认列距按列宽加 60 点计算，快照仍 128 点。cargo check 通过，未生成本轮 EXE；本地 EXE 仍为上一轮紧凑运算节点版（C833532E0701D43270946C0E7FA5CA864F7A365962CF0C448F9E30A4E781C40A），实际视觉待验证。

基础运算宽度按最终要求改为 100 点；展开预览至少 148 点、图像仍 128 点，输入文字独立裁剪。cargo check 通过，尚未生成新 EXE，实际视觉待验证。

## 100 点宽运算节点本地构建（2026-10-16）

- 用户明确授权编译；构建前进程与目标 EXE 独占读写检查通过，cargo build --release --locked --offline 成功（38.25 秒）。
- 本地产物 target/release/unity_yaml_viewer.exe，版本 1.2.0，21624320 字节；SHA-256：B04F62BB30B2260FBCED71D1FF1181BDB8541703827EFF128C617B2F8B159923。
- 包含基础运算默认 100 点宽、随列宽调整默认间距、展开颜色预览时至少 148 点宽及输入文字独立裁剪，预览图仍为 128 点。日志 target/100-point-operation-nodes-release-build.log，保留 Spine Runtime 158 条既有警告。
- 未启动程序；实际窄节点文本、展开 / 收起及连线视觉待运行验证。仅更新本地产物，GitHub 正式发布未改。

函数 Out 定位修正源码：Out 标题可独立拖动、分组拉伸按相对位置跟随并约束框内，所有外部连线使用新端口。普通及测试编译检查通过，断言 / 实际交互未运行，未生成本轮 EXE；最新 EXE 仍为 100 点宽版，SHA-256 B04F62BB30B2260FBCED71D1FF1181BDB8541703827EFF128C617B2F8B159923。

## View / Move 与多选源码（2026-10-16）

新增 src/material_graph/tools.rs：画布左上角矢量手型 View（Q）/ 箭头十字 Move（W）浮动 Tab；View 左键平移、不选择节点，Move 点选 / Shift / 框选 / 多选标题拖动。两模式均 10%～175% 滚轮缩放。选择 / 位移集中应用，覆盖 Property、运算、接口、函数 In / Out、Render State、输出；标题点击仅选择，点击展开快照查看诊断。普通与测试编译检查通过，测试断言与实际 UI 未运行；无新 EXE，最新本地仍为 100 点宽版本 B04F62BB30B2260FBCED71D1FF1181BDB8541703827EFF128C617B2F8B159923。之前 Out 拖动 / 拉伸跟随源码也仍未打包。

## 函数边界与折叠源码（2026-10-16）

新增 interfaces.rs：具名边界输入与返回接口取代独立 In / Out 卡片，简单单路径 Return 合并；函数右上角折叠 / 展开保留布局与尺寸，折叠跳过内部快照。旧 Out 独立拖动约束已被边界方案替代。普通 / 测试编译检查通过，断言与 UI / GPU 未运行。无新 EXE，最新本地产物仍为 B04F62BB30B2260FBCED71D1FF1181BDB8541703827EFF128C617B2F8B159923。

## 函数边界与折叠本地构建（2026-10-16）

- 用户明确授权编译；进程与目标 EXE 独占读写检查通过，cargo build --release --locked --offline 成功。
- 产物 target/release/unity_yaml_viewer.exe，版本 1.2.0，21607936 字节；SHA-256：3732A2ECBBD03B9C238EB696BDC08207BC4893BEC09ECA1BDA3EFCA4A5384716。
- 包含具名函数边界接口、单一简单 Return 合并、右上角折叠 / 展开，以及此前 View / Move 多选与紧凑运算节点修改。日志 target/function-boundary-release-build.log。
- 未启动程序，实际 UI / GPU 与交互待运行验证；仅更新本地产物，未发布 GitHub。

## 工具条显示修正（2026-10-16）

Q/W 工具条移除独立 Area，改为画布内末尾绘制并仅按画布可见范围裁剪。编译检查通过，实际缩放 / 面板伸缩及点击待验证，无新 EXE。

## Move 画布平移源码（2026-10-16）

Move 左拖空白平移，Shift 左拖空白保留框选；两模式右键可从节点上起拖平移。节点 / 分组 / 拉伸拖动限制为左键。编译检查通过，交互待验证，无新 EXE。

## 组多选源码（2026-10-16）

函数组加入 Tools 选择注册，组标题点选 / Shift，框选按组边界命中；混选统一位移并去重成员，非成员补偿保持原位。普通 / 测试编译检查通过，断言及实际交互未运行，无新 EXE。

## 画布工具与组多选本地构建（2026-10-16）

- 用户明确授权；进程与目标 EXE 独占读写检查通过，cargo build --release --locked --offline 成功。
- 产物 target/release/unity_yaml_viewer.exe，版本 1.2.0，21597696 字节；SHA-256：1F9359381E184E53ACEE7C4CBFB6680A2C9CB38CD28D4CFB389E8B3F36F4F4AE。
- 包含画布内固定工具条、Move 空白左拖平移、Shift 框选、跨节点右键平移，以及函数组与节点混合多选 / 成员移动去重。保留前轮函数边界接口与折叠。日志 target/group-multi-selection-release-build.log。
- 未启动程序，实际 UI / GPU 与交互待用户运行验证；仅更新本地 EXE，GitHub 发布未变。

## 紧急：画布平移死锁修复源码（2026-10-16）

pan_delta 在 Ui::input 内调用 dragged_by 重入 Context 锁，已将拖动判断与 clip_rect 提前读取。编译检查通过，未生成 EXE；最新 1F9359381E184E53ACEE7C4CBFB6680A2C9CB38CD28D4CFB389E8B3F36F4F4AE 仍含死锁，需用户授权且检查占用后重编译。不得自动关闭卡死进程。

## 画布平移死锁修复本地构建（2026-10-16）

- 用户明确授权；重新检查进程与目标 EXE 独占读写均通过，cargo build --release --locked --offline 成功。
- 产物 target/release/unity_yaml_viewer.exe，版本 1.2.0，21601280 字节；SHA-256：C5A8878B9F0C97382EB67B1DD12857FB2F720D40D283516FFB6F0223C597121A。
- 包含 pan_delta 避免 Context 输入锁重入的修复，保留工具条、画布平移及组多选功能；日志 target/canvas-pan-deadlock-release-build.log。此产物替代此前包含死锁的本地 EXE。
- 未启动程序，实际左 / 右键平移交互待运行验证；GitHub 发布未改。

## 折叠卡片拖动源码（2026-10-16）

折叠函数主体改为拖动面，保留右侧按钮 / 端口列；展开仅标题拖动。检查通过，实际交互待验证，无新 EXE。

## 折叠函数拖动修正本地构建（2026-10-16）

- 用户明确授权；进程与目标 EXE 独占读写检查通过，cargo build --release --locked --offline 成功。
- 产物 target/release/unity_yaml_viewer.exe，版本 1.2.0，21597696 字节；SHA-256：E6EEF8872325D6FCF0C0C4705020EBB76AA6465AF9C12A0515BFF9AC6C4430B5。
- 包含折叠函数主体拖动面修正，保留右侧按钮 / 端口列和组多选去重；包含此前画布平移死锁修复。日志 target/collapsed-function-drag-release-build.log。
- 未启动程序，实际折叠拖动与多选待运行验证；仅更新本地 EXE，GitHub 发布未改。

## 统一节点选择源码（2026-10-16）

移除旧 Preview.selected 橙框；Tools.node 改单一点击 / 拖动响应，非控件主体可移动，控件仍优先。编译检查通过，实际交互待验证，无新 EXE。

## 统一节点选择与拖动本地构建（2026-10-16）

- 用户明确授权；进程与目标 EXE 独占读写检查通过，cargo build --release --locked --offline 成功。
- 产物 target/release/unity_yaml_viewer.exe，版本 1.2.0，21566976 字节；SHA-256：82B180BA22B41407B90327336BA9B90BA2D4B5897E085D14CBC07D654A1172C8。
- 包含移除旧 Property 橙色单选框、统一蓝框与单一点击 / 拖动响应，节点非控件主体可拖动；保留折叠组拖动、多选及平移死锁修复。日志 target/unified-node-selection-release-build.log。
- 未启动程序，实际节点拖动、输入控件优先级及选择显示待运行验证；仅更新本地 EXE，GitHub 发布未改。

## 图标脚本（2026-10-16）

assets/generate_icons.py 已添加，Pillow 两次双线性缩放及预乘 Alpha，1024 优先 / 512 回退 / 缺失报错，13 档与 build.rs 同步。实际验证通过，测试输出在 target/icon-script-validation，原 assets PNG 未覆盖，无新 EXE。

## 统一鼠标交互源码（2026-10-16）

移除 Q/W 模式与工具条。左键选择 / 框选与节点拖动，右键画布平移，滚轮缩放，Shift 增减选择。按钮栏下新增七语言操作提示。普通 / 测试编译检查通过，实际交互待验证，无新 EXE。

## 统一鼠标交互本地构建（2026-10-16）

- 用户明确授权；进程与目标 EXE 独占读写检查通过，cargo build --release --locked --offline 成功。
- 产物 target/release/unity_yaml_viewer.exe，版本 1.2.0，21463552 字节；SHA-256：A9B6EF434792F75B0A8CF164C648FC902618A2783108F141406F75EE33CDE8F7。
- 移除 Q/W 模式与图标，包含左键选择 / 框选及节点拖动、右键画布平移、滚轮缩放和顶部七语言操作说明。保留组多选、折叠与统一蓝框；日志 target/mouse-graph-interaction-release-build.log。
- 未启动程序，实际拖动 / 框选 / 平移与提示布局待运行验证；仅更新本地 EXE，GitHub 发布未改。

## 连续拖动生命周期源码（2026-10-16）

Tools 增加 active_drag、画布作用域 ID、统一 finish 位移，按下 / 松开 / 失焦清理；成员更新兼容丢失释放事件。当前链路未发现嵌套输入锁，现场根因仍需运行核对。连续两次 egui 拖动序列测试仅编译；普通 / 测试检查通过，无新 EXE。

## 连续拖动状态修正本地构建（2026-10-16）

- 用户明确授权；进程与目标 EXE 独占读写检查通过，cargo build --release --locked --offline 成功。
- 产物 target/release/unity_yaml_viewer.exe，版本 1.2.0，21465088 字节；SHA-256：3C6A0799DF6995CAF25CB3FF09440B84722F9F11B61B96291D3BA5BC847F0124。
- 包含画布级拖动捕获、统一位移与按下 / 松开 / 失焦清理，保留统一鼠标操作和顶部说明。日志 target/repeated-graph-drag-release-build.log。
- 未启动程序，连续拖动问题是否解决待用户实际验证；新增测试仅编译，断言未执行。仅更新本地 EXE，GitHub 发布未改。

## 明确根因：输出离屏跳过交互提交（2026-10-16）

show 输出离屏时提前 return，原来跳过末尾 finish_tools，导致拖动位移及框选均失效；现离屏返回也先收尾。popup 开启时画布保留滚轮给菜单并暂停右拖。普通 / 测试检查通过，实际交互待验证，无新 EXE。

## 离屏交互与菜单滚轮修复本地构建（2026-10-16）

- 用户明确授权；进程与目标 EXE 独占读写检查通过，cargo build --release --locked --offline 成功。
- 产物 target/release/unity_yaml_viewer.exe，版本 1.2.0，21466112 字节；SHA-256：191293927279C7680F28E6157DA96D72A1042A32FF48606F260F0EB92D14C27C。
- 包含输出预览离屏分支补执行交互收尾，恢复该场景节点 / 组位移和空白框选；popup 开启时画布不消费滚轮并暂停平移。日志 target/graph-output-culling-interaction-release-build.log。
- 未启动程序，实际离屏拖动 / 框选和下拉菜单滚轮待用户验证；仅更新本地 EXE，GitHub 发布未改。

## 矢量按钮与 EXE 图标核对（2026-10-16）

函数 Minus / Square SVG，运算预览共享 Eye SVG；检查通过，无新 EXE。最新 191293... EXE 内两张 256 PNG 与当前 assets 256 PNG 像素相同，旧图标显示疑似 Windows 缓存，未修改源图 / 系统缓存。

## 矢量节点按钮本地构建（2026-10-16）

- 用户明确授权；进程与目标 EXE 独占读写检查通过，cargo build --release --locked --offline 成功。
- 产物 target/release/unity_yaml_viewer.exe，版本 1.2.0，21466112 字节；SHA-256：44C44BB2A92FF462BABD811523244E1538D93B1310C9363502FD24C012CE4B88。
- 包含函数框右上角 Minus / Square SVG 和复用 Hierarchy Eye 的运算预览按钮，保留离屏交互与下拉滚轮修复。日志 target/vector-graph-controls-release-build.log。
- 未启动程序，矢量按钮视觉与交互待运行验证；仅更新本地 EXE，GitHub 发布未改。

## RGBA 预览与带框按钮本地构建（2026-10-16）

- 用户明确授权；编译前进程与目标 EXE 独占读写检查通过，cargo build --release --locked --offline 成功（存在工程与依赖警告）。
- 产物 target/release/unity_yaml_viewer.exe，版本 1.2.0，21487104 字节；SHA-256：9E12A4B747D4B701954AD9848C8B293DA688AE8799401B2E0EE8D2887C9D68A8。
- 包含直接绘制的折叠 / 展开图标与按钮边框、RGBA 单通道及相关运算预览恢复、带框眼睛预览按钮。日志 target/rgba-preview-framed-controls-release-build.log。
- 未启动程序；实际按钮显示 / 交互与颜色通道快照仍待运行验证，回归测试仅完成编译检查。仅更新本地 EXE，未发布。

## 眼睛按钮显示与点击修复本地构建（2026-10-16）

- 用户明确授权；编译前程序进程与目标 EXE 独占读写检查通过，cargo build --release --locked --offline 成功（存在工程及依赖警告）。
- 产物 target/release/unity_yaml_viewer.exe，版本 1.2.0，21483520 字节；SHA-256：62AB8EE486B35FADD5314B705298EF172A34126B6CA19C1C030F0F0B4D382283。
- 包含直接绘制矢量眼睛图标、保留按钮边框与高亮、节点背景先于眼睛按钮注册交互，展开 / 收起请求重绘。日志 target/eye-button-interaction-release-build.log。
- 未启动程序；实际图标、点击展开 / 收起、拖动及 GPU 快照待运行验证，新增回归测试仅完成编译检查。仅更新本地 EXE，未发布。

## 节点预览持续更新本地构建（2026-10-16）

- 用户明确授权；编译前程序进程与目标 EXE 独占读写检查通过，cargo build --release --locked --offline 成功（存在工程及依赖警告）。
- 产物 target/release/unity_yaml_viewer.exe，版本 1.2.0，21484032 字节；SHA-256：9BF1306002E1E1D67FD624BD876A279FE7F8CCBCC92249ACCB4C1AD6BE89930B。
- 包含展开且可见节点预览约每 100 毫秒按当前 Shader 时间更新、收起 / 离屏暂停、场景与贴图复用及每节点单一在途采集；保留此前眼睛按钮显示与点击修复。日志 target/live-node-preview-release-build.log。
- 未启动程序；实际动画、参数更新、离屏恢复与多节点性能待运行验证；新增回归测试仅完成编译检查。仅更新本地 EXE，未发布。

## 60 帧节点预览本地构建（2026-10-16）

- 用户明确授权；编译前程序进程与目标 EXE 独占读写检查通过，cargo build --release --locked --offline 成功（存在工程及依赖警告）。
- 产物 target/release/unity_yaml_viewer.exe，版本 1.2.0，21484032 字节；SHA-256：BF57E1963B8FD9A611A3FCF7C8F6638D7B732D79467FC099B545942B84B04A1F。
- 包含节点预览采集间隔 16,666,667 纳秒、目标约 60 帧/秒，保留收起 / 离屏暂停、场景 / 贴图复用与每节点单一在途采集。日志 target/live-node-preview-60fps-release-build.log。
- 未启动程序；实际刷新率、动画与多节点性能仍待运行验证，不将构建成功视为稳定 60 帧验证。回归测试仅完成编译检查。仅更新本地 EXE，未发布。

## 图片九宫格严格 RGBA 判重与独立窗口（2026-10-16）

- 当前源码取消近似采样，逐像素比较完整 RGBA，仅精简连续相同整行 / 整列；透明像素隐藏 RGB 同样参与。自动识别最长连续重复区，差异方向退回原尺寸。使用共用 native_window 独立系统窗口。
- 保留同屏面积对照、单轴标记、同位置可读单 Sprite .meta 同步、无备份原位替换、软件记录目录临时文件清理和页签重载。
- cargo check --tests --locked --offline 及七语言静态核对通过；8 条九宫格回归测试已编译，严格判重版未执行。实际独立窗口、Unity 刷新与像素效果待验收。
- 当前 target/release/unity_yaml_viewer.exe 仍为早期采样版：22,100,992 字节，版本 1.2.1，SHA-256 43A573161BA907E1910D3910A7AB40FCE288EDC9C5E4F50AE6D9D485502CA3BA。其 Release 构建与 6 条测试通过；日志 target/nine-slice-release-build.log、target/nine-slice-tests.log。
- 用户已授权编译，但重新构建前发现目标 EXE 被占用。已依 AGENTS.md 停止，等待用户关闭占用并再次确认，然后重新检查占用，再执行严格判重版测试与 Release 构建。未发布。

## 图片精简最新源码交接（2026-10-16）

- 原位构建仍待用户关闭占用程序并再次确认；当前 EXE 仍为此前采样方案，不包含本节的新实现。禁止绕过原输出路径重新构建。
- 最新源码：简洁方向 tab、Stretch / Repeat；中心默认 4 px，透明边缘保留和 4 倍数对齐默认开启。Repeat 自动最小周期与横纵倍数，保留完整周期；不足一循环尾段进入固定边缘。支持透明裁边、必要时右 / 下补白，并显示真实尺寸、面积及实际倍数。
- 原图移到参数右侧且无标记，下方裁剪 / 结果对照。裁剪图半透明自动对比色遮罩（可退回红色），白框 / 虚线标 Repeat 保留循环，原 .meta Border 可选绿色叠加，原始 Border 与本次切分线不会混为一谈。
- 保存机制与约束沿用前述：无备份，软件记录目录暂存并清理，成功后刷新原页签，保留 .meta GUID，不修改 Scene / Prefab Image Type。Unity 分别需 Sliced / Tiled，实际网格须验收。
- cargo check --tests --locked --offline 通过；807 行七语言和关于折叠顺序静态核对通过；11 条相关回归测试仅编译、未执行，待关闭占用后明确确认再运行测试与 Release 构建。

## 最新九宫格编辑器构建完成（2026-10-16）

- 用户再次明确授权，测试及正式构建前分别重新检查程序进程 / EXE 占用通过，之前的等待状态已解除。
- cargo test --release --locked --offline nine_slice：11 / 11 通过；cargo build --release --locked --offline 成功，保留既有警告。日志 target/nine-slice-tests.log、target/nine-slice-release-build.log。
- 当前产物 target/release/unity_yaml_viewer.exe，文件版本 1.2.1，22221824 字节，SHA-256：652BC0704C129CFCCA363893528E166B9438CFD97AD566B60D9867200C23E83A；已包含前述全部最新图片编辑改动，取代采样版产物。
- 未启动主程序。独立窗口、三视图 / 遮罩 / 循环交互、七语言实际布局及 Unity 切换 / 导入效果仍待用户验收。未发布。
### 九宫格自动识别与布局稳定性调整（2026-10-16，源码）

- 方向、拉伸 / 重复使用主题切换同一套控件；自动识别同排比较六种组合，遵守透明边缘、中心尺寸、循环倍数与 4 倍数选项，按实际输出面积选择。纯单像素周期优先拉伸，避免无必要地使用 Tiled；不将近似 RGBA 判为相同。
- 分方向显示不能精简的具体原因、候选长度、实际保留量、受保护透明边缘及可用的 RGBA 差异示例；可展开六种方案比较。自动识别不再重置用户中心尺寸为 4。
- 修复数值拖动时旧预览被移除、输入宽度及说明高度变化引起的布局抖动：固定输入尺寸与顶部预览区域，参数区独立滚动，按下鼠标时保留参数区高度；异步更新期间继续显示上次结果，结果匹配当前参数前禁用导出与原位替换。
- 移除冗余的“还原至原尺寸预览”及对应预览纹理生成，右上方保留无标记原图。底部操作放大至至少 144 × 44，靠右排列；原位替换为绿色，另存为为蓝色，原位替换仍需确认。
- README 中英文、当前关于摘要及七语言文案同步维护；当前 / 上一版默认展示及旧版折叠逻辑未改。新增 3 条回归测试（九宫格累计 14 条），覆盖六组合选择、实际对齐面积排序、保留选项与失败原因。
- 验证：cargo check --tests --locked --offline 通过；本轮新增测试尚未执行，实际窗口拖动、七语言布局和 Unity 效果待运行验证。本段为源码状态，前一构建记录的 EXE 不包含本段新增调整。
- 最终静态核对：832 行翻译均为七语言、键唯一且非空；新增九宫格界面文案覆盖检查通过，git diff --check 通过。目标 Release EXE 独占打开失败（仍被占用）；占用检查脚本未将该异常设为终止错误，误启动了测试构建，发现后已立即中止，未继续 Release 构建，不计为测试通过。须关闭程序并再次明确确认后才能重新生成可执行程序；当前 EXE 尚不包含本轮源码调整。
### 边界输入排列调整（2026-10-16）

- 边界输入固定为两行两列：左列上 / 下，右列左 / 右，不再横排四项；保留方向禁用、数值范围与原有边界映射。
- px 作为独立单位放在输入框右侧，间距 2 px；输入框保持固定尺寸，避免数值位数变化影响排列。
- 同步 README 中英文、当前关于摘要及七语言翻译。实际窗口与七语言布局仍待运行验证；本轮仅进行 cargo check，不生成可执行程序。
### 精简收益高亮（2026-10-16）

- 结果宽高与节省面积 / 百分比使用加粗白字和底色突出显示；节省为绿色、面积增加为橙色、无变化为灰色，避免补白增加面积时误示节约。
- 同步 README 中英文、当前关于摘要与七语言文案。cargo check --tests --locked --offline 与 git diff --check 通过；实际浅 / 深色窗口显示待验证，未生成新 EXE。
### 最新交互调整本地编译验证（2026-10-16）

- 用户明确授权编译；测试编译前检查程序进程与既有 Release / 测试 EXE 独占读写，正式构建前再次检查进程与目标 EXE，均无占用。
- cargo test --release --locked --offline nine_slice：14 passed，0 failed，249 filtered out。覆盖六组合自动识别、实际对齐面积选择、限制诊断、逐像素 RGBA、循环重建、透明边缘 / 对齐、元信息保留与原位替换清理。
- cargo build --release --locked --offline 成功。target/release/unity_yaml_viewer.exe，版本 1.2.1，22349824 字节，SHA-256：10157094480B4B3C3E17FAC237C873C406AC416B8960CADECC1C4CEA9105D408。
- 此次 EXE 包含六方案自动识别、主题样式选项卡、拖动时保留上次预览与保存限制、移除还原预览、放大靠右的绿色替换 / 蓝色另存为按钮、两行边界输入与框外 2 px 间距单位，以及结果尺寸 / 面积变化底色高亮。
- 839 项七语言列数 / 非空 / 唯一键核对及 git diff --check 通过；保留既有编译警告。实际窗口交互、不同主题 / 语言布局和 Unity 导入仍待运行验证；未启动主程序，未发布。日志：target/nine-slice-tests.log、target/nine-slice-release-build.log。
### 底部信息与操作对齐（2026-10-17）

- 底部改为同一行的左右结构：左侧元信息与格式说明按可用宽度换行，右侧操作按钮相对信息区垂直居中，不再占据信息之后的独立一行。
- 操作区右侧预留 18 px，避免原生窗口滚动条覆盖按钮；保持按钮最小 144 × 44、颜色、保存条件与替换确认不变。
- 同步 README 中英文、当前关于摘要及七语言。cargo check --tests --locked --offline 通过，git diff --check 通过；实际窗口垂直居中、长路径换行与滚动条遮挡情况待运行验证。本轮未重新生成 EXE。
### 精简诊断默认收起（2026-10-17）

- 缩小状态旁新增“详情”按钮，实际保留中心、逐方向诊断与候选长度、RGBA 差异、六方案比较、裁剪 / 补白与循环详情默认隐藏，点击展开 / 收起；关闭后重新打开恢复收起。尺寸、面积收益与缩小状态仍直接展示。
- 同步 README 中英文、当前关于摘要及七语言翻译。cargo check --tests --locked --offline 与 git diff --check 通过；实际点击、重新打开与各语言布局待运行验证，未生成新 EXE。
### 精简范围说明澄清（2026-10-17）

- 详情由“候选区长度 / 实际保留”改为“可精简区 / 保留 / 移除”，例如 20 / 4 / 16 px；仅对通过精确重复判定的区域显示该组信息。未通过判定时只显示“检查范围”，避免把检查长度误称可删除区域。
- Repeat 统计仅包含完整周期，不完整尾段仍归固定边缘；透明外圈独立显示。处理算法、默认中心 4 px、用户可调尺寸及自动识别遵守用户设置的行为均不改变。
- 同步 README 中英文、当前关于摘要及七语言；cargo check --tests --locked --offline、git diff --check 通过，实际界面待验证，未生成新 EXE。
### 删除区斜纹标识（2026-10-17）

- 待删除区域保留半透明底色，并增加间隔 14 逻辑像素、宽 1.25 的稀疏斜线，沿用自动对比色 / 红色选项，斜纹 Alpha 230。
- 斜纹严格裁剪到各个不重叠删除矩形及界面裁剪范围；全图使用统一相位，交叉区域连续且不重复覆盖。仅影响裁剪预览，不修改源图、结果像素或保存算法。
- 同步 README 中英文、当前关于摘要及七语言图例；cargo check --tests --locked --offline 与 git diff --check 通过。实际斜纹观感与不同缩放下的清晰度待运行验证，未生成新 EXE。
### 精简窗口滚动条常显（2026-10-17）

- 九宫格独立窗口的外层滚动区使用实体滚动条：仅在内容溢出可滚动时显示，闲置不淡出，并占用独立宽度，提示下方仍有操作且避免覆盖内容。其他原生弹窗默认行为不变。
- 同步 README 中英文、当前关于摘要及七语言；cargo check --tests --locked --offline、git diff --check 通过。窗口缩放、长内容与底部按钮可见性待运行验证；未生成新 EXE。
### 顶部设置移出参数滚动区（2026-10-17）

- 左侧内部滚动区不再包含顶部方向 / 处理方式 / 自动识别及下一行复选框。边界、中心 / 循环倍数、统计与详情继续内部滚动；外层整窗滚动不变。
- 内部滚动区高度扣除固定设置高度，保持顶部参数 / 原图区域总高约 360。
- 同步 README 中英文、当前关于摘要与七语言；cargo check --tests --locked --offline、git diff --check 通过。实际滚动、换行与拖动待运行验证，未生成新 EXE。
### 右上区域改为精简信息（2026-10-17）

- 移除右上独立原图展示，把尺寸变化、面积收益、更新状态、缩小状态与默认收起的详情移至右上独立滚动区；左上仅保留设置与遮罩选色，下方仍同屏显示原图上的裁剪标记和精简结果。
- 两侧顶部区域保留约 360 高度，详情展开时在右侧内部滚动；顶部两行设置不随左侧内部参数滚动，避免详情变化影响参数位置。
- 同步 README 中英文、当前关于摘要及七语言。cargo check --tests --locked --offline 与 git diff --check 通过；实际两列布局、详情滚动和参数拖动待运行验证，未生成新 EXE。
### 无元信息时底部按钮居中（2026-10-17）

- 没有成功读取同位置 .meta 时不再保留空白元信息列，两个底部操作按钮整体在可用内容区居中；有可读 .meta 时保留左信息、右按钮及垂直居中布局。
- 不支持原位替换的格式说明在无元信息时独立置于按钮上方，按钮颜色、尺寸、启用条件与确认流程不变。
- 同步 README 中英文、当前关于摘要与七语言。cargo check --tests --locked --offline、git diff --check 通过；有 / 无 meta 的实际布局待运行验证，未生成新 EXE。
### 四区等宽与内容换行（2026-10-17）

- 设置 / 信息与裁剪 / 结果两行统一按相同可用宽度固定二等分；子内容不参与父区列宽分配，窗口缩放保持左右 1:1，两个分隔位置一致。
- 列内文字启用换行，选项组使用换行排列，缩小状态与详情按钮亦可换行；溢出绘制限制在本列范围内，不覆盖相邻区。
- 同步 README 中英文、当前关于摘要和七语言。cargo check --tests --locked --offline、git diff --check 通过；不同窗口宽度、七语言长文本与实际交互待运行验证，未生成新 EXE。
### 四区布局与遮罩调整本地构建（2026-10-17）

- 用户明确授权编译；测试前程序进程及既有 Release / 测试 EXE 独占检查通过，正式构建前再次检查进程与目标 EXE 无占用。
- cargo test --release --locked --offline nine_slice：14 passed，0 failed，249 filtered out；cargo build --release --locked --offline 成功，保留既有警告。
- 产物 target/release/unity_yaml_viewer.exe，文件版本 1.2.1，22226432 字节，SHA-256：4A52E2BBD076DD79E85808D03B96EDF54F25D7318C781089B34E00A75E11B859。
- 本次 EXE 包含左右等宽四区与超宽换行、右上信息替代原图、详情默认收起、可精简 / 保留 / 移除文案、删除区斜纹、可滚动时常显实体滚动条、顶部两行设置移出参数滚动区，以及有 meta 时左右底部布局 / 无 meta 时按钮居中。
- 854 项七语言完整性与键唯一性、git diff --check 通过。未启动主程序；实际窗口缩放、文字换行、滚动与按钮对齐及 Unity 效果待运行验证。日志 target/nine-slice-tests.log、target/nine-slice-release-build.log；仅本地构建，未发布。
### 顶部按设置内容收紧及单位布局修复（2026-10-17）

- 移除左侧设置内部滚动区及 360 固定高度；左侧按实际设置内容排版，右上信息区上限使用当帧左侧高度，内容超出时独立滚动。信息展开不再推高整个顶部区域。
- Border 叠加开关移至左上设置末尾。边界输入由嵌套水平布局改为直接六列网格，标签和 px 不拆行，单位位于输入框右侧且保持 2 px 间距；其他说明文字继续在等宽列内换行。
- 同步 README 中英文、当前关于摘要与七语言。cargo check --tests --locked --offline、git diff --check 通过；实际单位布局、设置高度与信息滚动待运行验证，未生成新 EXE。
### 边界组标签居中（2026-10-17）

- 上 / 下、左 / 右四项继续作为同一两行网格；左侧“边界:”相对整个网格垂直居中，不再对齐第一行。单位间距、输入范围与方向禁用逻辑保持不变。
- 同步 README 中英文、当前关于摘要及七语言；cargo check --tests --locked --offline、git diff --check 通过。实际标签对齐待运行验证，未生成新 EXE。
### 顶部紧凑布局与边界对齐本地构建（2026-10-17）

- 用户明确授权编译；测试前检查程序进程与既有 Release / 测试 EXE 独占读写无占用，正式构建前再次检查进程与目标 EXE 无占用。
- cargo test --release --locked --offline nine_slice：14 passed，0 failed，249 filtered out；cargo build --release --locked --offline 成功，保留既有警告。
- 产物 target/release/unity_yaml_viewer.exe，版本 1.2.1，22202880 字节，SHA-256：01CFE6F4951A41F1A631E87C9B4BE030641A9463DF7FA516E7850CC0E1174087。
- 此次 EXE 包含取消左上内部滚动条与固定高度、右上按设置内容等高并独立滚动、Border 叠加开关移入设置、px 不拆行及“边界:”相对两行输入垂直居中。
- 856 项七语言格式 / 非空 / 唯一键检查、git diff --check 通过；未启动主程序，实际单位对齐、紧凑高度及信息滚动效果待运行验证。日志 target/nine-slice-tests.log、target/nine-slice-release-build.log；仅本地构建，未发布。
### 预览伸展、边界间距与底部对齐（2026-10-17）

- 边界网格取消默认最小列宽，方向标签与输入框保持 2 px 列间距，不再为短标签留大块空白；“边界:”保持相对两行居中。
- 详情按钮改为“查看详情 / 收起详情”，移除无法显示的箭头字符。原图 / 结果像素尺寸移至各自标题旁。
- 裁剪与结果区域使用相同的剩余可视高度，随窗口增高；底部说明、meta 与操作区以实际测量高度预留，最小预览高度 180，空间不足时仍通过整窗滚动访问。左右列保持等宽。元信息列明确占满预留宽度，按钮靠右；无 meta 时仍居中。
- 同步 README 中英文、当前关于摘要与七语言。cargo check --tests --locked --offline、git diff --check 通过；窗口伸展 / 底部定位、不同语言长文本与确认区域布局仍待运行验证，未生成新 EXE。
### 预览伸展与底部布局本地构建（2026-10-17）

- 用户明确授权编译；测试前程序进程与既有 Release / 测试 EXE 独占读写检查通过，正式构建前再次确认进程与目标 EXE 无占用。
- cargo test --release --locked --offline nine_slice：14 passed，0 failed，249 filtered out；cargo build --release --locked --offline 成功，保留既有警告。
- 产物 target/release/unity_yaml_viewer.exe，版本 1.2.1，22233600 字节，SHA-256：F11415498EE13E6134F656FF8C9576D044D6F57ACD6E0B8DEDACB072EAB29FE1。
- 包含边界标签紧贴输入框、查看 / 收起详情无特殊箭头、标题旁像素尺寸、预览随窗口增高及底部按实测高度预留、有 meta 时按钮靠右等调整。
- 859 项七语言格式 / 非空 / 唯一键与 git diff --check 通过；未启动主程序，实际窗口伸展、底部定位和多语言布局待运行验证。日志 target/nine-slice-tests.log、target/nine-slice-release-build.log；仅本地构建，未发布。
### 像素尺寸移至图片下方（2026-10-17）

- 裁剪与结果像素尺寸从标题旁移回各自图片下方，水平居中，使用半透明深色圆角底衬及白字；位置跟随实际图片矩形，不固定在整块预览区底部。
- 有下侧外置边界距离标签时，在其下方紧接尺寸标签；仅纵向模式没有外置标签时靠近图片下缘。预览适配预留更大的标注空间，避免遮盖图像或说明。
- 同步 README 中英文、当前关于摘要及七语言。cargo check --tests --locked --offline、git diff --check 通过；实际标签间距与不同缩放观感待运行验证，未生成新 EXE。
### 边界标签显式居中与组间距修正（2026-10-17）

- 根据截图确认普通水平布局仍让标签靠上，本轮改为明确预留 50 高度（两行各 24、行间距 2），在其中心绘制“边界:”，不依赖网格的布局对齐结果。
- 上 / 下的 px 与左 / 右方向文字之间增加独立间隔列，合计 12 px；输入框与 px 仍为 2 px。四项保持一个网格、单位不拆行。
- 同步 README 中英文、当前关于摘要及七语言。cargo check --tests --locked --offline、git diff --check 通过；实际对齐与不同 DPI 显示待运行验证，未生成新 EXE。
### 像素底衬与边界间距本地构建（2026-10-17）

- 用户明确授权编译；测试前程序进程及既有 Release / 测试 EXE 独占读写检查通过，正式构建前再次检查进程与目标 EXE 无占用。
- cargo test --release --locked --offline nine_slice：14 passed，0 failed，249 filtered out；cargo build --release --locked --offline 成功，保留既有警告。
- 产物 target/release/unity_yaml_viewer.exe，版本 1.2.1，22233088 字节，SHA-256：E159855E43D124CE10ACB04DB52459374BC4D4485AB65D91A92F373533DB9EDC。
- 包含图片下方像素尺寸圆角底衬、尺寸紧接边界标记、边界标签按两行总高显式居中及 px 到下一方向组 12 px 间距。
- 861 项七语言格式 / 非空 / 唯一键及 git diff --check 通过；未启动主程序，实际标签对齐、尺寸底衬间距与不同 DPI 显示待运行验证。日志 target/nine-slice-tests.log、target/nine-slice-release-build.log；仅本地构建，未发布。
### 对齐补白分配与 Border 分离（2026-10-17）

- 4 倍数对齐需要补透明像素时，按轴将总量分为前侧 floor(n/2)、后侧 ceil(n/2)：1 加右 / 下，2 两侧各 1，3 左 / 上 1、右 / 下 2。原始内容整体平移，不重采样、不覆盖保留像素；优先多保留重复像素 / 完整周期的策略不变。
- 补白不再加到待写入 Border；元信息写入与结果边界标记使用原精简边界数值，因此原先为 0 的 B / T 等仍为 0。详情列出四侧补白，明确不计入 Border；源图裁剪线与删除区不受补白偏移影响。
- 更新重建映射与旧测试的内容偏移断言，新增 1 条回归测试覆盖 25 / 26 / 27 补至 28 的四侧透明像素、原像素定位、零 Border 保持和非零 Border 不增量。九宫格累计 15 条测试完成编译，本轮未执行。
- 同步 README 中英文、当前关于摘要和七语言；cargo check --tests --locked --offline、git diff --check 通过。实际透明补白、Unity 导入及 UI 留白待运行验证，未生成新 EXE。
### 普通焦点恢复不重新定位弹窗（2026-10-17）

- 共享原生弹窗不再因为失焦后重新获得焦点而开启定位流程，也不额外发出显示 / 恢复 / 聚焦命令；鼠标点击、窗口切换等普通激活保持用户原有位置。
- 首次打开、关闭后重开及程序通过 wake 明确唤醒仍按既有流程对齐主窗口。适用于共享原生弹窗，包括九宫格窗口。
- 同步 README 中英文、当前关于摘要及七语言。cargo check --tests --locked --offline、git diff --check 通过；鼠标激活、任务切换与按钮唤醒的实际窗口行为待运行验证，未生成新 EXE。
### 对齐补白与弹窗焦点修复本地构建（2026-10-17）

- 用户明确授权编译；测试前程序进程及既有 Release / 测试 EXE 独占读写检查通过，正式构建前再次检查进程与目标 EXE 无占用。
- cargo test --release --locked --offline nine_slice：15 passed，0 failed，249 filtered out；包含新增补白分配 / 原像素位置 / Border 不增量测试。cargo build --release --locked --offline 成功，保留既有警告。
- 产物 target/release/unity_yaml_viewer.exe，版本 1.2.1，22219264 字节，SHA-256：411A1158413CF6BC82FAB43B372AC4347E9625881C59EF460E534C855D36AF12。
- 此次 EXE 包含透明补白两侧分配、奇数多补右 / 下、补白不计入 Unity Border，以及普通焦点恢复不再对齐主窗口的修复。
- 864 项七语言格式 / 非空 / 唯一键及 git diff --check 通过；未启动主程序，实际鼠标激活与按钮唤醒位置、Unity 导入及补白视觉效果待运行验证。日志 target/nine-slice-tests.log、target/nine-slice-release-build.log；仅本地构建，未发布。
### slice9 命令行与顶部用法入口（2026-10-17，源码）

- 新增 slice9 无界面入口，在 GUI 单实例转发之前识别；原有直接传文件路径打开 / 转发已有窗口的方式不变。--help 与 slice9 --help 提供相同英文参数和示例，Windows 附着调用方控制台，保留重定向输出。
- 支持多个文件 / 目录、-r / --recursive、--dry-run、--center WxH、--repeat-count XxY、--direction、--mode、--no-preserve-edges、--no-align4、--report 与 -- 路径分隔。目录按层或递归枚举，跳过符号链接与不支持文件，规范化路径去重，逐张失败继续。
- 复用精确 RGBA 六方案、实际面积排序与原位写回；默认中心 4×4、透明边缘保留及 4 倍数对齐，只在输出面积减少时写入。缺失 / 不可读 meta 不创建；可读但不支持的 meta 返回该文件失败；支持 PNG / TGA / BMP / 静态 WebP，动画即使 dry-run 也报错。写前再次核验磁盘图片及已读 meta，GUID / 临时文件清理沿用现有流程。
- 标准输出为 JSON，包含逐文件尺寸、面积、方向 / 模式、四侧补白、L/B/R/T Border、meta 是否写入、诊断及分类汇总。退出码 0 无失败（含无收益 / 跳过），1 文件失败，2 参数 / 报告失败。报告仅创建新文件，开始修改资源前预先打开；最终报告写失败仍可能已有部分资源完成，批次不整体回滚。PowerShell 等待 GUI EXE 与取退出码的 Start-Process 示例见 README / 帮助。
- 主窗口“格式支持”右侧新增“指令查看”，预留按钮空间以免被拖入提示挤走；打开独立原生用法窗口，说明默认覆盖无备份，提供完整英文帮助及复制。文件菜单不添加重复入口。当前关于摘要及七语言窗口标题 / 按钮 / 提示、中英文 README 同步。
- 新增 2 条 CLI 回归测试覆盖默认参数与非法输入、目录递归 / 去重、dry-run 不写源图及指定横向的输出约束，九宫格累计 17 条测试仅完成编译检查。cargo check --tests --locked --offline 通过，869 项七语言列数 / 非空 / 唯一键、git diff --check 通过。关于默认两版 / 历史折叠逻辑未改。
- 本轮未获新增可执行编译授权，未执行新增测试、未生成新 EXE。命令行端到端、Windows 控制台等待 / 重定向 / 退出码、批量原位写回与实际窗口布局均待运行验证；现有 EXE 不包含 slice9。
### 打开示例与路径引号说明（2026-10-17）

- 共享指令说明明确列出单个打开、批量打开示例，补充简单路径可省略引号，含空格或 shell 特殊字符时各路径分别引用；指出不同 shell 转义规则不同，PowerShell 字面量含 $ / 反引号时优先单引号。
- 指令查看增加七语言引号提示，README 中英文和当前关于摘要同步。cargo check --tests --locked --offline、git diff --check 通过；未生成新 EXE，实际帮助显示待验证。
### slice9 首次本地构建与命令行验证（2026-10-17）

- 用户明确授权编译；测试及正式构建前分别检查程序进程与目标 / 测试 EXE 独占占用，无占用后执行。首次测试 16 通过、1 失败，查明受限环境 canonicalize 拒绝访问导致目录图片未收集，修复为规范化失败时保留绝对路径；再次 cargo test --release --locked --offline nine_slice：17 passed，0 failed，249 filtered out。
- cargo build --release --locked --offline 成功，保留既有警告；产物 target/release/unity_yaml_viewer.exe，版本 1.2.1，22331392 字节，SHA-256：60394B6FB2FB0D827947D10CFD4181CBA72E19BEB080A7BD88B5FAD013D2428F。包含 slice9、顶部指令查看、单个 / 批量打开示例及引号说明。
- 使用临时测试图片执行真实 EXE：含空格路径的 dry-run 保持源图哈希不变、目录递归 dry-run、JSON 标准输出重定向、slice9 --help 包含批量打开用法、非法参数退出码 2，均通过。原位写回端到端返回文件失败 / 退出码 1（拒绝访问 os error 5，当前受限环境文件权限），因此不记为写回验证通过；元信息 / 原位替换单元测试通过。未修改用户资源。
- 日志 target/nine-slice-tests.log、target/nine-slice-release-build.log；真实 CLI 测试输出 target/slice9-smoke-a1d46c894a194170b3a1382fcf7bc83c/。871 项七语言完整性 / 唯一键与 git diff --check 通过。
- 未启动 GUI；顶部入口、帮助窗口布局、原有 GUI 打开 / 单实例转发、非受限环境 CLI 原位写回及 Unity 导入仍待运行验证。仅本地构建，未发布。
### slice9 可编辑预览与十窗口上限（2026-10-17，源码）

- 新增 --preview，支持多个文件 / 目录与递归，路径去重后按规范化路径排序，每次最多取前 10 张；同进程同时最多 10 个九宫格窗口（含手动打开），重复请求唤醒原窗口且不重置用户设置，超出不排队并提示数量。关闭后可再次调用打开其他图片。
- 预览仅自动计算，不自动写图片 / meta；复用完整原有编辑器，用户可改参数、切换方向 / Stretch / Repeat、再识别、另存为、确认原位替换或关闭不改，原有格式 / meta / 计算状态限制不变。支持启动中心、循环倍数、透明边缘与对齐参数；不支持与 dry-run / report / 显式方向或处理方式同时启动，避免命令含义冲突。
- 命令行预览通过原有单实例通道传递带设置的请求；普通打开仍使用原逻辑，接收端兼容旧 JSON 路径数组。新建 GUI 与已有 GUI 均处理预览请求。调整图片资源缓存与每帧独立窗口刷新，切换主窗口页签不释放仍打开 / 正在保存的预览，防止多窗口消失或停止计算；保存后仍消费刷新消息重载。
- 命令帮助、指令查看共享文本、README 中英文和当前关于摘要及七语言同步。说明预览与无界面默认覆盖的区别、十张上限、超出处理、所有编辑功能保留及可能的内存占用。
- 新增 1 条预览回归测试覆盖不兼容参数、12 个资源重复输入只选择 10 个、通知、请求设置序列化往返以及源文件不变；累计 18 条九宫格测试完成编译检查，本轮未执行。cargo check --tests --locked --offline 通过；875 项七语言完整性 / 唯一键及 git diff --check 通过。
- 未生成新 EXE；实际多窗口、跨进程转发、十窗口上限、窗口关闭 / 再打开、保存 / 刷新与无修改关闭待运行验证，不能以编译检查替代。

# 1.2.2 发布准备（2026-10-17）


## 1.2.2 正式产物验证（2026-10-17）

- 用户授权发布含重新编译；测试编译前检查进程及 Release / 测试 EXE 独占读写，正式构建前再次检查，无占用后执行。
- cargo test --release --locked --offline nine_slice：18 passed，0 failed，249 filtered out；cargo build --release --locked --offline 成功，保留既有警告。
- EXE 文件版本与产品版本均为 1.2.2，Windows x64 单文件，22322688 字节，SHA-256：AAE927FC6DF60C20AD23BD41108685216E2AEBB92B5B988B3D587332C3F3A58D。
- 在非受限环境使用新建临时图片完成真实 EXE 测试：带空格路径 dry-run 不变、自动原位替换、meta 写回 Full Rect / 保留 GUID、帮助包含 preview / 批量打开示例、preview 与 dry-run 冲突返回退出码 2，均通过。仅处理 target 下测试资源，未修改用户图片。该验证补齐此前受限环境拒绝访问导致未完成的 CLI 写回验证。
- 879 项七语言列数 / 非空 / 唯一键、git diff --check、关于当前 / 上一版顺序与历史默认折叠 / 重开重置源码核对通过；设置末两项顺序未改。
- 日志 target/v1.2.2-tests.log、target/v1.2.2-build.log、target/v1.2.2-smoke-cd9d7111206649439fd4edf4246e3465/。GUI 多窗口 / 转发、关于历史实际点击和 Unity 运行仍待验证，未将测试或构建等同于完整验收。

# 1.2.2 已正式发布（2026-10-17）

- 用户要求的重新编译、测试、上传已完成；EXE 文件 / 产品版本均 1.2.2，18 条九宫格测试和真实 CLI 写回验证通过。
- GitHub Release：https://github.com/EkyoZZ/UnityYAMLViewer/releases/tag/v1.2.2，latest=v1.2.2；附件 UnityYAMLViewer-v1.2.2-windows-x64.exe，22322688 字节，SHA-256 AAE927FC6DF60C20AD23BD41108685216E2AEBB92B5B988B3D587332C3F3A58D，GitHub asset digest 核验一致。
- 源码标签 v1.2.2 / commit 5069d9e92135188b505198cc350a4b864f2c3f7f 已推送 master；发布状态文档随后提交。GUI 多窗口、关于历史实际点击与 Unity 全面验收仍待验证，限制未隐去。

## 2026-10-17 音频剪切本地体验构建

- 用户明确授权编译以体验音频剪切；未升级版本、未发布。
- 构建前 Get-Process 未发现 UnityYAMLViewer 进程，target/release/unity_yaml_viewer.exe 独占读写通过；CIM 查询不可用，改用前述检查。
- cargo build --release --locked --offline 成功，21.81 秒，保留既有警告。日志 target/media-trim-build.log。
- 体验产物 target/release/unity_yaml_viewer.exe，文件版本 1.2.2，22497280 字节，SHA-256 67E588737C0CDF8ED810416EB01A84CBC2776A27F4849A47848908553D3A405C。
- 音视频播放页顶部“剪切/格式转换”入口；音频绿色起止边界 / 双侧黑色遮罩、左右键标记、黄色游标定位，底部播放 / 剪切播放 / 停止 / 音量 / 时间轴；按格式提供 MP3 / M4A 码率或 WAV / FLAC 位深，选择路径与名称后导出。视频新布局按用户要求等待设计。
- cargo check、七语言列数 / 唯一键、真实 FFmpeg 参数验证通过；实际 GUI 体验与导出流程待用户验证。完整限制见 docs/versions/1.2.2.md 工作区新增部分。此本地 EXE 与旧 GitHub v1.2.2 发布产物不同，未改动旧发布附件。


## 2026-10-17 剪切原生独立窗口修复

- 独立原生窗口修复后的体验构建：沿用用户已明确授权的本地编译范围，构建前重新检查 Get-Process 无程序进程、Release EXE 独占读写通过；cargo build --release --locked --offline 成功（18.39 秒），保留既有警告。产物 target/release/unity_yaml_viewer.exe，版本 1.2.2，22596096 字节，SHA-256 098796B4C9C9FF764094932A2584884443574C19C244B474F634F47561618903；日志 target/media-trim-build.log 已更新。仅本地构建，原生窗口实际运行体验待验证，未发布。
- 播放页入口和剪切内容不变，宿主由 egui 浮层改用 native_window::Window；源文件路径作为窗口 ID，入口再次点击唤醒。视频只更换宿主，新布局继续等待用户设计。

## 2026-10-17 最新音频体验调整待重新构建

- 最新音频体验调整的构建未成功：cargo check 通过；Release EXE 独占检查提示文件被占用，但临时 PowerShell 检查未设置终止错误，错误后仍误启动 cargo build --release --locked --offline，最终因 os error 5 失败。未生成可交付的新版本。已停止构建重试，遵循 AGENTS.md 等待用户关闭占用程序并再次明确授权；下次使用终止式检查，任何占用检查失败均不得启动构建。最新 UI 修改仅源码 / check 完成，现有 EXE 不代表此次修改。

## 2026-10-17 最新音频体验修改编译完成

- 用户确认已关闭并再次授权后，重新检查 Get-Process 无相关进程、目标 EXE 独占读写通过；cargo build --release --locked --offline 成功（18.55 秒），保留既有警告。产物 target/release/unity_yaml_viewer.exe，文件版本 1.2.2，22621184 字节，SHA-256 1148CA26587C7923310B5CB45C5C49AF2C93374D6EBE6E2260E67D49ECAA2FC0。日志 target/media-trim-build.log。本次包含简写导出、同尺寸实心绿色箭头及细线、原弹出音量、居中进度时间、范围工具条单行常显、底部固定控制与自适应波形、音频标题本地化及去除内容区文件名 / 大小。此前构建占用阻塞已解除；实际 GUI 操作与缩放仍待体验验证，未发布。

## 2026-10-17 独立剪切播放与统一图标体验构建

- 本轮用户明确授权后，重新检查无相关程序进程、目标 Release EXE 独占读写通过；cargo build --release --locked --offline 成功（18.62 秒），保留既有警告。最新产物 target/release/unity_yaml_viewer.exe，文件版本 1.2.2，22528000 字节，SHA-256 27AA2A14F474AB3E2BCB2A48D9D517953702ECCE6FA20B2A4EE874A5277B685C。日志 target/media-trim-build.log。包含独立播放 / 音量 / 游标、全局多文件剪切窗及切换或关闭来源页签后保留、打开时停止来源播放、右上绿色大导出按钮、第三排范围操作、主播放页同尺寸的播放 / 暂停与停止图标、Next 同款实心剪切播放图标，以及底部去分隔线保留间距。实际声音、生命周期、多窗口并播和视觉布局仍待 GUI 验证，未发布。

## 2026-10-17 导出按钮居中与边界拖动显示修复构建

- 本轮用户明确授权后，检查无相关程序进程、目标 EXE 独占读写通过；cargo build --release --locked --offline 成功（17.99 秒），保留既有警告。最新产物 target/release/unity_yaml_viewer.exe，文件版本 1.2.2，22532608 字节，SHA-256 F47B45DFB1689317CEC55D925BD16CBB205D4D1EE1A59FCFC3DFFE27AC50E41C。日志 target/media-trim-build.log。本次包含导出按钮高度 40 / 文字水平垂直居中，以及绿色边界悬停和拖动时持续显示时间刻度、网格、黄色播放竖线与箭头。实际布局和拖动显示待 GUI 验证，未发布。

## 2026-10-17 另存为按钮体验构建

- 用户明确授权后，检查无相关程序进程、目标 Release EXE 独占读写通过；cargo build --release --locked --offline 成功（18.65 秒），保留既有警告。最新产物 target/release/unity_yaml_viewer.exe，文件版本 1.2.2，22534144 字节，SHA-256 A8E5738FB19A9139968D27D50545A7CEB1514951B8C3E6876DCE3406F447700A。日志 target/media-trim-build.log。本次包含右上绿色按钮改名“另存为”、本地化文字居中及宽度随译文适配；保存流程不变。实际界面显示待 GUI 验证，未发布。

## 2026-10-17 升级 1.2.3 与功能归属迁移

- Cargo.toml / Cargo.lock 当前版本为 1.2.3，未发布，尚未构建 1.2.3 EXE。
- 当前音频剪切 / 转换功能、独立播放与多窗口、相关布局和限制集中记录在 docs/versions/1.2.3.md。原 1.2.2 工作区新增记录和构建阻塞过程迁至 docs/versions/archive/1.2.3-development.md，保留当时体验 EXE 真实版本与哈希；docs/versions/1.2.2.md 只保留正式版原有功能与发布事实。
- 关于默认显示 1.2.3 / 1.2.2，1.2.1 移入默认收起历史，旧摘要及七语言保留；当前音频摘要七语言完整。版本索引和 CHANGELOG 已加入 1.2.3；README 不新增版本日志。
- cargo check --locked --offline 与 cargo check --tests --locked --offline 通过，915 项翻译结构 / 唯一键和关于窗口顺序及折叠重置源码检查通过，未运行 GUI 或测试 EXE。日志 target/v1.2.3-check.log、target/v1.2.3-check-tests.log。
- 现有 target/release/unity_yaml_viewer.exe 仍为升级前 1.2.2 体验构建（22534144 字节，SHA-256 A8E5738FB19A9139968D27D50545A7CEB1514951B8C3E6876DCE3406F447700A），不得标注为 1.2.3 产物。正式发布状态未改变。

## 2026-10-17 1.2.3 音频编辑能力实现

- 新增 src/audio_edit.rs：临时目录浮点 PCM 不可变版本、后台头尾 / 区间剪切、片段并集拼接、三条淡入淡出曲线与整体 dB、按窗口 Undo / Redo。历史沿用设置中的缓存撤销步数，编辑成功提交、失败恢复，拖动合并一步，新编辑清空重做链。
- 头尾 / 区间复用主题式分段 Tab；区间反转左右键设置目标，允许交叉，按并集保留两端，重叠不重复音频。剪切后刷新实际音频 / 波形 / 时长。淡入 / 淡出与音量(dB)各自原生设置窗口，设置时预览包络，确认后生成新缓存版本，取消恢复。黑色遮罩 30% 不透明。
- 保存当前已提交完整时间轴，未点击剪切仅为范围预览；另存为读取临时音频而非重新读取原文件，保留原文件、最终编码一次。缓存由当前状态 / 历史 / 工作线程 / 导出引用共同持有，关闭尽量清理，Windows 短暂句柄占用重试，崩溃仍可能残留。
- cargo check / cargo check --tests 仅编译检查通过；新增 5 项编辑状态、包络、曲线、区间并集与 FFmpeg 缓存历史测试源码，尚未运行测试 EXE。本轮未构建应用 EXE。
- 实际 FFmpeg 参数验证：4 秒音频删除中间 2 秒，缓存 2.000000 秒；+6.0206 dB 与 1 秒淡入 / 淡出抽样振幅 0、0.25、0.5、0.25，符合预期。曾发现 aeval 声道布局导致 concat 失败，已补 c=same 后重测通过。测试资源 target/audio-edit-smoke-e5604f5b38e7467cb164effdf1f8b272/。
- 待验证实际 GUI 编辑、应用 / 取消、Ctrl+Z / Ctrl+Y、缓存释放、多声道与最终另存为流程。完整限制见 docs/versions/1.2.3.md；七语言及 README 中英同步，关于默认当前 / 上一版和设置末两项顺序保持。

## 2026-10-17 1.2.3 音频编辑 EXE 与针对性测试完成

- 用户明确授权后，构建前检查无相关程序进程、目标 Release EXE 独占读写通过；cargo build --release --locked --offline 成功（21.36 秒），保留既有警告。产物 target/release/unity_yaml_viewer.exe，文件版本 1.2.3，22672384 字节，SHA-256 55CD375A4899184CAF0F35D2FA569DDDDE49DA0C7BACD23973A17EF48BC0E51A。日志 target/v1.2.3-audio-edit-build.log。
- 测试编译前再次检查程序进程及 Release / 测试 EXE 独占访问，通过后 cargo test --release --locked --offline audio_edit::tests -- --nocapture：5 passed，0 failed，269 filtered out，执行 0.72 秒；日志 target/v1.2.3-audio-edit-tests.log。另使用已生成测试 EXE 以 Start-Process -Wait -PassThru 执行两个独立会话测试，各退出码 0；日志 target/v1.2.3-lifecycle-1.log、target/v1.2.3-lifecycle-2.log。
- 仅本地体验构建与针对性测试，不标记正式发布；设置弹窗实际布局、鼠标操作、快捷键焦点、声音试听及另存为整条 GUI 流程待体验确认。

## 2026-10-17 1.2.3 选区 dB 与统一左右键构建

- 本轮按用户明确授权，构建前检查无相关程序进程、Release / 测试 EXE 独占访问通过；cargo build --release --locked --offline 成功（19.73 秒），再次占用检查后 cargo test --release --locked --offline audio_edit::tests -- --nocapture：6 passed，0 failed，269 filtered out，执行 0.90 秒。保留既有警告。
- 最新产物 target/release/unity_yaml_viewer.exe，文件版本 1.2.3，22769664 字节，SHA-256 23A47740274074ABE70D64E0DB1AA365D0F74BBF0EE4DF5AA9CA7412ADFC6B37；日志 target/v1.2.3-audio-edit-build.log、target/v1.2.3-audio-edit-tests.log。包含左右键统一与反向选区归一化、选区 dB、未选区间时作用于当前剪切阶段整段、弹窗作用范围提示。真实缓存测试验证区间降增益不改变区间外样本，并且 Undo / Redo 恢复对应临时版本、时长仍为剪切后的 2 秒、源文件不变。
- 本地构建与针对性测试完成；实际 GUI 选区操作、设置弹窗、试听和另存为完整流程仍待验证，未发布。

## 参数窗与时长显示构建（2026-10-17）

- 用户明确授权后检查进程及目标 EXE 独占访问，无占用，cargo build --release --locked --offline 成功（20.03 秒，4 项警告）。包含淡入淡出 / 音量参数窗布局、默认选区时长、居中按钮及模式 Tab 后的区间 / 剪切后时长。
- 本地产物 target/release/unity_yaml_viewer.exe，文件版本 1.2.3，22701056 字节，SHA-256 9CA479EC555281DA94AFD45D46F65BEB60EAB44BF145980F1C87A8B1082C4B4C。日志 target/v1.2.3-audio-edit-build.log。未运行 GUI 验证，未发布。

## 音效参数窗置顶构建（2026-10-17）

- 用户明确授权后检查目标进程和 EXE 独占访问，无占用，cargo build --release --locked --offline 成功。包含淡入、淡出、音量(dB)参数窗 AlwaysOnTop 层级。
- 本地产物 target/release/unity_yaml_viewer.exe，文件版本 1.2.3，22660096 字节，SHA-256 E12E918E14A1B492A82A559CCFB061011DA93B5AD95E0E99065DE4BF04BDA93F。构建日志 target/v1.2.3-audio-edit-build.log。实际 Windows 置顶与多窗口切换待 GUI 验证，未发布。

## 时间轴缩放与编辑命名构建（2026-10-17）

- 用户明确授权后检查目标进程和 EXE 独占访问，无占用；cargo build --release --locked --offline 成功（19.95 秒，4 项警告）。包含主窗口音频 / 音频编辑的滚轮缩放、水平浏览滑条，以及音频编辑 / 视频编辑入口和标题。
- 重新检查占用后执行 cargo test --release --locked --offline waveform_zoom_preserves_anchor_and_limits_visible_range -- --nocapture：1 项通过，0 失败，275 项过滤。验证鼠标时间锚点保持、最大缩放边界与缩回全长；不能代替 GUI 交互验证。
- 本地产物 target/release/unity_yaml_viewer.exe，文件版本 1.2.3，22809088 字节，SHA-256 329626F75EB17D8E097A221ED6A28EFBCCBBDEE28D2E15000D748853E99CAA64。日志 target/v1.2.3-audio-edit-build.log、target/v1.2.3-wave-zoom-tests.log。实际窗口缩放、滑条、拖动、多语言及长音频性能待 GUI 验证，未发布。
## 曲线预设与波形填充构建（2026-10-17）

- 用户明确授权后检查进程与目标 EXE 独占访问，无占用；cargo build --release --locked --offline 成功（18.55 秒，4 项警告）。包含七种淡入淡出下拉预设、共享波形填充网格及物理像素对齐修复。
- 再次检查占用后编译并运行 all_fade_presets 测试，1 项通过；随后直接运行同一最新测试程序的 waveform_columns_cover_fractional_dpi_without_gaps，1 项通过。覆盖七条曲线端点 / 有界 / 单调性及四种 DPI 列边缘覆盖。新增曲线的实际 FFmpeg 执行、GUI 预设选择与用户音频缝隙仍待验证。
- 本地产物 target/release/unity_yaml_viewer.exe，文件版本 1.2.3，22784512 字节，SHA-256 7806B15F7DCBDF2C2E8A59CEB14311072E85067EA9CFAE860DE1BA4B96D706F8。日志 target/v1.2.3-audio-edit-build.log、target/v1.2.3-fade-presets-tests.log、target/v1.2.3-wave-gaps-tests.log。未发布。
## 自定义曲线与停止归零构建（2026-10-17）

- 用户明确授权后检查进程及目标 EXE 独占访问，无占用；cargo build --release --locked --offline 成功（18.74 秒，5 项警告）。包含可编辑淡入淡出曲线、预设 / 自定义切换及音频编辑停止归零。
- 再次检查占用后 cargo test --release --locked --offline custom_curve_interpolates_and_survives_history -- --nocapture：1 项通过；直接运行最新测试程序的 stop_rewinds_and_clears_pending_trim_playback：1 项通过。分别覆盖自定义插值与 Undo / Redo 点集恢复，以及停止归零 / 清除片段续播状态。实际 FFmpeg 自定义曲线执行与 GUI 交互仍待验证。
- 本地产物 target/release/unity_yaml_viewer.exe，文件版本 1.2.3，22789632 字节，SHA-256 60B3835778D3C73C79D066C9F2D7FE9044F3B1B1D2807AB779419E3F262BC9AB。日志 target/v1.2.3-audio-edit-build.log、target/v1.2.3-custom-curve-tests.log、target/v1.2.3-stop-rewind-tests.log。未发布。
## 贝塞尔手柄构建与 FFmpeg 兼容修复

- 用户明确授权后检查进程及 EXE 独占访问，无占用并构建 Release。首次音频测试发现当前 FFmpeg 已移除 filter_complex_script 旧参数，改为优先使用 -/filter_complex 文件参数，不识别时回退旧参数；修正后重新检查占用并构建成功。
- cargo test --release --locked --offline audio_edit::tests -- --nocapture：9 项通过，0 失败，包含曲率手柄、历史恢复、预设及真实 FFmpeg 缓存剪切 / 效果。GUI 手柄交互与完整另存为流程仍待验证，未发布。
- 最终产物 target/release/unity_yaml_viewer.exe，文件版本 1.2.3，22744576 字节，SHA-256 FFEE892CE2DC6922EAAAF715A78DDB598906EA22EF143371BBC26C236F1CA8FE。日志 target/v1.2.3-audio-edit-build.log、target/v1.2.3-bezier-tests.log。

## 播放居中跟随与端点幅度构建（2026-10-18）

- 用户明确授权后检查程序进程及目标 EXE 独占访问，无占用；cargo build --release --locked --offline 成功（19.61 秒，6 项警告）。包含淡入起点 / 淡出终点上下拖动、主窗口及音频编辑播放时缩放后 0.1 秒居中跟随；全长未放大时不跟随，两端限制在实际时间轴范围。
- 重新检查占用后编译运行 waveform_follow_centers_playhead_and_clamps_at_both_ends：1 项通过；直接运行最新测试程序 audio_edit::tests：9 项通过、0 失败。覆盖跟随中心 / 两端计算，以及曲线、历史与真实 FFmpeg 缓存处理。0.1 秒交互时机、实际端点拖动、播放 / 暂停及手动浏览仍待 GUI 验证。
- 本地产物 target/release/unity_yaml_viewer.exe，文件版本 1.2.3，22820864 字节，SHA-256 BB3F7906E6C47E8A3008F85A79BA1B7D194DC3AED4E4EDFE0ECCFCDE0A461B05。日志 target/v1.2.3-audio-edit-build.log、target/v1.2.3-wave-follow-tests.log、target/v1.2.3-bezier-tests.log。未发布。
## 页签分组与整组拖拽构建（2026-10-18）

- 用户明确授权后检查程序进程及目标 EXE 独占访问，无占用；cargo build --release --locked --offline 成功（19.13 秒，6 项警告）。包含同后缀超过 3 个自动折叠、统一单成员 / 多成员页签组、整组拖拽、逐项关闭至 3 个原位展开，以及关闭全部期间保持成组与未保存提醒。
- 再次检查程序及测试 EXE 占用后执行 cargo test --release --locked --offline tab_reorder_tests -- --nocapture：3 项通过，0 失败。覆盖整组 / 单成员移动、首尾与跨行插入、成员原位归拢与单成员显示判断；实际 GUI 拖拽、菜单、批量关闭与保存 / 取消、多语言仍待验证。
- 本地产物 target/release/unity_yaml_viewer.exe，文件版本 1.2.3，22823936 字节，SHA-256 F886E9F4957A2836B6AB0B4F019BBDA319A289089E17B3AD6D984201896228DE。日志 target/tab-group-release-build.log、target/tab-group-tests.log。未发布。

## 页签菜单样式与矢量图标构建（2026-10-18）

- 用户明确授权后检查程序进程与目标 EXE 独占访问，无占用；cargo build --release --locked --offline 成功（18.59 秒，6 项警告）。包含页签 SVG 下拉 / 关闭图标，以及参照最近打开的自适应宽度、左对齐单行截断、路径提示和无边框分组菜单。
- 本轮仅样式调整，cargo check --tests --locked --offline 已通过，未重复运行排序测试。实际菜单、深浅主题、DPI 与拖拽前景图标仍待 GUI 验证，未发布。
- 本地产物 target/release/unity_yaml_viewer.exe，文件版本 1.2.3，22854144 字节，SHA-256 7A916C67781E233BF58CA2F8634C4F67BFD92F791DE3BE75DC218C25DACC7FC3。构建日志 target/tab-menu-style-release-build.log。

## 文件堆叠数量与页签高度修复构建（2026-10-18）

- 用户明确授权后检查程序进程与目标 EXE 独占访问，无占用；cargo build --release --locked --offline 成功（19.95 秒，6 项警告）。包含文件堆叠 SVG 图标、组内数量与多位数字宽度适配，以及选中 / 悬停图标绘制不再推进父布局的高度修复。
- 再次检查程序与测试 EXE 占用后执行 cargo test --release --locked --offline tab_reorder_tests -- --nocapture：4 项通过，0 失败。覆盖整组排序、跨行插入、原位归拢，以及三个选中状态和四个鼠标位置下父布局矩形不变（含两位数数量）。实际 GUI、DPI、文件关闭后的数量更新和拖拽动画仍待验证。
- 本地产物 target/release/unity_yaml_viewer.exe，文件版本 1.2.3，22856192 字节，SHA-256 B7A271C2BF180899E5F7111796385CD9387A46062C0B4DEADA2ABAF4FE4C6D20。日志 target/tab-stack-release-build.log、target/tab-stack-tests.log。未发布。

## 文件堆叠效果反馈与提交（2026-10-18）

- 用户实际查看最新构建后反馈文件堆叠效果满意，并授权 Git 提交和推送，明确不发布版本。该反馈确认整体显示效果，不等同于全部 GUI 边界场景、七语言或 DPI 验证完成。
- 本次提交包含此前音频编辑完善、文件堆叠数量、整组拖拽与页签栏高度修复；版本仍为 1.2.3 开发中 / 未发布，不创建发布标签或 Release。

## SVG 与 GIF 循环预览构建（2026-10-18）

- 用户明确授权后检查程序进程与目标 EXE 独占访问，无占用；cargo build --release --locked --offline 成功（21.16 秒，6 项警告）。包含 SVG 只读缩放预览与位图操作禁用，以及 FFmpeg GIF 播放、四种循环模式、帧数 / 每帧秒数和按实际时长分布的帧边界时间轴。
- 检查程序及测试 EXE 占用后编译运行 GIF 专用测试：2 项通过；再通过 Cargo 运行 SVG 渲染测试 1 项、SVG 文件类型识别 1 项、GIF 媒体扩展识别 1 项，合计 5 项通过，0 失败。覆盖循环扩展 / 截断、有限 / 无限 / 自定义计数、可变帧时长与末帧停留计算、viewBox、透明像素、无效 SVG 及尺寸上限。未用测试代替实际 GIF 解码播放 / 循环与 GUI 验证。
- 本地产物 target/release/unity_yaml_viewer.exe，文件版本 1.2.3，23014400 字节，SHA-256 F50D3D32F3949AF2FFB51E105ED353E23920D8EF4C986FD6A1C678E9CF8A5927。构建日志 target/svg-gif-release-build.log，测试日志 target/svg-gif-tests.log、target/svg-render-tests.log、target/reference_types_and_syntaxes_include_common_scripts.log、target/media_extensions_are_case_insensitive_and_do_not_capture_yaml.log。实际界面与真实媒体播放仍待验证，未发布。

## GIF 音频界面与调色板布局构建（2026-10-18）

- 用户明确授权后检查程序进程及目标 EXE 独占访问，无占用；cargo build --release --locked --offline 成功（19.39 秒，6 项警告）。包含 GIF 隐藏音量 / 音轨相关界面、在原音频信息行显示全局 / 局部调色板最大容量；普通视频保持原样。
- 再次检查程序及测试 EXE 占用后执行 cargo test --release --locked --offline gif_playback::tests -- --nocapture：3 项通过，0 失败，覆盖色表容量、循环扩展与策略、可变帧时长 / 末帧时长计算。实际界面位置、音频界面隐藏与真实 GIF 播放仍待 GUI 验证。
- 本地产物 target/release/unity_yaml_viewer.exe，文件版本 1.2.3，23042560 字节，SHA-256 E3B63363273300041214271C86A4152F41C00FBFCB6D6FACA5183A88E1F0EE8F。日志 target/gif-palette-release-build.log、target/gif-palette-tests.log。未发布。

## SVG 背景设置构建（2026-10-18）

- 用户明确授权后检查程序进程与目标 EXE 独占访问，无占用；cargo build --release --locked --offline 成功（19.69 秒，6 项警告）。包含移除 SVG 通道显示、隐藏九宫格入口，以及复用 Prefab 预览的棋盘格 / 灰色 / 自定义背景与重载保留背景设置。
- 再次检查程序及测试 EXE 占用后运行 cargo test --release --locked --offline asset_viewer::svg_preview::tests -- --nocapture：1 项通过，0 失败，覆盖 SVG viewBox、透明像素、无效输入及渲染尺寸上限。背景切换、自定义颜色与重载实际 GUI 仍待验证。
- 本地产物 target/release/unity_yaml_viewer.exe，文件版本 1.2.3，22957568 字节，SHA-256 576E149087C6C5BAF94E22CD924BB9628C793C7202E164F0B4E84686B75EFDE4。日志 target/svg-background-release-build.log、target/svg-background-tests.log。未发布。

## Release 显示标题统一（2026-10-18）

- 按用户要求，仅修改 GitHub Release name 为对应 v版本号：v1.2.3～v1.1.8，以及 v1.1.4～v1.1.0。用户已修改的 v1.1.5～v1.1.7 保留。
- API 回读核对标题；标签名 / 目标提交、正文、附件及草稿 / 预发布状态保持不变，latest API 仍是 v1.2.3。未重新编译或上传附件。
- 标题规则已写入根 AGENTS.md，后续发布只用 v1.x.x 作为显示标题。该规则和发布后状态文档均需用户自行提交 / 推送。
## 1.2.4 视频编辑本地体验构建（2026-10-18）
- 编译前检查：未发现 unity_yaml_viewer 进程，目标 EXE 独占打开检查通过。
- cargo build --release --offline --locked 成功，应用产生 7 条警告；日志：target/video-editor-release-build.log。
- 产物：target/release/unity_yaml_viewer.exe，版本 1.2.4，23310848 字节，SHA-256：DFB00D657DD6A7EF6EEE4BD1DDB87BEAE6205EEB098611323EF4A9C7083121D1。
- 尚未运行应用验证新视频编辑界面与端到端导出；本地构建不代表正式发布。

## 视频裁剪与编辑时间轴体验构建（2026-10-18）

- 用户明确授权编译；编译前未发现程序进程，目标 EXE 独占打开检查通过。
- cargo build --release --offline --locked 成功，应用 7 条警告；日志 target/video-timeline-release-build.log。
- 本次 EXE 包含视频裁剪叠加、九种容器、自定义后缀、独立时间 / 帧刻度编辑轴、顶部范围操作及右上角另存为。
- 产物 target/release/unity_yaml_viewer.exe，文件版本 1.2.4，23319040 字节；SHA-256：60AEE22587CD657F209F2779E35A20DD25B37B058DCF6C856D0CC1F5BC66E065。
- 未运行应用验证实际 GUI 和端到端导出，未发布。前述未重新构建的记录为当时状态，本次构建已包含这些修改。

## 紧凑时间轴与标题对齐体验构建（2026-10-18）

- 用户明确授权；编译前未发现运行进程，目标 EXE 独占打开检查通过。
- cargo build --release --offline --locked 成功，应用保留 7 条警告；日志 target/video-layout-release-build.log。
- 已包含 88 逻辑像素紧凑编辑轴（上方帧刻度、中间选区、底部时间）及导出设置标题底部对齐。
- 产物 target/release/unity_yaml_viewer.exe，版本 1.2.4，23318528 字节；SHA-256：59BB3246C47539AA51F7BEB007D55157E2A7C8C18E60F590FFD11DAAEEFB0D0A。
- 实际 GUI 与导出仍待运行验证，未正式发布。此前未重新构建说明为对应修改当时状态。

## 多轨、字幕与缩放体验构建（2026-10-18）

- 首次编译检查发现目标 EXE 被占用，未启动构建；用户再次明确确认后重新检查，未发现运行进程且目标 EXE 独占打开检查通过。
- cargo build --release --offline --locked 成功，应用保留 7 条警告；日志 target/multitrack-subtitle-release-build.log。
- 本次包含新增视频 / 音频编码、GIF 颜色与抖动、宽高锁链缩放、默认保留与增删多音轨 / 多字幕、语言设置、播放器文字字幕样式与音轨语言跟随等当前修改。
- 产物 target/release/unity_yaml_viewer.exe，文件版本 1.2.4，23634432 字节；SHA-256：90537DBDF44937E46F7FF7BC0652D9B2BC31261235DD65495EF90F42CCD0221F。
- 尚未运行应用进行 GUI 与端到端验收；新增测试仅做编译检查。未正式发布，前文未重新构建说明为各阶段当时状态。

## 导出参数与画面大小布局体验构建（2026-10-18）

- 用户明确授权；重新检查未发现运行进程，目标 EXE 独占打开检查通过。
- cargo build --release --offline --locked 成功，应用保留 7 条警告；日志 target/video-export-settings-release-build.log。
- 本次包含时间轴绿色全高边界 / 黄色倒三角、右侧设置延伸到底部、视频音频采样率选择、目标码率 / 通用帧率 / 兼容编码两遍处理，以及画面大小上下宽高、左侧锁链、右侧现有 Tab 与加宽输入框。
- 产物 target/release/unity_yaml_viewer.exe，文件版本 1.2.4，23651328 字节；SHA-256：3E6CDEBEDCC50211540E73EF68ADBB8FD1A2809A732E290E268B7C0FA87D490F。
- 实际 GUI 与端到端导出待验收；新增测试仅编译未运行。未发布，前文未重新构建说明为对应阶段状态。

## 时间轴与关联按钮完善体验构建（2026-10-18）

- 用户明确授权；编译前未发现运行进程，目标 EXE 独占打开检查通过。
- cargo build --release --offline --locked 成功，应用保留 7 条警告；日志 target/video-timeline-polish-release-build.log。
- 包含 Tab 右侧避让与非浮动滚动条、PS 参考关联按钮、未锁定无底灰色图标、黄色游标连续拖动 / 松开寻址及独立刷新、每帧平均约 12 像素的放大限制、剔除区蓝灰色显示。
- 产物 target/release/unity_yaml_viewer.exe，文件版本 1.2.4，23659008 字节；SHA-256：3E18516F8B71518EBE824682C773E1CCC4C2C2C6877ACC9D394FD318FD4ACADF。
- 实际 GUI 平滑度与布局仍待体验验证，未正式发布；此前未重新构建说明为对应修改阶段状态。

## 侧栏宽度与关联图标样式体验构建（2026-10-18）

- 用户明确授权；编译前未发现运行进程，目标 EXE 独占打开检查通过。
- cargo build --release --offline --locked 成功，应用保留 7 条警告；日志 target/video-panel-link-release-build.log。
- 包含画面大小输入固定宽度、侧栏宽度反馈修复与按文件独立状态、宽高标签对齐，以及关联图标无底框 / 锁定主题蓝 / 未锁定灰色。
- 产物 target/release/unity_yaml_viewer.exe，文件版本 1.2.4，23691776 字节；SHA-256：D43DA798C86C3C93096BDFAD2693EE2B34ECADA1F82A4101BB98CDBCF651CF41。
- 实际 GUI 布局与交互待体验验证，未正式发布；前述未重新构建为对应阶段状态。

## 预览同步与导出参数排版体验构建（2026-10-18）

- 用户明确授权；编译前未发现运行进程，目标 EXE 独占打开检查通过。
- cargo build --release --offline --locked 成功，应用保留 7 条警告；日志 target/video-preview-layout-release-build.log。
- 包含关联括线端点对齐文字中心、画面大小预览同步、质量 / 目标码率 Tab 样式，以及视频封装格式 & 编码格式同行和七语言标题。
- 产物 target/release/unity_yaml_viewer.exe，文件版本 1.2.4，23693824 字节；SHA-256：A4D538F3C354B89810296506D4B6C3B65C58F77A3556FCDCAB37F2DA9D9AAE45。
- 实际 GUI 与端到端导出待体验验收，未正式发布；前文未重新构建说明为对应阶段状态。

## 最新播放列表与时间轴 Release 构建

- 用户明确授权后，已检查目标程序未运行、EXE 可独占打开；cargo build --release --offline --locked 成功（7 条应用警告）。
- 产物：target/release/unity_yaml_viewer.exe；版本 1.2.4；大小 23694336 字节；SHA256：70B57F6243CC2020C7E7AC99E231B9F6261BDF6D257ECC22251301052A28C45F。
- 包含导出完成 / 失败弹窗、播放列表菜单按编辑状态切换（普通与全屏共用）、保存成功退出编辑，以及视频时间轴橙色游标与浅色移除区域配色。实际 GUI 与端到端导出仍待验证，未正式发布。
- 构建日志：target/playlist-timeline-release-build.log。

## CSV / TSV / PSV Release 构建验证

- 用户明确授权后检查程序未运行且目标 EXE 无占用，cargo build --release --offline --locked 成功（7 条应用警告）。
- 版本 1.2.4，产物 target/release/unity_yaml_viewer.exe，大小 23754240 字节，SHA256：203AD2F6513D2BD638B705AAFC93B789CDFE8DF12FE76C3B5147342116CB582B。构建日志 target/delimited-release-build.log。
- 包含 CSV / TSV / PSV 表格预览、原文切换、列宽调整及七语言文案；实际 GUI 与解析测试执行仍待验证。未正式发布。

## 表格编辑 Release 构建验证

- 用户明确授权后检查程序未运行且目标 EXE 可独占打开，cargo build --release --offline --locked 成功（7 条应用警告）。
- 版本 1.2.4；产物 target/release/unity_yaml_viewer.exe；大小 23650304 字节；SHA256：CBAA1FF92A2E53F585FE43065EA2F71D1F7279455B546F10B5B4D3024DCF8B72。日志 target/table-edit-release-build.log。
- 包含 CSV / TSV / PSV 表格固定边缘非浮动滑条、单元格编辑与修改高亮、Ctrl+Z 撤销、保存编辑及放弃编辑。GUI 交互与解析 / 撤销测试执行仍待验证，未正式发布。

## 表格类型检查 Release 构建验证

- 用户明确授权后确认程序未运行、目标 EXE 无占用，cargo build --release --offline --locked 成功（7 条应用警告）。
- 版本 1.2.4；产物 target/release/unity_yaml_viewer.exe；大小 23654912 字节；SHA256：497AB85F0D13475B332492810172A4BB08D8B8A95512BC11AAE4E741FE67EFCB。日志 target/table-validation-release-build.log。
- 包含三种分隔文本的列类型检查、错误标红和数量、上一个 / 下一个双向定位，以及先采样 3 行、不确定再扩展 5 行的策略。实际 GUI 与测试执行待验证，未正式发布。

## 表格查找 Release 构建验证

- 用户明确授权后确认程序未运行且目标 EXE 可独占打开，cargo build --release --offline --locked 成功（7 条应用警告）。
- 版本 1.2.4；产物 target/release/unity_yaml_viewer.exe；大小 23721984 字节；SHA256：B61AD1A5E300117EDF226C8B04B5C6737F46A2C6062055B36FF240EC3DACD6A1。日志 target/table-search-release-build.log。
- 包含表格滚动条常显、简化的上一个 / 下一个文案、单元格查找与淡绿色匹配标记。实际 GUI 与测试执行待验证，未正式发布。

## 分档查找 Release 构建验证

- 用户明确授权后确认程序未运行且目标 EXE 无占用，cargo build --release --offline --locked 成功（7 条应用警告）。
- 版本 1.2.4；产物 target/release/unity_yaml_viewer.exe；大小 23801856 字节；SHA256：197094E0B9EBBF1EF1017336FA3A70101900923A61712BD02BAEE5F3C2B22BD7。日志 target/table-search-tier-release-build.log。
- 包含 Ctrl+F 聚焦查找、小表实时 / 中表延迟 / 大表回车后台查找，以及淡绿匹配标记和前后定位。测试实际执行、GUI 交互和性能仍待验证，未正式发布。

## 表格查找导航布局修复 Release 构建

- 用户明确授权后确认程序未运行且 EXE 可独占打开，cargo build --release --offline --locked 成功（7 条应用警告）。
- 版本 1.2.4；产物 target/release/unity_yaml_viewer.exe；大小 23758336 字节；SHA256：80298AF76ABF56C861C2555001DA834C9A8CADA49086D61334AC7B750D2E7EA8。日志 target/table-toolbar-release-build.log。
- 包含匹配导航栏限制单行高度、恢复表格视口的布局修复。实际 GUI 仍待运行验证，未正式发布。

## 单元格编辑栏与翻译清理 Release 构建

- 用户明确授权后确认程序未运行且目标 EXE 可独占打开，cargo build --release --offline --locked 成功（7 条应用警告）。
- 版本 1.2.4；产物 target/release/unity_yaml_viewer.exe；大小 23707648 字节；SHA256：DD39601D9A83472FA232A6E18559FF17DB5D9974A2E488C41B4B42874AB281B7。日志 target/table-cell-bar-release-build.log。
- 包含紧凑双行表格工具栏、悬浮提示去重、字母列标 / 从零行号、同步单元格编辑栏及 173 条废弃翻译清理。实际 GUI 和测试执行仍待验证，未正式发布。

## 表格界面细节 Release 构建

- 用户明确授权后确认程序未运行且目标 EXE 可独占打开，cargo build --release --offline --locked 成功（7 条应用警告）。
- 版本 1.2.4；产物 target/release/unity_yaml_viewer.exe；大小 23718400 字节；SHA256：459BF7E596C03530D28E143C4DF57E2635B21FA6531DEDAB2B2E9F78BF301155。日志 target/table-polish-release-build.log。
- 包含高对比常显滑条、文件名同行操作按钮、工具栏分隔间距、地址对齐和弱化文字色，以及 1 px 选中描边。实际 GUI 交互仍待验证，未正式发布。

## JSON 对象与数组识别 Release 构建

- 用户明确授权后确认程序未运行且目标 EXE 可独占打开，cargo build --release --offline --locked 成功（7 条应用警告）。
- 版本 1.2.4；产物 target/release/unity_yaml_viewer.exe；大小 23726080 字节；SHA256：A43EFC4E0372110CB3EE4148DC9EFDC99F0D4848EB0513BEC55DBBBDE0638887。日志 target/table-json-kind-release-build.log。
- 包含 JSON 对象 / 数组类型识别与校验、编辑栏移到分隔线上方，以及顶部搜索展开隐藏指令查看。实际 GUI 与测试执行仍待验证，未正式发布。

## 每日更新检查与材质预览 Tab 构建（2026-10-19）

- 用户明确授权后重新检查程序未运行、目标 EXE 可独占访问；cargo build --release --offline --locked 成功，7 条应用警告。
- 包含启动自动检查更新每 24 小时最多一次、材质 Shader 预览 2D / 3D 主题 Tab 样式。
- 产物 target/release/unity_yaml_viewer.exe；文件版本 1.2.4；大小 23710720 字节；SHA-256：10F1E471C5A42250A03E1CF14A9C1D81C8AD983DF1CAA3BA520ABBD6DA002D04。日志 target/latest-release-build.log。
- 实际 GUI 与跨重启节流尚未运行验证，本次为本地构建，未更新 GitHub Release。

## 材质节点控件缩放修复构建（2026-10-19）

- 用户明确授权后检查程序未运行、EXE 可独占访问；cargo build --release --offline --locked 成功（7 条应用警告）。
- 包含 2D / 3D Tab 及背景 / 模型 / Cull / Blend 下拉框与菜单的缩放修复。
- 产物 target/release/unity_yaml_viewer.exe；文件版本 1.2.4；大小 23719424 字节；SHA-256：C602164FB2E96B54ADFB470C2F9314E7BA421E0BBBDC1D9D674A89D09DD84BE5。日志 target/material-zoom-release-build.log。
- 实际缩放与菜单 GUI 待体验验证，未发布。

## 九宫格方向对齐修复构建（2026-10-19）

- 用户明确授权后检查程序未运行、目标 EXE 可独占访问；cargo build --release --offline --locked 成功（7 条应用警告）。
- 包含九宫格精简方向中心区 4 倍数对齐、未精简方向透明外补与零 Border，以及七语言关于摘要。
- 产物 target/release/unity_yaml_viewer.exe；文件版本 1.2.4；大小 23724032 字节；SHA-256：4FECFA2B5D0E4774D75A4D9CE3E24ED5B21E500F7F93900D29A18ECAF320E698。日志 target/nine-slice-align-release-build.log。
- 实际 GUI 与测试执行仍待验证；本次仅本地构建，未发布。

## 四方连续图正式配置本地构建（2026-10-20）

- 用户明确授权编译后，检查 unity_yaml_viewer 进程未运行、目标 EXE 可独占访问；cargo build --release --locked --offline 成功，耗时 34.11 秒，8 项应用警告。
- 包含独立四方连续图弹窗、精确最小循环提取、多图案排列、错位、间距、平铺预览和 PNG 另存；版本 1.2.4。
- 产物：target/release/unity_yaml_viewer.exe；大小 23906816 字节；SHA-256：ED1C77F789769CC640F6F613BDE07E801D13BD8B63F5C77CF245951832CA013D。构建日志：target/seamless-release-build.log。
- 本次仅本地构建，未发布、未启动程序；回归测试执行、真实素材、独立弹窗及七语言 GUI 验证仍待完成。

## 连续图后续源码修改（2026-10-20，未重新构建）

- 本地已加入拖入图案自动添加、列表移除 / 编号维护、自动后台实时预览、独立参数滚动、左侧编辑 / 右侧平铺，移除原图显示和生成按钮。
- 支持按排列位置独立选中、拖动和 X / Y 输入，以及“单图双排错位”预设；图案透明补齐 4 倍数，格距自动兼顾 4 和错位分母，导出按完整周期生成最小 4 对齐循环。
- cargo check --tests --locked --offline、七语言静态检查（1033 条）和 git diff --check 通过；新增与更新回归用例未执行，真实界面 / 拖放 / 导出待验证。
- 现有 target/release/unity_yaml_viewer.exe 为前文记录的 34.11 秒构建，不包含上述后续源码。用户本轮未再次要求编译，未生成新 EXE 或发布；下次构建仍须明确授权并检查进程与目标 EXE 独占访问。

## 连续图实时编辑本地构建（2026-10-20）

- 用户明确授权后，检查 unity_yaml_viewer 进程未运行、目标 EXE 可独占访问；cargo build --release --locked --offline 成功，耗时 32.51 秒，8 项应用既有警告。
- 包含拖入图案及列表移除、自动实时预览、左右编辑 / 平铺布局、单图双排错位、独立位置拖动和 4 倍数补齐；不显示原图，无手动生成按钮。
- 产物：target/release/unity_yaml_viewer.exe；文件版本 1.2.4；大小 23937536 字节；SHA-256：DC43BA68FCDB7EEF1C368E6B4D3656BF58B2074C937732AE76E3CB0DD696DD0A。日志：target/seamless-live-release-build.log。
- 本次仅本地构建，未发布、未启动程序；回归断言执行、真实 GUI / 拖放 / 拖动手感 / PNG 输出验证仍待完成。

## 连续图三栏与画布自动扩展本地构建（2026-10-20）

- 用户明确授权后检查 unity_yaml_viewer 进程未运行、目标 EXE 可独占访问；cargo build --release --locked --offline 成功，耗时 31.77 秒，8 项应用既有警告。
- 包含实时编辑 / 最小循环单元 / 连续平铺三栏，移动图案自动扩展四侧画布、4 倍数补齐、固定拖动换算比例，以及此前图案拖入、移除、双排错位和实时预览功能。
- 产物：target/release/unity_yaml_viewer.exe；文件版本 1.2.4；大小 23936512 字节；SHA-256：3FFDF670E5219F10C0DDA7C653CCB4C40BD1822FFACF35CB80BFF4474EE7270C。日志：target/seamless-expand-release-build.log。
- 本次仅本地构建，未发布、未启动程序；真实 GUI / 拖动手感 / 系统拖放 / PNG 输出及回归断言执行仍待验证。

## 固定编辑画布与弹窗边界修正本地构建（2026-10-20）

- 用户明确授权后，确认 unity_yaml_viewer 进程未运行、目标 EXE 可独占访问；cargo build --release --locked --offline 成功，耗时 30.86 秒，8 项应用既有警告。
- 包含固定虚拟编辑视口、缩放 / 平移、独立元素拖动、无循环副本编辑、间距同步，以及三栏 / 4 对齐 / 图案拖入等既有功能；同时包含共享弹窗先居中主窗口再修正屏幕工作区越界、过大窗口缩小。
- 产物：target/release/unity_yaml_viewer.exe；文件版本 1.2.4；大小 24113664 字节；SHA-256：B6234ECBFBC578981845F0205D70C40F078537D023E7D1C9C5D9F503166A01A0。日志：target/seamless-world-canvas-release-build.log。
- 本次仅本地构建，未发布、未启动程序；真实 GUI / 缩放平移 / 间距联动 / 多屏边界 / PNG 输出及回归断言执行仍待验证。

## 拖动修复与工具栏列表调整本地构建（2026-10-20）

- 用户明确授权后检查 unity_yaml_viewer 进程未运行、目标 EXE 可独占访问；cargo build --release --locked --offline 成功，耗时 33.69 秒，8 项应用既有警告。
- 包含图案连续拖动累计位移修复、真实按下点命中、边框开关与 PNG 另存工具栏归位、图案列表最长名称宽度及居左、移除底部重复像素尺寸，保留此前固定画布、三栏和弹窗边界修正。
- 产物：target/release/unity_yaml_viewer.exe；文件版本 1.2.4；大小 24151552 字节；SHA-256：BD6A36E2D919A48E16595342EDBFCDBFA76D0BA032F0F64950D7A4A80853844F。日志：target/seamless-drag-toolbar-release-build.log。
- 本次仅本地构建，未发布、未启动程序；连续拖动手感、工具栏 / 列表 GUI、七语言与 PNG 输出及回归断言执行仍待验证。

## 自定义循环宽高与主题 Tab 本地构建（2026-10-20）

- 用户明确授权后检查 unity_yaml_viewer 进程未运行、目标 EXE 可独占访问；cargo build --release --locked --offline 成功，耗时 31.04 秒，8 项应用既有警告。
- 包含自定义循环宽高 / 4 对齐裁剪及补背景、提取与制作 / 排列方式主题 Tab，以及图案列表固定左内边距文字绘制，保留此前拖动修复和工具栏调整。
- 产物：target/release/unity_yaml_viewer.exe；文件版本 1.2.4；大小 24105984 字节；SHA-256：53ADA538A237D0929B020A28B74814399D820592BBDD59D332DD6DE15BBF88D7。日志：target/seamless-custom-size-tabs-release-build.log。
- 本次仅本地构建，未发布、未启动程序；自定义宽高、Tab 深浅主题、图案文字左对齐等真实 GUI 与回归断言执行仍待验证。

## 无更小循环回退原图本地构建（2026-10-20）

- 用户明确授权后检查 unity_yaml_viewer 进程未运行、目标 EXE 可独占访问；cargo build --release --locked --offline 成功，耗时 34.26 秒，8 项应用既有警告。
- 包含提取不到更小循环时直接显示原图并用于平铺、保留原始像素和尺寸的回退逻辑，保留此前自定义循环宽高、主题 Tab、列表居左、连续拖动和工具栏修改。
- 产物：target/release/unity_yaml_viewer.exe；文件版本 1.2.4；大小 24135168 字节；SHA-256：CD3BC0CBDB28C597E869067158B9395A0E7BAD4E388DF776660DD7EC0780215F。日志：target/seamless-original-fallback-release-build.log。
- 本次仅本地构建，未发布、未启动程序；原图回退 / 平铺、提示及真实 GUI 与回归断言执行仍待验证。

## 升级 1.2.5

发布后改动已统一归入 docs/versions/1.2.5.md；升级前逐轮过程移至 docs/versions/archive/1.2.5-development-history.md。关于窗口当前版 4 条简短摘要、默认 1.2.5 / 1.2.4，1.2.3 及更早历史默认收起；原本地 1.2.4 EXE 已被本次 1.2.5 构建替换。

### 本轮 1.2.5 验证与本地产物（2026-10-20）

- 用户明确授权重新编译，编译前检查程序未运行、目标 EXE 可独占访问，未自动关闭程序。
- cargo check --tests --locked --offline 通过；45 项相关回归实际执行并通过：四方连续图 16、九宫格 22、弹窗定位 5、本地化 2。其余测试未执行，不代表完整应用回归。
- cargo build --release --locked --offline 成功（42.58 秒，8 项既有应用警告）。日志：target/v1.2.5-release-build.log；测试日志：target/v1.2.5-seamless-tests.log、target/v1.2.5-asset_viewer-nine_slice-tests.log、target/v1.2.5-native_window-tests.log、target/v1.2.5-localization-tests-tests.log。
- 产物：target/release/unity_yaml_viewer.exe；文件版本 1.2.5；大小 24090112 字节；SHA-256：8CE57ADF24DCE0A8C6F7D63C5E62FC6DADC2F1924A26919C30F4E032316ABD76。
- 本次未启动 GUI，未创建 GitHub Release、上传附件或改动标签；正式发布的 1.2.4 保持不变。完整运行验证仍按上方待验证范围执行。

## 1.2.5 已正式发布

### GitHub 正式发布（2026-10-20）

- [v1.2.5](https://github.com/EkyoZZ/UnityYAMLViewer/releases/tag/v1.2.5) 已于北京时间 2026-10-20 18:55:24 发布；显示标题仅为 v1.2.5，非草稿 / 非预发布，latest 接口核对为本版。Release ID：418294717。
- 标签 v1.2.5 指向 c13784c68dd5b2d830ba784f626e1b3cbc31f192，与本次构建源码一致，发布时远程 master 为该提交。
- 附件 UnityYAMLViewer-v1.2.5-windows-x64.exe，24,090,112 字节；GitHub asset.digest 与本地 SHA-256 一致：8CE57ADF24DCE0A8C6F7D63C5E62FC6DADC2F1924A26919C30F4E032316ABD76。
- 上传在草稿阶段完成状态、大小和摘要核验后正式发布；发布过程未重新编译、未改变旧版标签或附件。证据：target/v1.2.5-published.json。
- 45 项相关回归通过；完整 GUI、多屏 / DPI 和端到端输出仍未全部覆盖，发布成功不等同完整回归通过。发布后记录为本地文档更新，未自动提交或推送此状态记录。

## 序列工具本地构建（2026-10-21）

- 用户明确授权编译；构建前检查 unity_yaml_viewer 进程未运行、目标 EXE 可独占访问。
- `cargo build --release --locked --offline` 成功，耗时 33.23 秒，8 项既有应用警告。日志：`target/sequence-release-build.log`。
- 产物：`target/release/unity_yaml_viewer.exe`，版本仍为 1.2.6，大小 24482816 字节，SHA-256：`8BD8D276D7AEFFE7C9EFBA927457A443DEA451E6598883DF541E7806A429B5A9`。包含序列拆分 / 制作、排序移除、共同最小尺寸裁剪、双向 Padding、4 对齐与无空格自动排列。
- 本轮未执行自动测试或启动 GUI；此前 `cargo check --tests --locked --offline` 通过，测试仅编译检查。实际导出、界面与七语言、关于历史折叠仍待运行验证。
- 仅完成本地构建，未提交 / 推送、未发布新版或更改现有 Release / 标签 / 附件。

## 序列左右布局与预览本地构建（2026-10-21）

- 用户明确授权编译；构建前确认程序未运行、目标 EXE 可独占访问。
- `cargo build --release --locked --offline` 成功（45.27 秒，8 项既有应用警告）；日志 `target/sequence-preview-release-build.log`。
- 产物：`target/release/unity_yaml_viewer.exe`，版本仍为 1.2.6；大小 24571392 字节；SHA-256：`F1AE57A3E1236002654C52A25B000075C346F3DDD3C90E176AB04903AA65FE99`。包含左右布局、主题 Tab、右上方导出、整图分格和点击单帧预览。
- 本轮未启动 GUI 或执行自动测试；此前编译检查通过，界面布局、不同 DPI、分格点选与导出结果对照、七语言及关于历史折叠仍待运行验证。
- 仅本地构建，未提交 / 推送，未修改现有 Release、标签或附件。

## 序列最新功能本地构建（2026-10-21）

- 用户明确授权编译；首次检查目标文件被占用（Windows 错误 32），未启动构建。用户再次确认后重新检查，程序未运行且目标 EXE 可独占访问，未自动关闭程序或绕过占用。
- `cargo build --release --locked --offline` 成功（36.49 秒，8 项既有应用警告）；日志 `target/sequence-latest-release-build.log`。
- 产物：`target/release/unity_yaml_viewer.exe`，版本仍为 1.2.6，大小 24582656 字节，SHA-256：`EFFBF03D5F29F74C7D23ED7889607458BE60D0C23B3507409148909A7B1DC1BA`。
- 包含左预览 / 右设置、智能识别行列、拆分命名和空白 / 非法字符红字检查、主题 Tab 等高绿色导出按钮、制作拖入图片、单格居中及可选图片边框、拆分可选居中透明补齐为 4 的倍数。补白整数分配：1 像素放右 / 下，2 像素两侧各 1，3 像素左 / 上 1、右 / 下 2，不产生插值。
- 本轮未执行自动测试或启动 GUI；相关测试此前仅通过编译检查。实际识别、拖入、命名 / 导出、预览边框、七语言和关于历史折叠仍待运行验证。
- 仅本地构建，未提交 / 推送，未更改现有 Release、标签或附件。

## 序列预览与布局更新本地构建（2026-10-21）

- 用户明确授权编译；构建前确认程序未运行、目标 EXE 可独占访问。
- `cargo build --release --locked --offline` 成功（32.41 秒，8 项既有应用警告）；日志 `target/sequence-ui-release-build.log`。
- 产物：`target/release/unity_yaml_viewer.exe`，版本仍为 1.2.6；大小 24742400 字节；SHA-256：`205B129E57E76052DA065D01A74BB7CF5895BD921E496D4599BBF65980C10D37`。
- 包含拆分参数顺序、单格与补齐尺寸摘要、智能识别改进、右侧等比单帧预览及前后切换、顶部共享背景设置和命名输入框自适应宽度。
- 本轮未启动 GUI 或执行自动测试；相关测试仅通过编译检查，用户原始 PNG 尚未取得，不能宣称实际识别为 5 × 3 已验证。界面、比例、识别、导出、七语言及关于历史折叠待运行验证。
- 仅本地构建，未提交 / 推送，未修改现有 Release、标签或附件。

## 序列 meta 与制作排列更新本地构建（2026-10-21）

- 用户明确授权编译；构建前确认程序未运行、目标 EXE 可独占访问。
- `cargo build --release --locked --offline` 成功（37.47 秒，8 项既有应用警告）；日志 `target/sequence-meta-layout-release-build.log`。
- 产物：`target/release/unity_yaml_viewer.exe`，版本仍为 1.2.6；大小 24746496 字节；SHA-256：`43F1B18FACAFE2DAE08E03C262D55EFECDE88E7FEB1AAD8FA05F9886C27C5311`。
- 包含导出成功通知、拆分末端补边排除、Multiple meta 优先切片、当前图片默认参与制作且可移除、矩形优先 / 不留空格排列、列表与单帧双向选择、图片名显示和手动行列联动。
- 本轮未启动 GUI 或执行自动测试；相关测试仅通过编译检查。实际 meta、分格与导出结果、图片列表点选 / 滚动 / 移除、行列联动、七语言和关于历史折叠待运行验证。
- 仅本地构建，未提交 / 推送，未修改现有 Release、标签或附件。

## 序列缩放、间隔和 tpsheet 本地构建（2026-10-21）

- 用户明确授权编译；构建前确认程序未运行、目标 EXE 可独占访问。
- `cargo build --release --locked --offline` 成功（33.61 秒，8 项既有应用警告）；日志 `target/sequence-tpsheet-release-build.log`。
- 产物：`target/release/unity_yaml_viewer.exe`，版本仍为 1.2.6；大小 24706560 字节；SHA-256：`01CCEEA504A9EBA442E52CB3F0E138BD065BACE577B07C12929FF57C9C3BC73C`。
- 包含拆分拖入自动切换制作、单图宽高与比例联动、裁剪后缩放、水平 / 垂直 Padding 与右下 4 对齐、自动排列同排 Tab 与下方候选、可选同步导出 Unity tpsheet。
- 本轮未启动 GUI 或执行自动测试；相关测试仅通过编译检查。Unity / TexturePacker Importer 实际导入未验证；界面、缩放 / 间隔、导出与覆盖、七语言和关于历史折叠待运行验证。
- 仅本地构建，未提交 / 推送，未修改现有 Release、标签或附件。

## 序列居中、播放与预览操作本地构建（2026-10-21）

- 用户明确授权编译；构建前确认程序未运行、目标 EXE 可独占访问。
- `cargo build --release --locked --offline` 成功（35.30 秒，8 项既有应用警告）；日志 `target/sequence-centered-release-build.log`。
- 产物：`target/release/unity_yaml_viewer.exe`，版本仍为 1.2.6；大小 24698368 字节；SHA-256：`EE90BCDC25635A836EA24E8CCB02B9BD9016C379F7F13571AC948D0A59E240F7`。
- 包含同组图片自动加入与自然排序、拆分按钮同行、播放 / 帧率 / 循环开关、滚轮缩放与拖动平移、显式适应窗口按钮、制作图片在最终格子内居中及 tpsheet 坐标同步、单帧图片名 / 实际尺寸 / 缩放合并显示。
- 本轮未启动 GUI 或执行自动测试；相关测试仅通过编译检查。实际粒子序列效果、Unity tpsheet 导入、自动加入、播放与缩放交互、七语言及关于历史折叠待运行验证。
- 仅本地构建，未提交 / 推送，未修改现有 Release、标签或附件。

## 序列播放工具栏对齐本地构建（2026-10-21）

- 用户明确授权编译；构建前确认程序未运行、目标 EXE 可独占访问。
- `cargo build --release --locked --offline` 成功（38.37 秒，8 项既有应用警告）；日志 `target/sequence-toolbar-release-build.log`。
- 产物：`target/release/unity_yaml_viewer.exe`，版本仍为 1.2.6；大小 24749568 字节；SHA-256：`6E89BA5105DBF77A3EF0043E1440A8A132E20E348C42C7A2C20BD3D0624BD68D`。
- 包含单帧播放工具栏垂直居中及按钮 / 帧率输入高度对齐。
- 本轮未启动 GUI 或执行自动测试；实际对齐、DPI、七语言及关于历史折叠待运行验证，Unity tpsheet 导入也尚未验证。
- 仅本地构建，未提交 / 推送，未修改现有 Release、标签或附件。

## 原图尺寸初始化与保存按钮本地构建（2026-10-21）

- 用户明确授权编译；构建前确认程序未运行、目标 EXE 可独占访问。
- `cargo build --release --locked --offline` 成功（33.64 秒，8 项既有应用警告）；日志 `target/sequence-original-save32-release-build.log`。
- 产物：`target/release/unity_yaml_viewer.exe`，版本仍为 1.2.6；大小 24701440 字节；SHA-256：`8E788887527483F6308267E214B0A590808CA1E7AF12CE806A11710A4BBDC41E`。
- 包含制作首次按原图实际宽高 / 100% 初始化，以及四方连续图另存为按钮高度 32 逻辑像素。
- 本轮未启动 GUI 或执行自动测试；相关测试仅通过编译检查，实际原图初始化、按钮高度、DPI、七语言及关于历史折叠待运行验证；Unity tpsheet 导入仍未验证。
- 仅本地构建，未提交 / 推送，未修改现有 Release、标签或附件。

## 序列多余留白修复本地构建（2026-10-21）

- 用户明确授权编译；构建前确认程序未运行、目标 EXE 可独占访问。
- `cargo build --release --locked --offline` 成功（35.04 秒，8 项既有应用警告）；日志 `target/sequence-spacing-release-build.log`。
- 产物：`target/release/unity_yaml_viewer.exe`，版本仍为 1.2.6；大小 24701952 字节；SHA-256：`C9B7602A795431504DEDAC9AA14BF8F389F8D09D4D95C076197251E3938BE25A`。
- 包含单帧播放栏上下多余留白修复，以及识别 / 导出状态提示移入右侧设置区、避免顶部整行空白。
- 本轮未启动 GUI 或执行自动测试；相关测试仅通过编译检查，实际两模式布局、识别前后状态、窗口缩放 / DPI、七语言及关于历史折叠待运行验证。
- 仅本地构建，未提交 / 推送，未修改现有 Release、标签或附件。

## 通道 Alpha 与组件手动路径本地构建（2026-10-21）

- 用户明确授权编译；构建前确认程序未运行、目标 EXE 可独占访问。
- `cargo build --release --locked --offline` 成功（32.84 秒，8 项既有应用警告）；日志 `target/manual-component-paths-release-build.log`。
- 产物：`target/release/unity_yaml_viewer.exe`，版本仍为 1.2.6；大小 24836096 字节；SHA-256：`6B95AE9EEA39E4F1D329A8EFBEEB2A721B8A94968819C139269DD682916C4720`。
- 包含 R / G / B 应用 Alpha 开关，以及独立 FFmpeg、FFprobe 和 PDFium DLL 手动路径、保存 / 恢复自动功能，无需修改 PATH。
- 本轮未启动 GUI 或执行自动测试；相关测试仅通过编译检查。实际通道预览、手动组件验证与调用、持久化 / 重试、七语言及关于历史折叠待运行验证。
- 仅本地构建，未提交 / 推送，未修改现有 Release、标签或附件。

## 四边补边、GIF／PNG 与序列去底本地构建（2026-10-21）

- 用户明确授权编译；构建前未发现程序进程，目标 EXE 可独占访问。
- `cargo build --release --locked --offline` 成功（35.28 秒，8 项既有警告）；日志 `target/sequence-gif-key-release-build.log`。
- 产物：`target/release/unity_yaml_viewer.exe`，版本仍为 1.2.6；大小 24872960 字节；SHA-256：`2998F7B2E845A5CF5847E983185935ECFC79C210B1DDF6B46FD8F77DB5A2E268`。
- 包含拆分四方向补边、GIF 帧率/颜色压缩/滤波/循环设置、GIF 转视频、GIF 与视频导出 PNG 序列、制作/拆分转入视频编辑、视频导出底色，以及制作/拆分共用吸色去底、容差遮罩、边缘柔化与去色边。
- FFmpeg 等价链路样例验证与编译检查已完成；本轮未启动 GUI 或执行 Rust 测试，实际取色/容差预览、窗口交互、导出、缓存生命周期、七语言及关于历史折叠仍待运行验证。
- 仅本地构建，未提交/推送，未修改现有 Release、标签或附件。
## 去水印、序列历史与缓存帧预览本地构建（2026-10-21）

- 用户明确授权编译；构建前未发现程序进程，目标 EXE 可独占访问。
- `cargo build --release --locked --offline` 成功（41.83 秒，8 项既有应用警告）；日志 `target/watermark-sequence-preview-release-build.log`。
- 产物：`target/release/unity_yaml_viewer.exe`，版本仍为 1.2.6；大小 25229824 字节；SHA-256：`D7260775B10A95D3C941B6835F5972323CFAAFA520512E97F44809BEA27FCCD6`。
- 包含吸取底色操作指引/取色光标与候选色值、独立蒙版去水印/去底色及结果缓存、制作和拆分序列操作撤销/重做、序列转 GIF/视频直接读取缓存 PNG 的首帧/逐帧定位/播放及透明棋盘背景；转换默认取序列预览 FPS。
- 本轮未启动 GUI 或执行 Rust 测试；新增测试仅通过此前编译检查。实际蒙版修补效果、历史手势归并、缓存保存、窗口交互、序列首帧和播放/定位/暂停、七语言及关于历史折叠仍待运行验证。
- 仅本地构建，未提交/推送，未修改现有 Release、标签或附件。
## 相似水印、空帧与预览边界更新本地构建（2026-10-21）

- 用户明确授权编译；构建前未发现程序进程，目标 EXE 可独占访问。
- `cargo build --release --locked --offline` 成功（43.85 秒，8 项既有应用警告）；日志 `target/latest-media-watermark-release-build.log`。
- 产物：`target/release/unity_yaml_viewer.exe`，版本仍为 1.2.6；大小 25327616 字节；SHA-256：`CA0B71ADBBA1CBF2852F734AA7B5AE9010BB648D98A29380408C862BC20CB187`。
- 包含单样本本地相似水印查找/一键修补、去水印背景 Tab 左上角布局、四方连续图预览顶部对齐、拆分跳过透明空帧、视频选区终点预览排除边界、GIF 默认 Bicubic＋Sierra2 4A，以及音视频/GIF 同名文件编码成功后替换。
- 此前编译检查通过；本轮未执行 Rust 测试或启动 GUI。实际匹配/修补效果、空帧播放导出、选区末帧停留、文件覆盖与失败保护、窗口布局、七语言及关于历史折叠待运行验证。
- 仅本地构建，未提交/推送，未修改现有 Release、标签或附件。
## 紧凑补边标签与隐藏去水印入口本地构建（2026-10-22）

- 用户明确授权编译；构建前未发现程序进程，目标 EXE 可独占访问。
- `cargo build --release --locked --offline` 成功（37.49 秒，8 项既有应用警告）；日志 `target/compact-padding-hidden-watermark-release-build.log`。
- 产物：`target/release/unity_yaml_viewer.exe`，版本仍为 1.2.6；大小 25338880 字节；SHA-256：`AAE68E92E45B789E7CD5E6532AA547A6181227DF7A43610B5130C1543343FB2B`。
- 包含拆分“忽略补边：上/下/左/右”紧凑分组输入，以及按用户要求隐藏图片去水印入口；去水印实现保留，序列去底色继续可用。
- 本轮未启动 GUI 或执行 Rust 测试；实际标签布局、入口隐藏、序列去底色、七语言和关于历史折叠待运行验证。
- 仅本地构建，未提交/推送，未修改现有 Release、标签或附件。

## 1.2.7 发布准备（2026-10-22）

- 用户明确授权升级为 1.2.7 并重新编译，确认本版增量新增与优化已经验证无问题；去水印入口继续隐藏。
- 已将 v1.2.6 发布之后的开发内容迁入 docs/versions/1.2.7.md 和 archive/1.2.7-development-history.md；恢复 1.2.6 已发布范围并保留发布证据，准备 docs/releases/1.2.7.md，更新版本索引及 CHANGELOG。
- Cargo.toml／Cargo.lock／EXE 均为 1.2.7；关于默认 1.2.7 与 1.2.6，其他版本折叠，保留旧摘要及七语言。1345 条七语言、版本顺序、重开重置与 diff 静态检查通过；本轮未启动 GUI 或重新执行自动测试。
- 编译前确认程序未运行且原目标 EXE 可独占访问；cargo build --release --locked --offline 成功，37.54 秒，8 项既有应用警告。日志 target/v1.2.7-release-build.log。
- 原始产物 target/release/unity_yaml_viewer.exe；发布候选 target/releases/v1.2.7/UnityYAMLViewer-v1.2.7-windows-x64.exe；25283584 字节；SHA-256：B5C1C2F5157BE23553BCAA1AFCB17FFF8F988D926CE6DB02A881415349A16D48。校验文件同目录 SHA256SUMS.txt。
- 构建来源：HEAD 95355a69352a66c9671515689ec6821f90bfccc8 加本轮未提交版本／关于改动；完整构建输入摘要 target/v1.2.7-build-manifest.json。用户提交后、发布前核对输入摘要，若源码改变则重新编译。
- 用户自行提交 Git，等待其提交后另行明确通知才发布 GitHub；本轮未提交、推送、打标签、创建 Release 或上传附件。发布标题仅 v1.2.7。


## 1.2.7 GitHub 正式发布（2026-10-22）

- 用户在提交后明确授权发布；目标提交 `17a51c6c9e249780361e649c8cc73b0dcbd27cff`，与远端 master 一致，构建输入及发布附件校验全部匹配。
- 北京时间 2026-10-22 14:58:04 正式发布 https://github.com/EkyoZZ/UnityYAMLViewer/releases/tag/v1.2.7；Release ID 420396003，标题 v1.2.7，非草稿／非预发布，latest 已核验。
- 附件 UnityYAMLViewer-v1.2.7-windows-x64.exe，25,283,584 字节；GitHub digest 与本地 SHA-256 一致：B5C1C2F5157BE23553BCAA1AFCB17FFF8F988D926CE6DB02A881415349A16D48。先上传验证，再转正式发布，未重新构建、未修改旧版标签或附件。
- 发布证据 target/v1.2.7-published.json；发布后已更新本地版本记录、索引和发布状态，未自动提交或推送这些文档。

## 目录图片浏览本地构建（2026-10-22，未发布）

- 用户明确授权编译；检查程序未运行、目标 EXE 可独占访问后，cargo build --release --locked --offline 成功（36.44 秒，8 项工程警告）。
- 产物：target/release/unity_yaml_viewer.exe；版本 1.2.7；大小：25388544 字节；SHA-256：7FE1B1F310CA93EA20CB607F4FFEA4B7FE002EF944511FD11E20A3B4B1E93B47。
- 构建日志：target/image-browser-release-build.log。实际界面仍待运行验证，未上传或更新 GitHub Release。

## 固定底部缩略图布局本地构建（2026-10-22，未发布）

- 用户再次明确授权编译；检查程序未运行、目标 EXE 可独占访问后，cargo build --release --locked --offline 成功（33.37 秒，8 项工程警告）。
- 产物：target/release/unity_yaml_viewer.exe；版本 1.2.7；大小：25392128 字节；SHA-256：6F85699826A7DEA15D7DBEB3790D4752269E1B62A6358E0901142832E21980DF。
- 构建日志：target/image-browser-layout-release-build.log。固定底栏布局待实际界面验证，未更新 GitHub Release。

## 缩略图选中与路径提示本地构建（2026-10-22，未发布）

- 用户明确授权编译；检查程序未运行、目标 EXE 可独占访问后，cargo build --release --locked --offline 成功（35.42 秒，8 项工程警告）。
- 产物：target/release/unity_yaml_viewer.exe；版本 1.2.7；大小：25355264 字节；SHA-256：CAE58B8C3AB7B8CA5853F763AE4645162374C7FE20EAB64F9CC007222D2CC64A。
- 日志：target/image-browser-selection-release-build.log。含缩略图下移、圆形导航、蓝色选中线框和路径悬停提示；实际界面待确认，未更新 GitHub Release。

## 图片浏览细调与缩放菜单本地构建（2026-10-22，未发布）

- 用户授权并确认程序未运行、目标 EXE 可独占访问后，cargo build --release --locked --offline 成功（35.19 秒，8 项工程警告）。
- 产物：target/release/unity_yaml_viewer.exe；版本 1.2.7；大小：25338368 字节；SHA-256：17D990FB3930B16F3CC5636D9101407DA9B08728563660FFC3C6D22C25F57B7C。
- 日志：target/image-browser-refinements-release-build.log。含比例快捷菜单、多图位置、四方向键、图片边界修复与 2 像素选中框；实际运行待验证，未更新 GitHub Release。

## 设置与菜单对齐本地构建（2026-10-22，未发布）

- 用户授权并确认程序未运行、目标 EXE 可独占访问后，cargo build --release --locked --offline 成功（35.03 秒，8 项工程警告）。
- 产物：target/release/unity_yaml_viewer.exe；版本 1.2.7；大小：25345536 字节；SHA-256：D504F4FF0E0C2C9AD3C42A6584BD36D6D7310EE38FCBDDE235802C44DFD292A5。
- 日志：target/image-preview-settings-release-build.log；包含浅色底栏、预览设置更名、默认多图模式开关与菜单宽度对齐，实际运行待验证，未更新 GitHub Release。

## 透明缩略图最终样式本地构建（2026-10-22，未发布）

- 用户明确授权；编译前确认程序未运行且目标 EXE 可独占访问，cargo build --release --locked --offline 成功（39.46 秒，8 项工程警告）。
- 产物：target/release/unity_yaml_viewer.exe；版本 1.2.7；大小：25442816 字节；SHA-256：657B03776EE1DFF3523C3926880DC4CC85B5D580776BF41462BBDC5E028C2C83。
- 日志：target/image-browser-checkerboard-release-build.log。包含透明棋盘缩略图、去遮罩和 3 像素蓝色框；实际界面待确认，未更新 GitHub Release。

## 目录树与独立忽略规则本地构建（2026-10-28，未发布）

- 用户明确授权编译；编译前通过进程列表检查未发现程序运行，目标 EXE 可独占访问。cargo build --release --locked --offline 成功（50.15 秒，8 项应用警告）。
- 已包含目录拖入、左侧目录树、多根目录、刷新与右键移除、每个根目录独立忽略文件规则，以及移除最后一个根目录后隐藏侧栏。
- 产物：target/release/unity_yaml_viewer.exe；版本 1.2.7；大小：25532928 字节；SHA-256：9CD6155243F10487FC834A78EAB2010FC950908522F82FE9BD555AB73692C87C。
- 日志：target/folder-browser-release-build.log。git diff --check 与 1362 条翻译七列完整性、键唯一性检查通过。实际界面与交互仍待运行验证；未发布或上传附件。本条构建状态取代上述本轮未生成可执行程序的阶段性描述。

## 目录浏览交互完善本地构建（2026-10-28，未发布）

- 用户再次明确授权编译；编译前通过进程列表确认程序未运行，目标 EXE 可独占访问。cargo build --release --locked --offline 成功（40.97 秒，8 项应用警告）。
- 已包含目录侧栏占用原页签左侧区域、文件名单行与按需加宽、忽略规则灰色示例和白色实际输入、菜单标题与说明消歧义、根目录等文字高度齿轮入口及保留右键菜单、目录树打开不写入或重排最近打开记录。
- 产物：target/release/unity_yaml_viewer.exe；版本 1.2.7；大小：25508864 字节；SHA-256：49657016477D79EA4FD7BD262BAB31A44E562941E0647A4C5EB520299EB2A43B。
- 日志：target/folder-browser-final-release-build.log。git diff --check、1371 条七语言列数与键唯一性静态检查通过。实际界面与交互仍待运行验证，本条构建状态取代上述尚未生成 EXE 的阶段性描述；未发布或上传附件。

## 目录浏览性能与布局修正本地构建（2026-10-28，未发布）

- 用户明确授权编译；编译前通过进程列表确认程序未运行，目标 EXE 可独占访问。cargo build --release --locked --offline 成功（41.59 秒，8 项应用警告）。
- 已包含目录标题与页签对齐、滚动区域贴底与纵向滑条靠近分割线、小号齿轮、目录列表及忽略规则跨重启保存、默认宽度与手动调整及超长名称截断、目录预览页签复用和同目录缩略图缓存保留、层级线可见区裁剪与物理像素对齐。
- 产物：target/release/unity_yaml_viewer.exe；版本 1.2.7；大小：25598464 字节；SHA-256：63748B5FCD70200741D5D5A2A790A54AA2F872DBF8AA3D35239D5B99F8998D90。
- 日志：target/folder-browser-latest-release-build.log。git diff --check、1376 条七语言列数与键唯一性检查通过。此前回归测试只完成编译检查，未执行；本轮未启动 GUI，不宣称性能与视觉问题已运行验证。本条构建状态取代上述未生成可执行程序的阶段性描述；未发布或上传附件。

## 目录预览固定首位与滚动条修正本地构建（2026-10-28，未发布）

- 用户明确授权编译；编译前通过进程列表确认程序未运行，目标 EXE 可独占访问。cargo build --release --locked --offline 成功（52.57 秒，8 项应用警告）。
- 已包含修改后的目录预览保留普通页签与同类合并、目录预览独立分组且固定首位、页签标题使用实际点击所属根目录名称，以及固定宽度滚动条与分割线命中区域分离。
- 产物：target/release/unity_yaml_viewer.exe；版本 1.2.7；大小：25598464 字节；SHA-256：6E7980BF2E8DF9D8CA0D8041E9C65C8C43F5D30BF735A477EDECC1F6C40B2D88。
- 日志：target/folder-preview-pinned-release-build.log。git diff --check、1380 条七语言列数与键唯一性检查通过。回归测试此前仅编译检查，未执行；本轮未启动 GUI，实际修改保护、页签顺序与标题、滚动条边缘闪烁待运行验证。本条构建状态取代上述未生成可执行程序的阶段性描述；未发布或上传附件。

## PSD 只读预览本地构建与体积比较（2026-10-28，未发布）

- 用户明确授权编译；编译前确认程序未运行，目标 EXE 可独占访问。cargo build --release --locked --offline 成功（46.42 秒，8 项应用警告）。
- 产物：target/release/unity_yaml_viewer.exe；版本 1.2.7；大小：25574912 字节（24.39 MiB）；SHA-256：311C68B8688D11AA3336C892FD3531260194EABA71EB5ACF771AA81A234AF227。
- 上一个本地构建为 25,598,464 字节；本次净减少 23,552 字节（23 KiB，约 0.092%）。该数值是前后 EXE 的净体积差，包含 PSD 解码、入口、文案及构建布局影响，不等同于解码模块单独体积。
- 日志：target/psd-preview-release-build.log。git diff --check、1383 条七语言列数与键唯一性检查通过。真实 PSD 样本及界面仍待运行验证；测试此前仅编译检查未执行。本条取代此前尚未生成可执行程序的阶段性状态，未发布或上传附件。

## ICO 与 PSD 多图浏览本地构建（2026-10-28，未发布）

- 用户明确授权编译；编译前通过进程列表确认程序未运行，目标 EXE 可独占访问。cargo build --release --locked --offline 成功（44.42 秒，8 项应用警告）。
- 已包含 ICO 只读预览、ICO／PSD 加入底部多图列表、统一主图与缩略图解码、缩略图错误提示，以及保留普通位图工具的格式限制。
- 产物：target/release/unity_yaml_viewer.exe；版本 1.2.7；大小：25545728 字节（24.36 MiB）；SHA-256：E3E8CF203225BEA7773E368A5D5056ECEEBA1BE50EAE450EF8C1FF8CCF2EB8C3。
- 日志：target/ico-psd-browser-release-build.log。git diff --check、1384 条七语言列数与键唯一性检查通过。回归测试此前仅编译检查未执行；本轮未启动 GUI，实际 ICO 透明度、PSD／ICO 混合目录切图与性能待运行验证。本条取代尚未生成可执行程序的阶段性状态；未发布或上传附件。

## 根目录底色与 Spine 路径修正本地构建（2026-10-28，未发布）

- 用户明确授权编译；编译前通过进程列表确认程序未运行，目标 EXE 可独占访问。cargo build --release --locked --offline 成功（35.01 秒，8 项应用警告）。
- 已包含根目录标题行深浅主题淡底色，以及 Spine 贴图路径分隔符统一，保留 Windows 扩展路径、网络 UNC 与 Unicode 路径支持。
- 产物：target/release/unity_yaml_viewer.exe；版本 1.2.7；大小：25626112 字节（24.44 MiB）；SHA-256：81E380C95D411646D7C7C7913209561282B3C69114331FFA6709458329892D00。
- 日志：target/spine-folder-path-release-build.log。git diff --check、1386 条七语言列数与键唯一性检查通过。回归测试此前仅编译检查未执行；原网络目录 Spine 资源、动画及根目录底色实际显示仍待运行验证。本条取代上述尚未生成可执行程序的阶段性状态；未发布或上传附件。

## Spine 预乘 Alpha 与预览默认设置本地构建（2026-10-28，未发布）

- 用户明确授权编译；编译前通过进程列表确认程序未运行，目标 EXE 可独占访问。cargo build --release --locked --offline 成功（42.26 秒，8 项应用警告）。
- 已包含 Spine 默认动态播放、辅助线紧凑排列、普通预览预乘 Alpha 开关（默认开启，位于辅助线后）、材质状态提示移到设置／重载下方并使用普通文本颜色，以及图片默认适应窗口开关（默认开启并持久化，关闭时新图 100%）。
- 产物：target/release/unity_yaml_viewer.exe；版本 1.2.7；大小：25665024 字节（24.48 MiB）；SHA-256：097BBAE69E3B83030E2AED1BA416A3C998BDD63E43030482C1D164BA5C792E02。
- 日志：target/spine-pma-settings-release-build.log。git diff --check、1396 条七语言列数与键唯一性检查通过。回归测试此前仅编译检查未执行；本轮未启动 GUI，PMA 边缘效果、材质回退、默认播放、设置持久化及布局仍待运行验证。本条取代上述未生成可执行程序的阶段性状态；未发布或上传附件。

## 1.2.8 版本升级与功能归属整理（2026-10-28）

- 用户确认本轮已有功能与优化均验证通过，并授权升级源码版本至 1.2.8。主要新增为目录浏览模式、多图浏览模式，ICO／PSD 为查看能力补充，Spine、比例菜单、边界与布局等归为优化。
- Cargo.toml 与 Cargo.lock 同步 1.2.8；本轮未生成 EXE，当前 target/release/unity_yaml_viewer.exe 仍为前一轮 1.2.7 本地产物（25,665,024 字节，SHA-256 097BBAE69E3B83030E2AED1BA416A3C998BDD63E43030482C1D164BA5C792E02）。未发布、未创建标签或上传附件。
- 已将 docs/versions/1.2.7.md 中正式 Release 之后的开发增量迁入 docs/versions/archive/1.2.8-development-history.md；新建 docs/versions/1.2.8.md 汇总最终能力、限制及用户验证状态，1.2.7 保留正式发布事实及归属更正。
- 新建 docs/releases/1.2.8.md 发布说明草稿；版本索引与 CHANGELOG 链接同步。README 保持当前能力说明，不新增版本日志或发布流程信息。
- 关于窗口默认展示 1.2.8 与 1.2.7；1.2.6 及更早移入原有“查看更多历史”，重新打开恢复折叠。1.2.8 六条摘要同步七语言，1.2.7 摘要依据已发布内容保留序列等能力，既有更早历史与翻译保留。
- 用户验证结论覆盖升级前功能；1.2.8 关于新摘要与版本标识的实际界面仍待后续构建核对，不以源码检查代替运行验证。
- 本轮 cargo check --tests --locked --offline 通过（14.42 秒，8 项应用警告），日志 target/v1.2.8-version-check.log；1402 条翻译与关于默认两版的 13 条摘要、历史折叠和重开重置静态核对通过，审计 target/v1.2.8-static-audit.json。现有 EXE 的 1.2.7 版本与哈希未变化；未编译 1.2.8、未发布。

## 1.2.8 本地 Release 构建与 README 精简（2026-10-28，未发布）

- 用户明确授权编译；编译前通过进程列表确认程序未运行，目标 EXE 可独占访问。cargo build --release --locked --offline 成功（45.94 秒，8 项应用警告）。
- 产物：target/release/unity_yaml_viewer.exe；文件／产品版本均为 1.2.8；大小：25616384 字节（24.43 MiB）；SHA-256：11B273899A35B636F57584B472F0CBB432E12A72BB2DE510B289CA3938C121B3。
- 日志：target/v1.2.8-release-build.log；构建输入摘要：target/v1.2.8-build-manifest.json，覆盖 165 个源码、依赖配置与资源文件，供提交后核对。此前 1.2.7 产物说明为历史记录，本次不沿用旧版本 EXE。
- README 对照既有按能力条目介绍的结构，将目录浏览、多图浏览各压缩为一句，合并 ICO／PSD 到文件预览；保留简短格式限制、使用及构建说明，中文英文同步，不加入版本日志或内部发布流程。
- git diff --check、1402 条翻译列数／键唯一性检查通过。用户已确认已有功能验证通过；本轮未启动 GUI 复核新版关于窗口，未宣称执行全部自动测试。
- 用户自行提交 Git；必须等提交后另行通知发布，再核对提交源码与构建清单。未创建标签、Release 或上传附件，未自动提交或推送。

## 1.2.8 最新本地产物（2026-10-28，未发布）

- 用户授权重新编译；编译前确认程序未运行且目标 EXE 可独占访问。cargo build --release --locked --offline 成功（48.26 秒，8 项应用警告），git diff --check 通过。
- 当前产物：target/release/unity_yaml_viewer.exe；文件／产品版本 1.2.8；大小 25616896 字节（24.43 MiB）；SHA-256：7EC561EA90D5B8818FE0AF1EAC49684963F8C72C286CAE694B85193CEE0EE88D。
- 日志 target/v1.2.8-settings-version-release-build.log；已更新 target/v1.2.8-build-manifest.json 的 165 项输入摘要及产物哈希，后续发布以此最新产物核对，取代此前哈希。
- 按用户要求，本次显示细节不纳入功能、优化、关于摘要或升级说明。未启动 GUI；等待用户自行提交 Git 后另行通知发布，未创建标签／Release、未上传附件、未自动提交或推送。

## GitHub 正式发布（2026-10-28）

- 用户确认 Git 已提交并明确授权发布。发布前工作区干净，HEAD 与远端 master 一致：08dab4f64802efb75bbad390f7e50c8718e7dd6d；165 项构建输入及文件集合与该提交工作区完全一致，未重新编译。
- 北京时间 2026-10-28 18:45:39 正式发布；Release ID：426542862，标题仅 v1.2.8，非草稿／非预发布，latest API 核对为本版。地址：https://github.com/EkyoZZ/UnityYAMLViewer/releases/tag/v1.2.8。
- 附件 UnityYAMLViewer-v1.2.8-windows-x64.exe，25,616,896 字节；GitHub asset.digest 与本地 SHA-256 一致：7EC561EA90D5B8818FE0AF1EAC49684963F8C72C286CAE694B85193CEE0EE88D。
- 使用已核验的 target/releases/v1.2.8/UnityYAMLViewer-v1.2.8-windows-x64.exe；先创建草稿上传并验证附件，再正式发布为最新版本。发布证据 target/v1.2.8-published.json，构建摘要 target/v1.2.8-build-manifest.json。
- 未修改历史 Release／标签／附件；发布后仅更新本地版本索引、发布说明与交接状态，未自动提交或推送。这一正式发布状态取代前述构建阶段的未发布／等待提交说明。设置版本号显示小改动仍未纳入新增、优化或升级说明。

## 独立文件图标本地构建（2026-10-29，未发布）

- 用户明确授权编译。CIM 查询不可用，改用 Get-Process 完成进程核对，并确认目标 EXE 可独占访问后开始构建。
- `cargo build --release --locked --offline` 成功（44.97 秒，8 项应用警告）；日志 `target/file-icons-release-build.log`。
- 产物 `target/release/unity_yaml_viewer.exe`，版本 1.2.8，25,552,384 字节；SHA-256 `2BE95963F8D14C27F438693B58FD087F676B1BF68E1FFD366AC0593A794046BC`。
- 以数据资源方式读取 EXE，确认主图标资源 1 与文件图标资源 2 均包含 13 个尺寸；核验记录 `target/file-icons-release-verification.json`。未启动程序、未写入当前系统文件关联，资源管理器实际图标及关于窗口仍待运行验证；未发布或上传附件。

## Windows 打开方式名称本地构建（2026-10-29，未发布）

- 用户确认显示名称为 Unity YAML Viewer，并明确授权编译；Get-Process 与目标 EXE 独占访问检查通过。
- cargo build --release --locked --offline 成功（37.73 秒，8 项应用警告），日志 target/file-association-name-release-build.log。
- 产物 target/release/unity_yaml_viewer.exe，大小 25552384 字节，文件版本 1.2.8；SHA-256：4580558E7E07F700A5425F52402535C54DBC8E248F96D3A470F5CF8F67CDBA5A。
- 已读取成品版本资源，FileDescription 与 ProductName 均确认为 Unity YAML Viewer；核验记录 target/file-association-name-release-verification.json。
- 未启动程序或更改当前系统文件关联；Windows 属性和打开方式界面的名称／缓存刷新仍待运行验证。未发布或上传附件。

## 启动更新关联登记本地构建（2026-10-29，未发布）

- 用户明确授权编译，Get-Process 及目标 EXE 独占访问检查通过。
- cargo build --release --locked --offline 成功（38.79 秒，8 项应用警告），日志 target/startup-file-association-release-build.log。
- 产物 target/release/unity_yaml_viewer.exe，25666560 字节，版本 1.2.8；SHA-256：5F8DF76248322D86B56B40FB515A4989F294339AE5594B0C6FB11DB9A3C93DAB。
- 成品 FileDescription 与 ProductName 均为 Unity YAML Viewer；核验记录 target/startup-file-association-release-verification.json。包含启动后台更新关联名称、路径及独立文件图标登记，未修改图标缩小算法。
- 未启动 GUI 或执行此 EXE 的登记逻辑，实际启动登记、权限错误提示、默认程序保持、名称及图标刷新和七语言界面待用户运行验证；未发布或上传附件。

## 多图切换与相邻帧缓存本地构建（2026-10-30，未发布）

- 用户明确授权编译，Get-Process 与目标 EXE 独占访问检查通过。
- cargo build --release --locked --offline 成功（40.76 秒，8 项应用警告）；日志 target/image-prefetch-release-build.log。
- 产物 target/release/unity_yaml_viewer.exe，版本 1.2.8，25731072 字节；SHA-256：B7F313E4CB01415365BB6656D8327DA900C6CF33D7C212DFBA4289779B5D59F6。
- 包含切图保留旧画面、相邻帧预加载与约 64 MiB 额外缓存。成品信息见 target/image-prefetch-release-verification.json。
- 未启动 GUI，实际连续切图流畅度、解码耗时／帧率、缓存预算边界、失败恢复及关于窗口七语言布局与折叠交互仍待运行验证；未发布或上传附件。

## 多图浏览运行验证反馈（2026-10-30）

- 用户在本轮本地构建后反馈“验证通过”，确认多图切换保留旧画面及相邻帧预加载／缓存的实际浏览效果通过验证。
- 此反馈不代表已测得具体解码耗时或帧率，也不扩展为缓存预算边界、异常文件恢复、超大图片或关于窗口七语言布局与折叠交互的全面验证。
- 对应构建：target/release/unity_yaml_viewer.exe，版本 1.2.8，SHA-256：B7F313E4CB01415365BB6656D8327DA900C6CF33D7C212DFBA4289779B5D59F6。未发布或上传附件。

### 本轮编译验证（2026-10-30）

- 用户明确授权后，已检查查看器进程和目标文件独占访问，确认无占用。
- 离线锁定依赖的 release 编译成功，耗时 38.24 秒，保留 8 条编译警告；日志：target/freeze-header-release-build.log。
- 产物：target/release/unity_yaml_viewer.exe，26770944 字节；SHA256：64477B7541D1A29A92F4C93C54A6446695E6863CB06A17BF5640693506780107。
- 本轮未运行测试或实际界面，冻结行列、滚动及工作表栏间距仍待界面验证；未发布。

### 冻结区域遮挡与分割线修复（2026-10-30，源码）

- 根据实际界面反馈，移除底层随滚动重复绘制的列标题，整个表格按可见视口裁剪，避免冻结表头上沿露出滚动内容。
- 在冻结区域遮罩上重绘列分割线和行号边界，保持与数据区列边界对齐；沿用主题线条颜色。
- 同步七语言关于摘要。仅完成代码检查；尚未编译此修复或运行界面验证。

### 转换预览文档另存为 PDF（2026-11-02，源码）

- Word（DOC/DOCX）、PowerPoint（PPT/PPTX）、ODT/ODP/RTF 等走转换预览的文档新增“另存为 PDF”，放在“在LibreOffice编辑”旁；原生 PDF 不显示，XLS/XLSX/ODS 继续使用独立数据表格，不新增 PDF 转换。
- 转换并加载成功后按钮可用，复用内存中的完整 PDF 字节，不重新转换、不按当前页或缩放截图；保存的是当前预览版本，外部修改后应先重载。
- 保存对话框默认原文件名加 .pdf，保留系统覆盖确认，要求 PDF 扩展名；后台写入，显示完成路径或失败原因，取消不写入。不覆盖原文档，不改变原文件路径或切换标签。
- 同步 README 中英文与关于摘要七语言。代码检查通过；未生成可执行程序，尚未验证实际保存对话框、取消、覆盖确认、失败提示及导出内容；关于窗口默认两版展示逻辑未改，运行核对待完成。

### 另存 PDF 与冻结区域修复编译（2026-11-02）

- 用户明确授权后检查查看器进程和目标独占访问，无占用；release 离线锁定依赖编译成功，耗时 41.29 秒，8 条警告。
- 产物：target/release/unity_yaml_viewer.exe，26878976 字节；SHA256：9AF808F914BB9CAEBA81C611B05F58F4AE474F26A4A68BE88BBDC404902EAEA8。日志：target/office-save-pdf-release-build.log。
- 包含转换预览文档另存完整 PDF、冻结区域分割线与裁剪修复；未执行运行测试，实际保存与冻结显示效果待验证，未发布。

### 列坐标与冻结首行之间的横线（2026-11-02，源码）

- 用户确认需要两行之间的横线：在顶部列字母／类型行与冻结数据表头之间补充横向分割线，跨越行号与数据列区域，使用主题现有表格线颜色；仅存在冻结数据行时增加此内部横线。
- 核对当前关于摘要七语言，已有“冻结区域分割线”说明覆盖此修复，不新增重复摘要或改变版本折叠逻辑。
- cargo check --tests --locked --offline 检查通过；未重新编译或运行界面验证，实际浅色／深色主题及滚动效果待验证。

### 表格顶部边线衔接（2026-11-02，源码）

- 移除表格顶部独立分隔控件及其下方额外空隙，将顶部横线直接绘制在固定列坐标行上沿，与列竖线共用视口坐标和主题线条样式，避免两者之间断开。
- 保留工具栏与表格的必要间隔，以及列坐标行与冻结数据表头之间的横线。关于摘要七语言已有冻结区域分割线修复说明，覆盖本次调整。
- cargo check --tests --locked --offline 通过；未编译可执行程序，实际界面、主题及滚动显示待验证。

### 表格底部边线（2026-11-02，源码）

- 在表格可视区域底部补充横线，位于水平滚动条／工作表栏上方，与顶部边线及列分割线使用相同主题样式；边线随视口固定，不跟随数据滚动。
- 关于摘要七语言已有表格分割线修复说明，覆盖本次补充。cargo check --tests --locked --offline 通过；未编译可执行程序，实际界面和滚动条出现／隐藏时的显示仍待验证。

### 表格横线调整编译（2026-11-02）

- 用户明确授权后检查查看器进程及目标独占访问，无占用；release 离线锁定依赖编译成功，耗时 38.31 秒，8 条警告。
- 包含列坐标与冻结数据行之间的横线、顶部边线衔接及可视区域底部边线。产物：target/release/unity_yaml_viewer.exe，26815488 字节；SHA256：4C26499E2122F294372684307593BE97DC44DAA06914B77E6744DBF944575D59。日志：target/table-borders-release-build.log。
- 本轮未运行界面验证，实际主题、滚动和边线显示效果待验证；未发布。

- 版本整理验证：cargo check --tests --locked --offline 通过；1517 条非空翻译记录均为七列且键唯一，默认两版顺序、1.2.7 起折叠、重开折叠状态静态核对通过；1.2.8 摘要与发布标签一致，发布说明未修改。实际界面待验证，未编译 1.2.9。

## 发布后本地编译：内置组件安装器与预览修复（2026-11-03）

- 用户明确授权编译，构建前检查查看器进程与目标 EXE 独占访问，无占用；cargo build --release --locked --offline 成功，耗时 50.15 秒，8 条警告。
- 包含手型仅限制预览选中、文本字号及间距、Markdown 排版与图片缓存、固定行号分割线及从 1 编号，以及移除 Scoop／WinGet 后的内置组件下载器。FFmpeg 按需下载 Shared 版，不随本程序打包；LibreOffice 直接下载安装包。
- 产物：target/release/unity_yaml_viewer.exe，27,332,608 字节，文件／产品版本均为 1.2.9；SHA256：DA1AB7FE5D4CA34AA9669E448A12F91A6E4D796F2B3DA959807F949128693E48。
- 日志：target/v1.2.9-internal-installer-release-build.log。本轮未启动 GUI、未执行测试程序、未下载或安装第三方组件；相关端到端与界面效果仍待验证。
- 仅本地编译；未提交、推送、创建标签或发布，不替换 GitHub 已发布附件。此前源码阶段的“未生成可执行程序”是当时状态，本节为最新构建记录。

## 本地编译：Shared 完整解压与用户 PATH（2026-11-03）

- 用户明确授权编译；首次检查发现目标 EXE 被占用，未开始编译。用户再次确认后重新检查，目标独占访问通过且未发现查看器进程，才执行 cargo build --release --locked --offline。
- release 编译成功，耗时 48.79 秒，8 条警告。包含 FFmpeg GPL Shared 完整解压、PATH 优先自动检测、加入用户 PATH 按钮，以及移除两处冗余提示。
- 产物 target/release/unity_yaml_viewer.exe，27,441,664 字节，文件／产品版本均为 1.2.9；SHA256：51DBF135076D443D9ABD724F7E567C67FF07BFA39D12FC618E41C92502EF5F86。
- 构建日志 target/v1.2.9-user-path-release-build.log；未启动界面、未执行测试程序、未下载或安装组件、未修改实际 PATH。完整解压、PATH 按钮及七语言界面仍待运行验证。
- 仅本地编译，未发布、未提交／推送或替换 GitHub 附件。本节产物为当前本地产物，取代此前本地构建哈希记录的当前状态。

## 本地编译：第三方组件标题行布局（2026-11-03）

- 用户明确授权，构建前未发现查看器进程且目标 EXE 独占访问通过；cargo build --release --locked --offline 成功，耗时 40.24 秒，8 条警告。
- 包含组件名称后的绿色／红色安装状态框、同排重新检测、PDFium“移除”与 LibreOffice“选择程序…”；保留任务期间禁用、PDFium 使用中保护及原路径验证行为。
- 产物 target/release/unity_yaml_viewer.exe，27,373,568 字节，文件／产品版本均为 1.2.9；SHA256：9247ED715CABA0631DCD4A03B28DC9BEFC530FA18ED2A38ECD2BD6A488CE0C94。
- 构建日志 target/v1.2.9-component-header-release-build.log；本轮未启动 GUI、未执行测试程序、未下载安装组件，布局与七语言显示仍待运行验证。
- 仅本地编译，未发布、未提交／推送、未替换 GitHub 附件；本节为当前本地产物信息。

## 本地编译：Markdown 居中、SVG 徽章与安装入口（2026-11-03）

- 用户明确授权，构建前未发现查看器进程且目标 EXE 独占访问通过；cargo build --release --locked --offline 成功，耗时 45.80 秒；主程序未报告编译警告，第三方 Spine 依赖仍有既有警告。
- 包含 8 条主程序警告清理、Markdown 居中块与 SVG 徽章文字／图片链接修复，以及未安装组件后同排绿色描边安装入口。
- 产物 target/release/unity_yaml_viewer.exe，28,384,256 字节，文件／产品版本均为 1.2.9；SHA256：D699A7EA5CA7CE2B777BAED6733B1A742998413793A3D67F8D176D2F34C62AAC。
- 日志 target/v1.2.9-markdown-badges-release-build.log；本轮未启动 GUI、未执行测试程序或下载安装组件，实际排版、徽章与按钮布局仍待运行验证。
- 仅本地编译，未发布、未提交／推送、未替换 GitHub 附件；本节为当前本地产物信息。

## 本地编译：RTF 直读与 Markdown 样式（2026-11-03）

- 用户明确授权，构建前未发现查看器进程，目标 EXE 独占访问通过；cargo build --release --locked --offline 成功，耗时 35.97 秒。主程序无编译警告，第三方 Spine 依赖仍有既有警告。
- 包含 Windows RichEdit RTF 直读、缩放与复制全文，以及 Markdown 蓝色下划线链接、多徽章绘制、标题分割线和代码块配色。
- 产物 target/release/unity_yaml_viewer.exe，28,423,680 字节，文件／产品版本均为 1.2.9；SHA256：D72DC69AA1DF97C910AB03D5FB0C4B629A6496D6047734AB0218534B5043AC9A。
- 日志 target/v1.2.9-rtf-direct-release-build.log；本轮未启动 GUI、未执行测试程序，RTF 分页与格式、Markdown 样式及七语言实际布局待运行验证。RTF 示例 target/samples/sample-1.rtf 可供人工检查。
- 仅本地编译，未发布、未提交／推送、未替换 GitHub 附件；本节为当前本地产物信息。

## 本地编译：行内链接、原复制图标与 PowerShell 着色（2026-11-03）

- 用户明确授权，构建前未发现查看器进程且目标 EXE 独占访问通过；cargo build --release --locked --offline 成功，耗时 40.32 秒。主程序无编译警告，第三方 Spine 依赖仍有既有警告。
- 包含 Markdown 列表／段落行内链接回调修复、代码块原复制图标与选区复制恢复、PowerShell 命令／参数等专用着色。标题规则本轮仅检查与说明，未改为真实粗体字体，不宣称已调整标题字重。
- 产物 target/release/unity_yaml_viewer.exe，28,475,904 字节，文件／产品版本均为 1.2.9；SHA256：41CE112AAA609E86FC924481AB53F6DC10FB05AC1A5242A9384746BD3101B43F。
- 日志 target/v1.2.9-markdown-inline-release-build.log；未启动 GUI、未执行测试程序。链接／复制／代码配色实际显示待验证；用户此前截图已确认 RTF 格式样例的常用字符格式、对齐与中文显示，不能扩展为复杂 RTF 全面验证。
- 仅本地编译，未发布、未提交／推送、未替换 GitHub 附件；本节为当前本地产物信息。

## 本地编译：下载匹配诊断与代码框内距（2026-11-03）

- 用户明确授权，构建前未发现查看器进程且目标 EXE 独占访问通过；cargo build --release --locked --offline 成功，耗时 40.30 秒。主程序无编译警告，第三方 Spine 依赖仍有既有警告。
- 包含 FFmpeg Windows x64 GPL Shared 主线快照的新旧包名匹配、失败详情中的请求／下载地址，以及 Markdown 单层代码边框与至少 4 像素内距、复制图标右侧预留。
- 产物 target/release/unity_yaml_viewer.exe，28,494,336 字节，文件／产品版本均为 1.2.9；SHA256：06C53F406395853A36F1DF40908CEDC46B42A9CBF39FB64021DFD1203D6FE377。
- 日志 target/v1.2.9-download-match-code-frame-release-build.log；本轮未启动 GUI、未下载或安装组件、未执行测试程序，实际下载与代码框效果仍待运行验证。
- 仅本地编译，未发布、未提交／推送、未替换 GitHub 附件；本节为当前本地产物信息。

## 本地编译：图片信息与可撤销 PNG 清理（2026-11-03）

- 用户明确授权，构建前未发现查看器进程且目标 EXE 独占访问通过；cargo build --release --locked --offline 成功，耗时 43.78 秒。主程序无编译警告，第三方 Spine 依赖仍有既有警告。
- 包含图片源信息、PPI／iTXt大小、完全不透明 PNG 才显示去 Alpha、超过10 KiB的iTXt清理、自动刷新及会话撤销／重做，以及代码框内距位置纠正。
- 产物 target/release/unity_yaml_viewer.exe，28,510,208 字节，文件／产品版本均为 1.2.9；SHA256：EFDED75965B656B9B28CD210D9C7CA9E08BBB6E1AE965ACE14F6FABE0BBF3150。
- 日志 target/v1.2.9-image-info-release-build.log；本轮未启动 GUI、未实际写入图片或执行测试程序，信息显示、按钮显隐、原位替换／自动刷新／撤销和代码框效果待运行验证。
- 仅本地编译，未发布、未提交／推送、未替换 GitHub 附件；本节为当前本地产物信息。

## 1.3.0 版本整理与发布准备构建（2026-11-03）

- 以 v1.2.9 正式发布章节末尾为边界，将其后开发与本地构建记录原样迁入本版本；1.2.9 正式发布记录、历史 Release 文档及附件信息未改写。历史1.2.9哈希仍对应当时真实产物。
- Cargo.toml／Cargo.lock 升为1.3.0；更新版本索引与CHANGELOG、新增docs/releases/1.3.0.md准备稿。README保持用户能力说明，不添加版本流程内容。
- 关于摘要重新归纳为6条并补齐七语言，默认显示1.3.0／1.2.9；1.2.9摘要与v1.2.9标签一致，1.2.8及更早移入原历史折叠区，保留旧翻译和重开折叠逻辑。静态核对通过，实际界面待验证。
- cargo check --tests --locked --offline、git diff --check、翻译七列与键唯一性、版本顺序及迁移边界核对通过；测试程序未生成或执行。本轮未启动GUI或操作图片／安装组件／用户PATH。
- 用户明确授权构建，构建前未发现查看器进程，目标EXE独占访问通过。cargo build --release --locked --offline成功，耗时42.10秒，主程序无编译警告；第三方Spine仍有既有警告。日志target/v1.3.0-release-build.log。
- 产物target/release/unity_yaml_viewer.exe，文件／产品版本均1.3.0，28,509,184字节；SHA256：BC6033DAABF8D2A8480DD9063A6921E196D02F6E96120C8C1000CD07E5B5603A。
- 发布候选副本target/releases/v1.3.0/UnityYAMLViewer-v1.3.0-windows-x64.exe与原产物哈希一致。核验target/v1.3.0-release-verification.json；203项主要构建输入清单target/v1.3.0-build-manifest.json，构建后哈希再次核对一致。
- 等待用户提交Git；本轮未stage、提交、推送、创建标签、Release或上传附件，尚未发布。用户告知提交后，应重新核对提交内容与构建输入，不能仅因版本升级／构建成功宣称已发布。正式Release标题仅为v1.3.0。

## 发布候选更新：DPI 简约显示与 Windows 补充读取（2026-11-03）

- 用户明确授权编译并纳入发布候选；构建前未发现查看器进程，默认目标EXE与发布候选副本独占访问均通过。cargo build --release --locked --offline成功，耗时40.31秒，主程序无编译警告，Spine依赖仍有既有警告。
- 纳入Windows WIC补充读取DPI、来源悬停说明和“dpi: 72”简约显示；两轴不同时保留两个数值，不将Windows默认值写回图片。
- 当前产物target/release/unity_yaml_viewer.exe及候选target/releases/v1.3.0/UnityYAMLViewer-v1.3.0-windows-x64.exe，文件／产品版本均1.3.0，28,507,136字节，SHA256均为DB46D382054BB80BB2EEA3AE5577D815DCD0ECFC991940EC96C4D185E09CBDA0。
- 更新target/v1.3.0-build-manifest.json（204项主要构建输入）及target/v1.3.0-release-verification.json，构建后输入哈希核对一致。日志target/v1.3.0-dpi-release-build.log。本候选替代此前本地候选，不改写此前构建史实。
- 未启动GUI或执行测试程序，实际DPI界面及其他端到端验证边界不变。未stage、提交／推送、创建标签、Release或上传附件；等待用户提交Git后告知再核对发布。

## GitHub 正式发布（2026-11-03）

- 用户提交Git后明确授权发布。发布前工作区干净，提交fdeb939f546e36844738bb5ed028ff048dc18bcb与GitHub master一致。204项主要构建输入与构建时工作文件哈希完全一致；其中51项与提交字节完全一致、153项仅Git CRLF/LF规范化差异，源码内容无差异。审计target/v1.3.0-publish-audit.json，未重新编译。
- 北京时间2026-11-03 22:20:43正式发布[v1.3.0](https://github.com/EkyoZZ/UnityYAMLViewer/releases/tag/v1.3.0)，Release ID 432793952，标题仅v1.3.0，非草稿／非预发布，latest API确认最新正式版。标签指向上述提交。
- 先建草稿，再上传核验附件，随后正式发布。附件UnityYAMLViewer-v1.3.0-windows-x64.exe，28,507,136字节，GitHub上传状态uploaded，SHA256与本地一致：DB46D382054BB80BB2EEA3AE5577D815DCD0ECFC991940EC96C4D185E09CBDA0。
- 发布证据target/v1.3.0-published.json；附件证据target/v1.3.0-uploaded-asset.json。更新发布说明、版本索引与CHANGELOG的发布状态，不修改其他Release或附件。
- 保留已确认的验证边界，未补做完整GUI回归或执行测试程序。发布后文档更新未自动stage、提交或推送，等待用户自行纳入后续提交。

## 1.3.1 发布准备（2026-11-04）

- 已准备 docs/releases/1.3.1.md。Windows x64 候选 target/releases/v1.3.1/UnityYAMLViewer-v1.3.1-windows-x64.exe 的 SHA-256 与已核验的构建产物一致。
- 等待用户提交并推送，发布前核对目标提交与构建内容。计划使用标签及标题 v1.3.1。

## v1.3.1 正式发布（2026-11-04）

- 北京时间 2026-11-04 11:08:20发布 [v1.3.1](https://github.com/EkyoZZ/UnityYAMLViewer/releases/tag/v1.3.1)，Release ID 433466401。标签指向远端 master 提交 120d97496a6ad1d0689319330af67eb311b77d18，已核验为最新正式版。
- Windows x64 附件 ID 708029993，28,517,376 字节，GitHub SHA-256 与本地一致。核验记录见 target/v1.3.1-published.json 和 target/v1.3.1-uploaded-asset.json。

## v1.3.2 Windows 本地构建（2026-11-04）

- Windows Release 构建通过（47.92 秒）。文件版本 1.3.2，产品版本 1.3.2，大小 29361664 字节，SHA-256 为 D7B75D44E9A8D9DE065F4E65D647119DAB311B34E4116FAE7C665B749D5D139A。 产物位于 `target/release/unity_yaml_viewer.exe`。编译前未发现进程，目标文件可独占访问。打包、界面运行验证及发布待完成。

## v1.3.2 HLS 修复后的 Windows 本地构建（2026-11-04）

- Windows Release 构建通过（43.27 秒）。文件版本 1.3.2，产品版本 1.3.2，大小 29360128 字节，SHA-256 为 FE57C763B2430AE4DD55C89076C5A5A244E2B857102B2A68D7BD26E3C90038F3。 产物位于 `target/release/unity_yaml_viewer.exe`。编译前未发现进程，目标文件可独占访问。应用内验证、打包和发布待完成。

## v1.3.2 HLS 后台缓存 Windows 本地构建（2026-11-04）

- Windows Release 构建通过（41.90 秒）。文件版本 1.3.2，产品版本 1.3.2，大小 29359104 字节，SHA-256 为 DDE45ACC1D6B3AE7534AA9F3AFEA00A0753A9781A96EB84A686F0A2BBA85E60F。 产物位于 `target/release/unity_yaml_viewer.exe`。编译前未发现进程，目标文件可独占访问。应用内验证、打包和发布待完成。

## v1.3.2 HLS 音画同步修正后的 Windows 本地构建（2026-11-04）

- Windows Release 构建通过（40.04 秒）。文件版本 1.3.2，产品版本 1.3.2，大小 29324800 字节，SHA-256 为 C33D69C0A466EDC29EF40FFEE2EE464220783EE7D08E86A1271123218F5F600A。 产物位于 `target/release/unity_yaml_viewer.exe`。编译前未发现进程，目标文件可独占访问。应用内验证、打包和发布待完成。

## v1.3.2 正式发布（2026-11-04）

- 北京时间 2026-11-04 20:48:45 发布 [v1.3.2](https://github.com/EkyoZZ/UnityYAMLViewer/releases/tag/v1.3.2)，Release ID 433912470。标签指向 fa5a6bf9a92247df9dc542ea16c4617b34ab709c，已核验为最新正式版。
- Windows x64 附件 UnityYAMLViewer-v1.3.2-windows-x64.exe，29324800 字节。上传状态及 GitHub 附件校验值已核对，sha256:c33d69c0a466edc29ef40ffee2ee464220783ee7d08e86a1271123218f5f600a。用户已确认发布前验证通过，抖音视频提取不支持。


## 2026-11-11 实时原文字幕源码交接

- SenseVoice 五语言共用模型列出与安装入口；Zipformer 首批中英双语 INT8 模型按需下载。视频页 / 画面右键切换实时识别引擎；复用播放 PCM，分句 / 流式覆盖显示，识别队列过载停止字幕而不阻塞播放。源码详见 src/live_subtitle.rs、src/live_subtitle.py、src/auto_subtitle.* 与 src/media_preview.rs。
- python -B tests/test_live_subtitle_worker.py：6 项通过；模型版本 / 路径、分包、尾段及端点使用模拟对象验证，不代表真实模型已加载。Rust 两项回归用例仅 cargo check --tests --locked --offline 编译检查通过（target/live-subtitle-check.log），未运行测试或构建新 EXE。Python 语法、七语言文案 / 当前关于摘要、默认两版历史索引及 git diff --check 通过。
- 当前实时输出仅原文，不保存、不实时翻译；Zipformer 本轮模型仅中英。实际下载 / CPU 速度 / 多语言识别质量、YouTube 和频道、暂停跳转换引擎、叠加样式、关于历史交互均待运行验证。未更改发布状态或附件；既有 EXE 不包含本轮修改。


## 2026-11-11 字幕缓存 / 回放与投影补充

- 实时识别现在自动写入应用缓存 live_subtitles 下的独立 JSONL / SRT，会话元数据与草稿 / 最终结果分明；提供定位和 SRT 导出。相同媒体身份、轨道、语言、引擎 / 模型版本可复用已确认片段并跳过覆盖 PCM 包。HLS 仅在正时长且有 ENDLIST 的媒体清单校验后跨会话复用；失败或未知直播不复用。未实现自动比较 / 合并 / 校正，不缓存音频、不覆盖原字幕。
- 字幕投影增加 -12..12 的 X/Y 独立偏移，兼容旧单值，原字幕不改写；实时覆盖样式仍独立。具体限制、容量及验证见 docs/versions/1.3.6.md 和双语指南。
- Python 8 项通过，Rust 新增用例仅编译检查通过：target/live-subtitle-cache-check.log；未生成新 EXE。真实模型、HLS 回放 / 重开、缓存清理与导出、投影四方向及关于窗口交互仍待运行验证。


## 2026-11-11 实时字幕 / 缓存与投影 Release 构建
- 2026-11-11，用户明确授权编译实时字幕 / 缓存与投影版：构建前确认 unity_yaml_viewer 未运行，目标 EXE 可独占访问。cargo build --release --locked --offline 成功（1 分 02 秒），仅保留 spine38 既有 158 项警告。产物 target/release/unity_yaml_viewer.exe，文件 / 产品版本 1.3.5，31,592,960 字节，SHA-256：D1A0CA3A3CE34C08C29FD6626AABE407C4EBAF40EC2DFE410AAC597D74BABBCC。构建日志 target/live-subtitle-release-build.log。未自动启动、未发布或更新附件；真实 SenseVoice / Zipformer、实时字幕缓存与 HLS 回放复用、投影 X/Y、七语言及关于窗口交互仍待运行验证。此前“未生成 EXE”描述为当时状态。


## 2026-11-11 点播 SenseVoice 提前识别与 OPUS-MT 安装补充

- 点播提前识别默认启用、SenseVoice 专用，独立 FFmpeg 音轨供给最大约 20 秒领先窗口，确认句仅按媒体时钟显示；暂停可补足窗口，跳转换轨 / 引擎或关闭取消旧任务。HLS 仅 ENDLIST 校验通过后启用，增加网络音轨读取开销，可在实时字幕菜单关闭。首次加载 / 未缓存跳转仍可能缺字幕，未实现预缓冲阻塞播放。
- OPUS-MT 安装区分运行库和模型阶段，-X utf8 修正日志编码；最多 3 次下载尝试，断点续传 / 200 重下、固定大小 SHA-256 校验、完整 ZIP 留存以复用转换重试。用户截图 10060 是连接超时，未宣称已复现源站或解决网络环境。
- Python 下载测试 6 项、字幕测试 10 项通过；Rust 媒体时钟窗口与协议用例只编译未运行。cargo check --tests --locked --offline 通过，target/subtitle-lookahead-check.log。未编译新 EXE；真实点播 / HLS / 下载转换及界面仍待验证。


## 2026-11-11 字幕边距与可用文字宽度

实时层改用可见画面减去左右边距及文字内边距排版，底边距沿用样式；长词可折行，窄窗口安全限制。临时 ASS 统一每句边距并覆盖 q2 / pos / move / org / an 等定位设置，以播放器全局边距为准；原文件不修改。新增两项回归用例只编译检查，target/subtitle-margins-check.log；首尾字符实际显示与截图复现、全屏 / 缩放待 GUI 验证，未构建新 EXE。


## 2026-11-11 字幕边距 / 提前识别 / 安装修正 Release

- 2026-11-11，用户再次明确授权后，编译前检查 unity_yaml_viewer 无运行进程，目标 EXE 可独占访问；cargo build --release --locked --offline 成功（53.26 秒），保留 spine38 既有 158 项警告。此构建包含字幕两排 / 断句、左右边距修正、SenseVoice 点播提前识别与 OPUS-MT 安装续传 / 重试和日志 UTF-8。产物 target/release/unity_yaml_viewer.exe，文件 / 产品版本 1.3.5，31,698,944 字节，SHA-256：BAEE96F5B5EE61751DB4170E4FD0A02BEFD253170AC2723E8978F01277AFCA52。日志 target/subtitle-margins-release-build.log。未自动启动、未发布或更新附件；实际首字裁切 / 换行、提前识别同步、真实网络安装及关于窗口交互仍待运行验证。此前未生成 EXE 的表述为各次源码修改时点状态。


## 2026-11-11 M2M100 INT8 双模型字幕翻译

保留 OPUS-MT，新增 M2M100 INT8 社区固定版约 494 MB 下载、约 1 GB 持久模型加下载包（另加共用运行库，建议 2 GiB 磁盘）。第三方支持显示估算 1–3 GiB RAM 和可用时的上次模型进程峰值工作集；独立 Python 进程任务后退出，模型文件保留。中英日韩 12 个直接方向，源 / 目标可选，模型文件名隔离，双语 M2M100 原文在上译文在下。仅文件翻译，实时翻译暂未实现。M2M100 6 项 / OPUS 下载 6 项模拟测试通过，Rust 命名回归仅编译检查通过，target/m2m100-check.log。未下载大模型、未实测质量 / 内存 / 加载兼容性，未构建新 EXE。详见当前版本记录。


## 2026-11-11 字幕样式后续反馈修正

投影 X/Y 改输入框外标签，增加顶部 / 底部与动态边距，旧配置默认底部。长中文以 Windows 字体测量 + 脚本宽度和边距显式插入硬换行，替代仅 q0 自动换行；原文 / 格式标签保留，内联字号和缩放服从播放器设置。全局样式同步重新生成临时 ASS，避免旧边距残留。系统 FFmpeg 两行中文独立夹具验证底边距20/40及顶部显示，证据 target/subtitle-style-render-verification.json；不是应用运行或原视频验证。Rust 新用例仅编译检查通过，target/subtitle-style-layout-check.log；未生成新 EXE，实际字体 / 大字号 / GUI 待验证。


## 2026-11-11 原生 ASS / 导出 / 样式窗口聚焦

统一样式默认保留，新增原生 ASS 模式（UTF-8 外部 ASS 临时原文复制、无播放器重写 / force_style）；当前文字字幕菜单可导出 SRT / ASS，统一 ASS 固化样式，原生保留内容。生成 / 翻译默认 SRT 不变，实时缓存仍 SRT；特效制作预设与标签编辑器未实现。重复呼出同一个样式窗口通过 native_window::wake 前置，保留未应用草稿和搜索。Rust 新回归用例仅编译检查通过：target/ass-mode-export-check.log。实际操作系统聚焦、特效与字体 / 导出往返待实机验证；未构建新 EXE。


## 2026-11-11 ASS 模式 / 导出版 Release

- 2026-11-11，用户授权编译 ASS 模式 / 导出版：构建前确认 unity_yaml_viewer 无运行进程且目标 EXE 可独占访问；cargo build --release --locked --offline 成功（1 分 14 秒），仅保留 spine38 既有 158 项警告。产物 target/release/unity_yaml_viewer.exe，文件 / 产品版本 1.3.5，31,817,728 字节，SHA-256：77E42D196DCE9DBA27704BD3C343895A9414C1E3CC280F1461B84FB77BDDF3DB。日志 target/ass-mode-release-build.log。包含 M2M100 / OPUS-MT 双翻译模型、字幕样式顶底位置 / 显式换行、原生 ASS / 统一样式、SRT / ASS 导出和样式窗口重复呼出唤醒。本次未自动启动程序、未发布或更新附件；真实模型安装 / 内存与翻译、原视频边距 / 换行、ASS 特效 / 导出及窗口 OS 聚焦仍待实机验证。此前各次“未生成新 EXE”为当时源码修改状态。


## 2026-11-11 字幕换行过窄 / 边距单位

边距20明确为ASS脚本单位，非20%或20屏幕像素。统一模式脚本宽度匹配实际视频比例，默认384×288的4:3脚本在16:9视频修正为512×288；原生ASS不变。GDI字宽改正高度cell口径，使用粗体测量加3%余量替代负高度EM加15%。当前机器四中文字符测量由1340降为992（高分辨率单位），Rust新增比例回归仅编译，target/subtitle-width-units-check.log；用户视频实际宽度 / 完整性仍待验证，未编译EXE。


## 2026-11-11 字幕宽度 / 单位修正版 Release

- 2026-11-11，用户授权后编译字幕宽度 / 单位修正版：构建前确认程序无运行进程，目标 EXE 独占访问通过；cargo build --release --locked --offline 成功（1 分 00 秒），仅保留 spine38 既有 158 项警告。产物 target/release/unity_yaml_viewer.exe，文件 / 产品版本 1.3.5，31,740,928 字节，SHA-256：C288EF00BF1228716E453565E476080132C24D83DEF23B02085FA1E63FCE3DDE。日志 target/subtitle-width-release-build.log。包含脚本比例匹配视频、GDI 字宽口径修正及边距脚本单位说明，保留此前 ASS 模式 / 导出与双翻译模型。未自动启动、未发布或更新附件；实际原视频行宽 / 首尾字完整性与窗口交互仍待用户运行验证。


## 2026-11-11 实际 ASS 边距列索引根因与草稿预览

已获用户窗口授权实机确认旧构建“应用”可提交 / 位置可变；发现边距真正根因为 ASS Dialogue 列错一位：应写5/6/7，原写6/7/8，垂直边距写到Effect。已修正并新增精确列断言。用户实际字幕副本 FFmpeg 91.606秒验证底部 y413→278（垂直100），证据 target/subtitle-margin-columns-verification.json；未运行新构建。恢复GUI底部 / 水平10 / 垂直100和原暂停位置，播放器仍开着。

源码新增180ms文字字幕草稿预览，应用保存 / 取消关闭回滚、播放页模式和未保存标识，导出用预览快照；实时层不读取未保存草稿。Rust新回归仅编译检查，target/subtitle-margin-columns-check.log，未构建EXE。后续若授权编译必须重新检查程序占用，不得自动关闭当前程序。


## 2026-11-11 边距列修复 / 样式预览版 Release

- 2026-11-11，用户授权编译边距列修复 / 样式预览版：构建前确认播放器未运行且目标 EXE 可独占访问；cargo build --release --locked --offline 成功（59.16 秒），仅保留 spine38 既有 158 项警告。产物 target/release/unity_yaml_viewer.exe，文件 / 产品版本 1.3.5，31,808,000 字节，SHA-256：CC6C99A66E8C4495EE58C8935FDF877420432E3106A0DA9B97BC1414BFDC0C62。日志 target/subtitle-margin-columns-release-build.log。包含 ASS Dialogue 边距字段5/6/7修正及当前文字字幕草稿预览 / 应用保存 / 取消恢复。未自动启动、未发布或更新附件；当前新构建的实际边距及预览交互仍待验证，前述用户字幕副本 FFmpeg 验证与旧构建实机排查不等于此新构建验证。

## 2026-11-11 实时字幕翻译整合版 Release

- 2026-11-11，用户授权编译实时字幕翻译整合版：编译前确认unity_yaml_viewer无运行进程且目标EXE独占访问通过；cargo build --release --locked --offline成功（1分04秒）。产物target/release/unity_yaml_viewer.exe，文件／产品版本1.3.5，31975936字节，SHA-256：5764646EC99C5250AE1B8024A76070600CEE4C9D506EABFDAE2199DBDA0183AB。日志target/live-translation-release-build.log。保留spine38既有158项警告，另有VideoSettings::configure未使用警告。包含字幕切换保留画面、播放及生成长句拆段、ASS内嵌／烧录、Zipformer四候选束搜索、移除OPUS-MT并使用M2M专用运行库、实时翻译开关／源字幕显示及行末状态。未自动启动或发布；新构建GUI、实际识别重复改善及持续翻译性能仍待验证。之前系统FFmpeg和模型进程验证不等于完整新应用运行验证。


## 2026-11-11 共享 GPU 运行库与低 CPU 偏好

本机已授权安装到 C:/Users/ekyo/AppData/Roaming/UnityYAMLViewer-components/ai-gpu-runtime，三包版本见当前版本记录，ready经4个DLL加载及RTX4060真实M2M GPU推理验证后写入。组件目录ai-runtime.json默认prefer_gpu=true、cpu_threads=2。源码新增第三方统一设置及安装／校验入口，模型任务启动时读取；未构建新EXE。旧运行EXE不会自动使用新配置／DLL搜索路径，需用户后续明确授权编译且先检查占用。当前sherpa-onnx识别包无CUDA provider，继续CPU，不得把补齐库宣称为识别GPU可用。基准／验证证据见target/shared-ai-gpu-verification.json与target/live-translation-cpu-benchmark.json。新增Small开关及隐藏逐句翻译提示也尚未构建。


- 2026-11-11，用户明确授权编译共享GPU／Small控件版：构建前确认unity_yaml_viewer未运行且目标EXE独占访问通过；cargo build --release --locked --offline成功（53.09秒）。产物target/release/unity_yaml_viewer.exe，文件／产品版本1.3.5，31859712字节，SHA-256：0856F330E75985E7E9764E6FF9B657513EE25398F61BBE1D0C671F1D9858B302。日志target/shared-ai-runtime-release-build.log。包含第三方统一GPU优先／CPU线程设置、GPU动态库补齐入口、M2M100实际预热验证后GPU推理及CPU回退、低后台CPU优先级、Small开关与按文本收窄的语言框、隐藏逐句翻译状态。当前本机共享CUDA库已装并单独验证M2M GPU成功；sherpa识别组件仍缺CUDA provider，保持CPU。编译保留第三方既有警告及VideoSettings::configure未使用警告。未自动启动或发布；新构建界面、长时间实时负载和播放流畅度待运行验证。


- 2026-11-11，用户明确授权编译独立原文／译文与GPU修复版：构建前确认播放器未运行且目标EXE独占访问通过；cargo build --release --locked --offline成功（48.82秒）。产物target/release/unity_yaml_viewer.exe，文件／产品版本1.3.5，31902208字节，SHA-256：E00D7D803B11E93E74D5A5B03258B04D1E8FF96B372BE23D16733AAB05B9156E。日志target/live-subtitle-lanes-release-build.log。包含原文／译文独立更新、译文底部与双语原文上移、GPU／CPU实际后端标记、GPU库先校验及暂存修复、播放输入解码4线程及滤镜2线程。保留第三方既有警告及VideoSettings::configure未使用警告。未自动启动或发布，实际持续CPU占用与新显示布局待验证；用户继续报告旧运行体验关闭程序CPU4%～7%、开启SenseVoice字幕与翻译约74%，仍未验证纯视频播放基线，不得声称高CPU问题已解决。


## 2026-11-11 YUV 视频接入共享渲染系统（源码）

已新增src/render_system/video.rs并复用render_system::Gpu的上下文／回调／销毁，常规SDR播放管道使用Arc<YUV420 Frame>并绕过ColorImage，兼容RGBA留给HDR／透明／编辑等场景。cargo check --tests通过，实际WGL离屏GLSL与FFmpeg平面验证通过，详见当前版本记录。未授权新一轮EXE构建，现有target/release仍是E00D7D803B11E93E74D5A5B03258B04D1E8FF96B372BE23D16733AAB05B9156E版，不包含尺寸优化和YUV渲染改造。后续编译须用户明确授权且先检查程序占用。完整应用CPU改善仍未验证，不能宣称实现零拷贝。


- 2026-11-11，用户授权编译期间进一步澄清图片100%显示问题，同轮纳入物理像素倍率修正后重新检查播放器无运行进程及目标EXE独占访问，通过后cargo build --release --locked --offline成功（47.93秒）。最终产物target/release/unity_yaml_viewer.exe，文件／产品版本1.3.5，31852032字节，SHA-256：1CA3FAC41C4EC1900B8332320395DC4E44B7244757F2D1DFAD92D5D3C2156E31。日志target/yuv-image-physical-zoom-release-build.log；此前51.61秒首轮日志target/yuv-image-sampling-release-build.log对应未含物理100%修正的中间产物，已被最终构建替换。包含YUV播放共享Glow渲染、按窗口限制预览帧、图片平滑／像素模式及100%物理一对一修正。保留第三方既有警告及VideoSettings::configure未使用警告。未自动启动、未发布；用户原图100%实际对齐、七语言UI、视频CPU占用等仍待运行验证。Rust物理DPI几何用例仅编译检查（target/image-physical-zoom-check.log），不宣称已实机解决全部锯齿。


- 2026-11-11，用户明确授权编译YUV画质与紧贴字幕版：编译前确认播放器未运行且目标EXE独占访问通过；cargo build --release --locked --offline成功（47.97秒）。产物target/release/unity_yaml_viewer.exe，文件／产品版本1.3.5，31847936字节，SHA-256：D9A8B187B4F1D2E853009D363A4954197A361386943968ACDC4C97C3317CDDAD。日志target/yuv-quality-subtitle-stack-release-build.log。包含YUV Lanczos缩小／色度位置／上传状态及稳定抗色带处理、实时双语按实际行高紧贴堆叠、译文多行推高原文及背景50%不透明度。保留第三方既有警告及VideoSettings::configure未使用警告。未自动启动或发布；用户频道清晰度／淡横线改善、持续CPU占用及实际字幕布局仍待验证，离屏GLSL验证不等于新应用端到端验证。


- 2026-11-11，用户明确授权编译自动语种／点播提前翻译／编辑GPU整合版：编译前确认播放器未运行且目标EXE独占访问通过；cargo build --release --locked --offline成功（48.48秒）。产物target/release/unity_yaml_viewer.exe，文件／产品版本1.3.5，31920128字节，SHA-256：954187ECC20C444ED5976E6F0F51C1ED127C7FBA9F1879F47C39FC0BAEDEADD4。日志target/auto-language-editor-gpu-release-build.log。包含CPU／GPU识别引擎独立安装与选择、全屏翻译独立更新、编辑及透明RGBA GPU预览、播放终点取帧边界修复、实时SenseVoice默认自动语种与lang元数据贯通、点播未来确认字幕有界提前翻译及防提前显示。保留第三方既有警告及VideoSettings::configure未使用警告。未自动启动或发布；新应用GPU识别包实际安装／推理、全屏、末帧、自动日译中、预翻译和编辑交互仍待运行验证，已有模型／FFmpeg／离屏GL测试不等于完整新应用验证。

## 2026-11-12 字幕编辑与提取源码交接（未重建 EXE）

- 新增 src/subtitle_document.rs、src/media_preview/subtitle_editor.rs：独立 ASS／SRT 编辑窗口、源文档内存草稿、视频／所选音轨波形／时间轴／列表／样式编辑、历史、备份与外部冲突检测、另存互转、不可变草稿烧录交接。subtitle_player 同一菜单新增默认 ASS 原轨提取，选中内嵌 ASS／SSA 使用 copy 保留特效，成功挂载并进入编辑。
- VideoSettings 以 serde skip 的 Render 引用持有烧录快照，克隆进入现有导出任务；现有视频工程附件逻辑负责嵌入。未替换既有媒体导出流程，不影响本轮之前已有的大量未提交源码变更。
- cargo check --tests --locked --offline 通过，日志 target/subtitle-editor-check.log；八项新增 Rust 模型用例仅编译。node tests/verify_subtitle_formats.mjs 实际通过，FFmpeg 双字幕轨／ASS 特效保留／绘图转换／字幕像素证据在 target/subtitle-editor-verification/。文案七语言和关于索引静态检查通过；git diff --check 通过。
- 完整应用界面／保存／时间轴／独立播放及烧录交接、项目恢复仍待新构建运行验证。图像字幕、字体附件提取、高级 ASS 可视化暂不支持。具体范围见 docs/versions/1.3.6.md 和 docs/user-guide.md。本轮没有生成可执行程序、运行 Rust 测试、提交或发布；当前 EXE 不含这些源码修改。

## 2026-11-12 SSA／WebVTT 扩展源码交接（未重建 EXE）

- 四种格式 ASS／SSA／SRT／WebVTT 原格式加载编辑保存，内容优先识别；SSA 旧样式／对齐／颜色与 WebVTT 元数据保留，转换提示损失。WebVTT 预览非浏览器完整排版；生成旧版 SSA、其他文字格式导入与图像 OCR 仍未实现。
- 播放菜单同时提供默认 ASS 和按原编码 copy 提取（ASS 家族／SRT／WebVTT）。来源 codec 用类型字段传递，mov_text 等禁用原格式按钮。外部四格式同目录发现遇到多份精确同名不任意选择。
- 新增 tests/verify_subtitle_ssa_webvtt.mjs，实际三轨 MKV 提取及 SSA 顶部对齐渲染验证通过，结果 target/subtitle-ssa-webvtt-verification/result.json。旧提取回归也通过。九项新增 Rust 用例仅编译；cargo check --tests --locked --offline 通过，日志 target/subtitle-ssa-webvtt-check.log。新增文案七语言及关于索引静态核对完成，git diff --check 通过。
- 实际编辑／保存／窗口提示与关于历史折叠仍待新构建运行验证；当前 EXE 不含本轮源码，未执行构建、Rust 测试程序、提交或发布。

- 2026-11-12，用户明确授权编译字幕编辑／SSA／WebVTT 整合版：编译前确认播放器未运行且目标 EXE 独占访问通过；cargo build --release --locked --offline 成功（73.27 秒）。产物 target/release/unity_yaml_viewer.exe，文件／产品版本 1.3.5，32,747,008 字节，SHA-256：255319BD5CEA7140D0791D16BEC45832D47D65B99E77C1C581159224CCD29924。日志 target/subtitle-editor-ssa-webvtt-release-build.log，核验 target/subtitle-editor-ssa-webvtt-release-verification.json。包含本轮字幕工具栏精简、编辑器方向键、独立内存草稿字幕编辑、基础样式／时间轴／保存互转／烧录快照，以及 SSA／WebVTT 原格式与内嵌字幕提取扩展。保留 spine38 既有 158 项警告及 VideoSettings::configure 未使用警告。未自动启动、提交或发布；完整应用的窗口布局、字幕编辑／保存／转换、原格式提取、烧录交接与七语言界面仍待运行验证。此前“未生成 EXE”描述保留对应源码修改时点事实。


- 2026-11-12，用户明确授权编译字幕时间轴全宽进度条版：编译前确认播放器未运行且目标 EXE 独占访问通过；cargo build --release --locked --offline 成功（57.46 秒）。产物 target/release/unity_yaml_viewer.exe，文件／产品版本 1.3.5，32593408 字节，SHA-256：40748BCCD1B3E88DD05C2303B84367A53D64CFD0750CCD5149CD57F5661BA5A7。日志 target/subtitle-timeline-progress-release-build.log，核验 target/subtitle-timeline-progress-release-verification.json。包含字幕时间轴底部全宽进度条、点击／拖动浏览及条内可见时间范围显示。保留 spine38 既有 158 项警告及 VideoSettings::configure 未使用警告。未自动启动、提交或发布；新进度条实际布局及点击／拖动仍待运行验证。此前未重建描述保留对应修改时点事实。


- 2026-11-12，用户澄清字幕时间轴底部保留滑块、只需与时间轴同宽。已恢复无填充／无数值的全宽 egui 滑块，七语言关于摘要同步；cargo check --locked --offline 通过（target/subtitle-timeline-wide-slider-check.log），实际界面待验证。本次未重建 EXE，当前已有全宽进度条版产物不含此修正。


- 2026-11-12，字幕编辑器补齐播放栏同款音量弹窗／时间同行、列表双击定位时间轴、双向选中及自动滚动（Ctrl 多选同步）、批量平移移到固定列表工具栏。修正播放跟随只改列表 active 与 Ctrl 取消残留高亮。cargo check --tests --locked --offline 通过（target/subtitle-editor-selection-transport-check.log），会话回归用例扩展仅编译。七语言摘要与使用指南同步；实际 GUI 待验证，本轮未重建 EXE，已有程序不含本轮及前述同宽滑块修正。

- 2026-11-12，字幕编辑器新增顶部“统一预览样式”按钮（SRT／WebVTT），独立配置 subtitle_editor_preview_style.json，与普通播放分离。共用控件、不共用偏好；仅预览，不改文档／保存／转换／烧录结果。保持 cue 时间，不沿用普通播放的自动分段计时。用户最终确认单击列表显露时间轴、双击定位视频；播放跟随不强制移动手动时间轴。cargo check --tests --locked --offline 通过（target/subtitle-editor-preview-style-check.log），两项隔离／配置回归用例仅编译；七语言与文档同步。GUI／重启恢复待验证，未重建 EXE。

- 2026-11-12，字幕编辑新增横屏／竖屏布局 Tab，初次按视频方向选择；竖屏视频与播放控制独占左列、编辑区在右侧。扩大起止边界抓取区域并锁定按下起点，保留短字幕中部移动。按用户最终选择保留全宽浏览进度条，固定预留 8 间距＋18 条高，消除滚动区域最小高度造成的挤压。cargo check --tests --locked --offline 通过（target/subtitle-editor-layout-handles-check.log），新增两项用例仅编译；七语言摘要／使用指南同步。实际 GUI 待验证，未重建 EXE；现有 EXE 不含本轮及此前未重建的编辑器修改。

- 2026-11-12：用户明确授权重新编译。构建前通过进程 API 确认程序未运行，并通过目标 EXE 独占访问检查；cargo build --release --locked --offline 成功（1 分 02 秒）。产物 target/release/unity_yaml_viewer.exe，版本 1.3.5，32814592 字节，SHA-256：A67752828EB3F994C69ADC6B9C52CA150BEE6BF60ADD085D32E664915E93D6F7。包含本轮横屏／竖屏布局 Tab、字幕边界抓取及浏览条间距修正，也包含前述未重建的独立预览样式、播放栏和选中定位修改。日志 target/subtitle-editor-layout-release-build.log，核验 target/subtitle-editor-layout-release-verification.json。保留第三方既有警告和 VideoSettings::configure 未使用警告；未自动启动，实际 GUI 仍待验证，未发布。

- 2026-11-12，按用户最终澄清，顶部字幕选择框维持最大 180、展开菜单由最大 320 收窄至 280（逻辑像素），保留截断及名称全文提示。cargo check --locked --offline 通过（target/subtitle-menu-width-check.log），七语言摘要同步，实际 GUI 待验证。本轮未重建 EXE；现有 Release 仍不含此次菜单宽度修改。

- 2026-11-12，实时字幕整组控件与状态从视频信息行移至音频信息行，在自动生成／翻译字幕之后；后台任务调度及右键入口不变。cargo check --locked --offline 通过（target/live-subtitle-audio-row-check.log），七语言关于摘要同步。实际 GUI 待验证，未重建 EXE，现有产物不含此修改及前述菜单最大 280 修改。

- 2026-11-12，布局 Tab 移到字幕文件信息行最左侧；竖屏右侧属性改用独立裁切面板，修复溢出覆盖时间轴。视频列收紧默认边距，右侧属性保留左右 6／底部 4 留白，播放栏缩减内边距。cargo check --locked --offline 通过（target/subtitle-editor-portrait-overlap-check.log），七语言摘要及指南同步；GUI 待验证，未重建 EXE，现有程序不含本轮与此前菜单宽度／实时字幕音频行修改。

- 2026-11-12，用户明确以横屏当前字幕编辑区间距为准。横竖屏属性面板统一采用相同侧面板框架（左右 8、上下 2），替代竖屏单独的左右 6／底部 4；继续保留独立裁切及紧凑视频边距。cargo check --locked --offline 通过（target/subtitle-editor-matching-property-padding-check.log），七语言摘要同步。GUI 待验证，未重建 EXE。

- 2026-11-12，字幕编辑播放当前句（区间图标）／播放暂停／前后逐帧／音量封装成固定控件组，居中放在属性区底部、时间轴上方；当前句图标在播放左侧。视频下方只保留居中的音轨与时间，删除原属性滚动区播放当前句文字按钮。cargo check --tests --locked --offline 通过（target/subtitle-editor-centered-transport-check.log），七语言摘要与指南同步，GUI 待验证。未重建 EXE，当前产物不含本轮及之前源码修改。

- 2026-11-12：用户明确授权编译；构建前确认程序未运行并通过目标 EXE 独占访问检查。cargo build --release --locked --offline 成功（1 分 16 秒）。产物 target/release/unity_yaml_viewer.exe，版本 1.3.5，32815616 字节，SHA-256：7F08FE21D47454446FAB4A8DC5F1390E6E9218C184D70C1DE59640FDDCC1FCB1。包含当前字幕编辑播放控制居中／当前句区间图标、横竖屏属性间距及裁切、文件信息行布局 Tab，以及字幕展开菜单最大 280、实时字幕移至音频信息行等此前未重建修改。日志 target/subtitle-editor-centered-transport-release-build.log，核验 target/subtitle-editor-centered-transport-release-verification.json。保留既有警告；未自动启动，实际 GUI 仍待验证，未发布。

- 2026-11-12，保持播放栏原高并按全部可用高度垂直居中；批量平移四项按整组空间换行；另存为初始文件名统一 .ass，与默认 ASS 类型一致。cargo check --tests --locked --offline 通过（target/subtitle-editor-toolbar-saveas-check.log），七语言摘要同步。实际 GUI 待验证，未重建 EXE，已有 Release 不含这三项修改。

## 2026-11-12：录屏源代码已接入，待新 EXE 运行验证

- 新增 src/screen_record.rs 与“文件 → 录屏”，全屏／多屏／坐标区域直接编码 MKV／MP4，质量／帧率、倒计时、最小化、Ctrl+Shift+F9 停止及完成后选择进入视频编辑；没有系统声音／麦克风／暂停续录／鼠标框选，编码使用 CPU。七语言和当前版本文档同步。
- cargo check --tests --locked --offline 通过（target/screen-record-check.log）；已有 FFmpeg 的合成视频 MKV／MP4 编码、q 停止、FFprobe 元数据及重复目标哈希保护已实际验证，证据 target/screen-record-validation-20261112-170657/results.json。Rust 回归用例仅编译，未运行测试程序；真实桌面、长期负载、多屏高 DPI、最小化与快捷键、进入编辑及关于历史 GUI 待验证。
- 本轮未重新生成 EXE、未启动新应用、未发布；此前 target/release 下程序不含本轮录屏。生成可执行程序仍需用户明确确认，届时须重新检查进程及目标占用。保留此前已有工作区修改。

## 2026-11-12：录屏 Release 已编译，未运行／未发布

- 用户明确授权，cargo build --release --locked --offline 成功（1 分 06 秒）。target/release/unity_yaml_viewer.exe，版本 1.3.5，32833536 字节，SHA-256：1A8341DF7BF9215AC52914FAE0D566029892FABEAC7F34F09C644F751664EFF3。包含录屏及现有工作区修改，日志 target/screen-record-release-build.log、核验 target/screen-record-release-verification.json。
- 编译前 EXE 独占访问通过；CIM 查询拒绝后脚本未中止即开始编译，随后 Get-Process 确认程序未运行，详见 preflight JSON 与当前版本记录。后续检查脚本应将查询错误视为终止错误，并在构建前完成备用进程检查。实际 GUI 仍待验证；未自动启动、未发布。

## 2026-11-12：录屏交互调整源码完成

- 取消保存对话框，自动写入系统用户下载目录，以纳秒时间戳命名。屏幕菜单按单屏／多屏调整；窗口悬停吸附、左键确认、右键／Esc 取消，绿色线框确认后可移动缩放；不使用按住左键拖框。
- 悬浮框含坐标、尺寸、红圆开始／红方块停止和停止快捷键；全屏开始后隐藏悬浮框，区域录制保留停止按钮。录制时线框锁定并穿透鼠标。三个原生辅助窗口设置并回读捕获排除，要求 Windows 10 2004+；失败禁用开始。
- cargo check --tests --locked --offline 通过（target/screen-record-region-check.log），新边界用例仅编译，七语言及关于默认两版／历史收起静态检查通过；文档同步。实际 GUI、混合 DPI／多屏、悬浮交互及视频中完全没有线框／悬浮内容仍待运行验证。此段记录时 EXE 尚未重建，后续构建结果另记；未发布。

## 2026-11-12：悬浮录屏工具条与快捷键设置源码完成，需重建验证

- 录屏入口直接进入窗口吸附区域，十字光标确认后编辑绿色线框。工具条包含模式切换、X/Y/W/H、设置、开始／停止及退出；优先选区下方，按显示器工作区自动避让。齿轮进入独立录屏设置，原大录屏面板不再使用。
- screen_record.json 保存参数和两个可修改快捷键（默认 Ctrl+Shift+F9 停止、Ctrl+Shift+F8 选区），使用系统全局注册检查占用，取消不保存，注册／写入失败尝试恢复。开始先检查 FFmpeg／FFprobe，缺失确认后进入第三方支持。全屏录制隐藏工具条，结束后恢复并在下方显示路径／编辑／目录；无成功弹窗，错误详情单独提示。
- cargo check --tests --locked --offline 通过（target/screen-record-toolbar-check.log）；新增设置／快捷键／位置回退用例仅编译，未运行测试程序。七语言及文档同步。尚未生成新 EXE，之前程序不包含本轮和上一轮未重建的交互；实际 GUI、快捷键冲突、持久化与视频捕获排除均待运行验证。未发布。
- 先前编译占用检查曾发现 target/release/unity_yaml_viewer.exe 正在运行；用户尚未按规则关闭并再次明确授权编译。后续生成 EXE 前必须重新核对授权、进程及目标独占访问，不自动关闭程序。

## 2026-11-12：悬浮录屏工具条 Release 已重建

- 用户再次明确授权；构建前进程检查及 EXE 独占访问均通过。cargo build --release --locked --offline 成功（1 分 04 秒）。target/release/unity_yaml_viewer.exe，版本 1.3.5，33288192 字节，SHA-256：0198B31EB40E736051B996F8B6E30ED5E54346A4D41BE5631C8647A522022676。包含悬浮录屏工具条及前述未重建的录屏交互，连同工作区此前修改。
- 日志 target/screen-record-toolbar-release-build.log，检查 target/screen-record-toolbar-release-preflight.json，核验 target/screen-record-toolbar-release-verification.json。未自动启动、未发布；实际 GUI、全局快捷键冲突／重启恢复、工具条避让、组件缺失跳转、录制成功内联结果与捕获排除仍待运行验证。

## 2026-11-12：左键拖拽创建录屏区域源码已补，EXE 待重建

- 指定区域按下不再立即确认：单击保留窗口吸附，超过系统容差后按左键拖拽创建矩形，松开留下可编辑线框；支持四方向、负坐标、桌面边界和最小 16×16。拖动时暂停吸附并实时更新尺寸，右键／Esc／丢失捕获恢复原区域，清理所有退出路径的鼠标捕获。
- cargo check --tests --locked --offline 通过（target/screen-record-drag-check.log）；点击容差和矩形几何回归仅编译，未生成或运行测试程序。七语言和当前版本文档同步。实际鼠标交互、混合 DPI／跨屏及取消／录制输出待运行验证；未重建 EXE、未启动、未发布。此前已编译的 0198B31E… 产物不含本轮拖拽创建。

## 2026-11-12：自绘录屏工具条、框内移动／八手柄、录屏历史源码完成

- 工具条改为主程序 egui 独立无边框视口，去掉系统控件及完成按钮。最终设置入口是主窗口同款 Gear SVG，在圆圈十字后、X/Y 和“宽 × 高 px”前；圆圈十字重新进入窗口吸附／拖拽画框。Esc 录制前退出区域与工具条，录制中仍走停止快捷键。
- 确认区域后可从内部四向光标拖动移动；四边中点单轴缩放、四角双轴缩放，限制边界并保持对边锚定。录制期间隐藏移动交互层、锁定并穿透线框。工具条／屏幕菜单新视口显示前检查进程归属与捕获排除，真实输出仍待验证。
- 独立录屏历史默认20、可设20–50；旧设置默认兼容。重新进入或重新选择时收起上次结果。缺失视频标红，存在视频可选中编辑或打开目录。按用户最终取消删除文件的要求，红色按钮仅移除记录，任何历史裁切／移除均不删除视频。
- cargo check --tests --locked --offline 通过（target/screen-record-region-handles-check.log），新增几何、历史及偏好兼容用例仅编译，未运行测试程序。七语言与双语文档同步，实际 GUI／多屏 DPI／操作手感、历史持久化、捕获排除仍待新版运行验证。未生成新 EXE；此前 0198B31E… 产物不含本轮及前一轮拖拽创建功能，未启动／发布。

## 2026-11-12：自绘工具条／录屏历史 Release 已重建

- 用户明确授权；构建前进程检查与 EXE 独占访问均通过。cargo build --release --locked --offline 成功（1 分 07 秒）。target/release/unity_yaml_viewer.exe，版本 1.3.5，33413632 字节，SHA-256：2508DC1A56C38578A6EB8F7FC6390113B5F842489415B560B1A6D49FA887B2EC。包含主程序自绘录屏工具条、最终设置图标位置、宽×高 px、区域内移动和八手柄、Esc 退出、独立历史记录及此前拖拽选区，连同工作区此前修改。
- 日志 target/screen-record-custom-toolbar-release-build.log，检查 target/screen-record-custom-toolbar-release-preflight.json，核验 target/screen-record-custom-toolbar-release-verification.json。未自动启动、未发布；实际 GUI／混合 DPI／操作手感、历史重启恢复及视频捕获排除仍待运行验证。

## 2026-11-12：紧凑工具条／透明投影／系统声音源码完成

- 550 逻辑点主体、较矮输入框与标准 ComboBox 居中、Body 提示字号、简写停止快捷键、无结果分割线。同一透明视口显示标准屏幕列表，透明清屏和外边距内自绘阴影避免原生阴影不稳定。
- 录制前增加系统声音按钮（麦克风图形，默认开启，关闭显示红色禁止，配置持久化）。录制锁定；不采集麦克风。WASAPI 默认播放设备回环，有限缓冲生成静音并流式交给 FFmpeg 编码 AAC 128 kbit/s 立体声。关闭不打开音频设备且没有音轨；错误提示并保留已有视频检查。Windows 0.54 直接依赖复用锁文件版本。
- cargo check --tests --locked --offline 通过：target/screen-record-audio-check.log。配置兼容用例仅编译，未运行测试程序。七语言和当前版本文档同步，关于默认两版／旧版收起配置保持不变。实际 GUI 透明圆角／投影、混合 DPI／菜单避让、主窗口显示、音频格式兼容、同步与长录制、静音恢复和设备中断、捕获排除待运行验证。
- 未重建 EXE、未启动／发布。上次 2508DC1A56C38578A6EB8F7FC6390113B5F842489415B560B1A6D49FA887B2EC 的 Release 不包含此轮；如用户授权构建，先重新检查目标程序进程与 EXE 独占访问，禁止自动关闭运行程序。

## 2026-11-12：紧凑录屏工具条与系统声音 Release 已重建

- 用户明确授权后，确认 unity_yaml_viewer 无运行进程、目标 EXE 可独占访问，执行 cargo build --release --locked --offline 成功（约 1 分 08 秒）。target/release/unity_yaml_viewer.exe，版本 1.3.5，33280512 字节；SHA-256：A7BF34CE5A37601344DEE8C5B238F53FF3C8C85452B0AF99D4C033766F66AB9E。
- 本次产物包含紧凑输入与标准屏幕下拉框、正常字号提示与无分割线结果区、透明圆角及自绘投影调整，以及默认开启并记忆的系统声音开关和 WASAPI 回环采集，连同工作区此前修改。
- 构建日志 target/screen-record-audio-release-build.log；占用检查 target/screen-record-audio-release-preflight.json；产物核验 target/screen-record-audio-release-verification.json。构建仅有既有 vendor 与 media_trim.configure 未使用警告。未自动启动、未发布；实际音频同步、静音恢复／设备兼容、透明圆角投影及捕获排除仍待运行验证。

## 2026-11-12：外圈黑底修正／历史上限滑条，EXE 待重建

- 用户实拍确认 A7BF34CE… 的工具条外圈黑底仍存在。根因是旧 glutin-winit::finalize_window 清除透明属性，winit 未启用 DWM 透明。vendor/glutin-winit 0.5.0 增加 Windows 保留透明请求的小补丁，通过 Cargo patch 接入；保留 MIT 许可和 LOCAL_PATCHES.md，不修改外部 Cargo 缓存。依据上游 https://github.com/emilk/egui/pull/8423 ，不整体升级 eframe。
- 录屏设置历史条数改为数值框加主设置同款 theme::slider，20–50、默认 20，保存后生效。关于七语言及指南同步。
- 待验证：真实透明圆角／阴影、屏幕列表展开、全屏隐藏后恢复、混合 DPI／跨屏、捕获排除及滑条保存取消。此轮不含新 EXE；上一次 A7BF34CE… 不含此修复。后续用户授权构建时须重新检查程序及目标 EXE 占用，不自动关闭程序。
- 追加工具条收紧与关闭图标调整：按首排实际控件宽度计算主体宽度，保留阴影透明外边距；关闭图标为物理像素对齐的圆头矢量 X。长结果路径在同一宽度内显示，不再撑宽。此轮同样待新版 GUI 验证。
- 验证：cargo check --locked --offline 通过（target/screen-record-transparency-check.log）；cargo tree 确认 eframe 使用本地 glutin-winit 0.5.0 补丁，原许可及其他原始源码核对一致。七语言摘要、默认两版／重开收起配置和 git diff --check 通过。仅有既有 vendor／缓存及 media_trim.configure 未使用警告；未运行 GUI、未生成新 EXE、未发布。

## 2026-11-12：透明工具条修正／紧凑宽度／矢量关闭按钮 Release 已重建

- 用户明确授权后，确认 unity_yaml_viewer 无运行进程、目标 EXE 可独占访问，cargo build --release --locked --offline 成功（约 59 秒）。target/release/unity_yaml_viewer.exe，版本 1.3.5，33383424 字节；SHA-256：9573870B6095AB9F9C46E25E75C0436F5B6DE502EEBD878198FF8130E94338DE。
- 本次产物包含 glutin-winit 0.5.0 的 Windows 透明标记修复、按第一排实际控件宽度收紧的工具条、圆头矢量关闭 X、录屏历史上限数值框与主设置同款滑条，连同此前系统声音及工作区修改。
- 日志 target/screen-record-transparency-release-build.log；占用检查 target/screen-record-transparency-release-preflight.json；产物核验 target/screen-record-transparency-release-verification.json。仅有既有 vendor 与 media_trim.configure 未使用警告。未自动启动、未发布；实际黑边消失／圆角投影、菜单及隐藏恢复、混合 DPI、关闭图标清晰度与宽度、历史上限滑条、声音同步和捕获排除仍待运行验证。

## 2026-11-12：共用 error.log 与录屏故障诊断源码

- 用户要求先记日志并指定 error.log；全软件入口为 error_log::write/error，初始化接标准日志 Warn/Error 与 panic 回溯。启动错误、后台任务失败／中断和录屏阶段已接入。日志 `%APPDATA%\UnityYAMLViewer\error.log`，约 2 MiB 轮换为 error.log.1；未声称全部历史 UI 报错已接入。
- 录屏日志包含会话 ID、参数、WASAPI 接口／格式／错误码、FFmpeg 参数／PID／stderr／退出状态及文件状态。错误窗置顶且手动关闭前保留，可复制／打开日志；工具条保留错误详情入口。
- 用户反馈的三秒后停止无文件尚未定位。现有 FFmpeg 合成流输出成功，WASAPI 初始化探针成功（48 kHz 双声道 float32，零数据包）；真实采集未验证。证据在 target/recording-start-diagnostic。按用户“先日志”要求，中央大数字倒计时暂未实现，保留后续待办。
- 未重建 EXE；上次 9573870B… 不包含日志机制。下一次用户授权编译后须先查占用，再通过新版复现并读取 error.log 定位。未启动／发布。
- 验证：cargo check --tests --locked --offline 通过（target/screen-record-error-log-check.log），含 UTF-8 追加／轮换／超大日志截断回归用例的编译检查，未生成或运行测试程序。七语言新文案／关于摘要、关于默认两版与折叠设置及 git diff --check 已核对。错误详情显示时暂时隐藏置顶工具条，关闭详情后恢复，防止遮住错误。日志实际写入与 UI 保持仍待新版运行核对。

## 2026-11-12：共用 error.log 诊断版本 Release 已重建

- 用户明确授权后，检查 unity_yaml_viewer 无运行进程且目标 EXE 可独占访问，cargo build --release --locked --offline 成功（约 59 秒）。target/release/unity_yaml_viewer.exe，版本 1.3.5，33509888 字节；SHA-256：08F579F92B19C5ED5DE95C78359FE1BC2265CB15B5BFB224959271F5EEFA2C80。
- 产物包含共用 error.log、标准运行库警告／错误和 panic、后台任务失败记录，以及录屏会话阶段／声音接口／FFmpeg stderr 与退出信息；录屏错误可持续查看、复制并打开日志，连同此前工作区修改。中央大数字倒计时仍待实现；自动结束且无文件的根因待用本次版本复现并读取日志定位，不宣称修复。
- 构建日志 target/screen-record-error-log-release-build.log；占用检查 target/screen-record-error-log-release-preflight.json；产物核验 target/screen-record-error-log-release-verification.json。仅有既有 vendor 和 media_trim.configure 未使用警告。未自动启动、未发布；日志实际写入／轮换、错误窗口保持和真实录屏仍待运行验证。

## 2026-11-12：录屏 PCM 暂时不可写修复／中央倒计时／字幕浏览条源码完成

- 用户实测先正常后重录失败；error.log 已明确定位 write PCM 的 10035，WASAPI 初始化与启动正常。改用 8 MiB 有界发送队列和短写偏移，WouldBlock 不作为致命错误、不重复或丢失字节；采集继续，5 秒无写入进展才失败，停止最多 2 秒排空。原失败轮存在 199812 字节部分视频。新版连续重录／同步仍待实测。
- 中央倒计时已补：独立透明捕获排除窗口显示 3→2→1，截止或取消关闭，工具条去掉固定三秒文字。多屏混合 DPI、实际数字位置及输出排除待验证。
- 字幕浏览条复用视频／音频同款比例滑块，去蓝色填充及时间文字；保留全宽、间距和只平移不定位播放的操作。
- cargo check --tests --locked --offline 通过（target/recording-pcm-countdown-timeline-check.log），含新增 PCM 队列回归和字幕间距用例的编译检查，未运行测试程序。七语言与文档同步；未重建 EXE、未启动／发布。上一构建 08F579F9… 不含本轮，用户授权构建后仍需先检查占用。

## 2026-11-12：PCM 10035 修复／中央倒计时／字幕浏览条 Release 已重建

- 用户明确授权后，确认 unity_yaml_viewer 无运行进程、目标 EXE 可独占访问，cargo build --release --locked --offline 成功（约 1 分 09 秒）。target/release/unity_yaml_viewer.exe，版本 1.3.5，33502720 字节；SHA-256：F4739FB0AC34BD4D4A36B588CD60AD354D67E29CC4D91B56A1669CC3AB21A52F。
- 产物包含录屏 PCM 非阻塞暂时不可写的有界队列重试、区域中央 3→2→1 大数字倒计时，以及字幕／视频编辑共用比例浏览滑块，连同此前 error.log 及工作区修改。未自动启动；连续重录、声音同步、倒计时显示和捕获排除、字幕滑块实际交互仍待运行验证。
- 构建日志 target/recording-pcm-countdown-timeline-release-build.log；占用检查 target/recording-pcm-countdown-timeline-release-preflight.json；产物核验 target/recording-pcm-countdown-timeline-release-verification.json。仅有既有 vendor 和 media_trim.configure 未使用警告，未发布。


## 像素 Tile / Photoshop UXP（2026-11-16）

新增 src/asset_viewer/pixel_tile.rs；文件菜单、图片工具栏及 .uytile 打开入口已接线。支持单层像素编辑、同图／多 Tile 循环、跨格绘制、带高度预览、工程保存与当前 Tile PNG 导出。独立 PS 原型位于 plugins/photoshop-isometric-tile。

未执行生成可执行程序的命令；Rust 测试只做 check，未运行。界面与 PS 插件均待实机验证，不代表已发布。保留本轮开始前已有录屏、媒体、字幕和文档等工作区修改；未提交。

### PS CCX 试装包（2026-11-16）

- 产物：plugins/photoshop-isometric-tile/dist/isometric-tile-preview-0.1.0.ccx（6147 字节）。
- SHA-256：ed397ddaf6c57512860e4bfc9ef98c63d408ea32ca6305357698e966d66a2d60；旁边保留 .sha256 文件。
- package.ps1 可重现封装并逐项检查包内 5 个文件；只封装插件资源，不生成 Rust 可执行程序。源码 JS 语法、PNG 编码测试通过。
- 未使用 UDT（当前环境未安装），按 ZIP 格式生成试装容器；Creative Cloud 安装、PS 加载与卸载待用户试装，不能作为已验证发布包。


### 安装器源码、PS 左右布局与 PSD Slot（2026-11-16）

- 独立工程：plugins/photoshop-isometric-tile/installer；Cargo.lock 独立维护，check --offline --locked --tests 已通过，仅检查，不运行测试、不生成目标 EXE。复用主项目图标；安装器 build.ps1 只有用户确认编译后方可执行，已做语法检查而未执行。
- 用户已手动加载 PS 面板；当前插件源码更新为 0.1.2，左侧设置宽 260px，右侧自适应预览，增加多文档 Slot 绑定和变更缓存。模拟宿主与 PNG 编码检查通过；新版 PS 效果仍待用户验证。
- 未改动用户已安装的插件目录，未关闭 PS。用户需要关闭 PS，再用当前四个源码文件覆盖手动安装目录后重新打开。

### PS 0.1.3 手动更新产物

- dist/isometric-tile-preview-0.1.3-files.zip：6396 字节，SHA-256 92b55e5d200f3d03af317b78f0847430e94b196ad94c7a0115cd22224c390476，只有四个运行文件，解压到用户已验证的插件目录。
- dist/isometric-tile-preview-0.1.3.ccx：8539 字节，SHA-256 7fa2ea8558dfb6dd19ebba47f5fc99063b3e246a0ee5ca5b4023e27d2c9e37c8。两包逐项核对源码字节一致，哈希文件在旁边保留。
- 当前版紧凑间距、顶部版本号来自清单、左右布局与多 PSD Slot。仍需 PS 实机复核，未对用户目录执行安装。安装器目标 EXE 未生成。

### PS 0.1.5 模式与边缘回绕边界

- 单文档网格／多文档 Slot／单 Tile 重复共存。新增顶层 Multiply 全锁定辅助层、单文档斜轴网格预览及逐格透明 PNG 导出；3×3 九张、256×128 拆四张128×64 已由模拟宿主与实际 PNG 解码校验。
- 源码还未覆盖用户已安装目录；PS 实机效果待验证。自动隐藏辅助层的读取使用模态历史回滚，需重点检查锁定、可见性、撤销、画笔光标与忙碌时行为。
- 用户进一步澄清重点是 PS 原生画笔的菱形边缘回绕；该能力未实现，界面和文档已明确，不应以副本更新冒充回绕。正在查 PS 内的现成方案（Artlandia SymmetryShop 等），不再以独立像素软件替代需求。

### PS 0.1.5 产物与 PS 原生回绕调查

- 四文件包 dist/isometric-tile-preview-0.1.5-files.zip：12125 字节，SHA-256 94c7f9c14a6012e95fb50dba0e0b9a198f14031729550e3e6b76485a7971b22a。CCX：15008 字节，SHA-256 ae3cf292cd1f55acaebaedb6139c0c3d38fe13c428c49ef5f9d3f50294300044。包内字节与源码核对通过；没有自动安装。
- PS 内的现成候选：Artlandia SymmetryShop 4。官方 v4 页面说明 Photoshop 画笔、橡皮等操作会触发 Linked Pattern 自动重建，控制路径可调整重复大小与方向；官方 requirements 范围为 CC 2014–2025，包含 PS 2024。https://artlandia.com/products/SymmetryShop/v4.html 及 https://artlandia.com/products/SymmetryShop/requirements.html 。尚未实际验证等距菱形跨边缘原生笔刷逐点回绕；不能把 Linked Pattern 自动重建视为已确认等价。


## 软件内像素 Tile 回绕与多屏预览（2026-11-16）

- 修改 src/asset_viewer/pixel_tile.rs：单／多格周期回绕、1–32方形刷头、整组编辑、独立副本、最多64张、工程v2兼容v1；窗口设置／绘制／预览三列，独立只读预览走 native_window 多视口。
- 独立预览不会调用 finish_stroke，避免副视口无鼠标按下状态提前提交主视口笔触；主视口修改或副窗口开关／缩放时请求重绘。绘制纹理按受影响 Tile 更新。
- cargo check --tests 已通过；Rust测试未运行以遵循不生成可执行程序约定，独立几何样例核对通过。真实窗口布局、多屏 DPI、拖动、关闭恢复和画笔回绕手感仍待授权构建后运行验证。保留原工作区媒体、录屏等修改，未执行安装、构建或发布。

## 用户授权后生成验证产物（2026-11-16）

- 最新主程序源码按用户参考图将Tile工具改为互斥图标（画笔／橡皮／滴管），Tool枚举替代erase/pick布尔，点击当前工具不取消，切换finish_stroke，Alt临时取色不改变所选。使用icons统一SVG绘制，新增brush/eraser/eyedropper三资源及画笔七语言tooltip；未编译主程序EXE，实际UI待验证。

- 最新双产物交付：2026-11-17用户分别授权主程序和PS安装器，均检查进程关闭和EXE未占用后Release成功。
  - `target/release/unity_yaml_viewer.exe`：1.3.6，33605120字节，SHA-256 `38754ab83aca05a8375c87445304b2ea24190d3b79c494015c00f959f115ca8c`；含主图平滑RGBA8回调及Tile关闭／工具布局／滚轮／HEX源码。
  - `plugins/photoshop-isometric-tile/installer/target/release/ps-tile-installer.exe`：内嵌插件0.1.0，5196288字节，SHA-256 `700094e1b9c743e6bb844ab2173d05d1ae6285c7383d5044ee0007cf3dba123e`；含边界复制、历史方向比较、自动wrap-status及统计。
- EXE版本资源核对通过，两个输出旁保留本地.sha256。PS安装器5项Rust及wrap／PNG／panel／icon检查全部通过。未自动运行或安装、未发布、未生成旧格式资源包；实际GPU和PS表现待用户复验，以下旧构建数据为历史。
- 主程序Release专项测试已实际执行：render_system::image_preview::tests 2项、pixel_tile::tests 9项全通过；不替代真实GPU上下文测试。构建日志target/alpha-smooth-release.log，测试日志target/alpha-smooth-tests.log和target/pixel-tile-tests.log；安装器日志仍在其target目录。

- 最新主程序平滑亮边源码：asset_viewer主图片平滑改用render_system/image_preview.rs回调，gamma预乘RGBA8经现有video::Renderer手动双线性／预乘混合，独立Gpu.image_preview缓存，不走egui sRGB纹理过滤再gamma转换；pixel模式不改。ImageTab缓存按原图Arc／通道／Alpha键重建，预算及淘汰同步，GPU shutdown释放图片缓存。
- cargo check --tests通过，新增亮边与部分Alpha检查仅编译未运行，实际主窗口效果待授权构建后验证；本轮未生成EXE，不能把该主程序修复计入已交付PS安装器。

- 最新用户最终规则：边界覆盖原位保留且复制到对边，真正越界才搬移清空。wrapPixels新增copied统计和RGBA直接复制，不积累Alpha；读取前一historyStateID比较变化侧（支持内向外），缺少历史按外缘向内并提示，透明源不传播擦除。原导出diamondMask范围不变。
- 已加入紧邻自动开关的wrap-status，显示等待paint／200ms延迟、手动自动、完成搬移/边界复制数、位移、跳过和失败原因；既有笔迹不开启即处理。wrap-check新增四边保留同步、下边2×2配对、内侧历史变化、半透明幂等和状态时序通过，panel检查通过。未生成新EXE、实机待验证，保持0.1.0；前述唯一归属试验已撤回，PSD路径问题不阻塞当前实现。

- 最新回落排查：用户明确仅左下／右下到上方差1像素，四边辅助覆盖都保留。已撤回未交付的insideWrapUnit互斥判断／repeatMask预览试验，实际仍diamondMask保边，不接受“重叠就必少一像素”的解释。新增2×2下向上整数位移和四边保留测试通过，但实机根因未确认；已异步询问回落前PSD完整路径，需实际源像素定位，不能写成已修复。
- 源码新增wrap-status紧邻开关，显示手动／自动区别、等待paint／200ms延迟／执行／完成含位移统计／状态变化跳过／失败。开关只启用监听不立即处理旧笔迹，手动按钮可处理旧内容。模拟状态时序通过，未重新生成安装器，版本0.1.0。

- 最新交付：2026-11-17用户授权编译PS安装器，进程关闭及独占打开检查通过，Release成功；同路径EXE5192192字节，SHA-256 `39c4772564fdc76b6f549a814d8b64dc4044738ee27d993d0afad7cb6bffc71e`。含普通层手动／自动回落、Web用途PNG无损压缩、辅助线边缘包含与滚轮焦点调整，0.1.0。5项Rust安装器测试及wrap-check／check／panel-check／icon-check全部通过。未自动安装、未发布、不生成CCX／ZIP；实际PS重点验证回落事件与撤销、源尖角转换导出、真实PNG大小及滚轮，主程序EXE未重建。

- 用户询问旧图标是否无用，核对manifest／安装器／生成脚本后删除四个无引用的tile-dark-23.png、tile-dark-46.png、tile-light-23.png、tile-light-46.png；保留基础名和@1x／@2x。icon-check通过。删除前四文件已由用户暂存为A，本轮仅删除工作区文件，未改暂存区，当前AD需用户下次暂存时纳入删除。

- 最新PS源码实现当前普通层回落：manual按钮与可选paint事件自动处理，双轴周期映射1×1／多格、源清空、同层透明叠加，保留边界和其他层；RGB8／普通可见未锁定／正常混合100%层，拒绝蒙版及效果等，读取完整图层bounds含已有画布外内容，最多16M像素。历史事务失败回滚／一步撤销，自动处理核对历史身份避免undo重做。wrap-check.cjs覆盖映射、负范围、alpha、幂等、限制、回滚与自动事件通过；未实机验证、未编译EXE，0.1.0。未加画布缓冲区，画布外未记录笔迹与对边橡皮仍不支持。
- PNG导出改为web=true无损滤波+LZ77 fixed-Huffman压缩，必要时回退stored；8位RGBA不降色、只IHDR/IDAT/IEND。独立unfilter+Node zlib随机及结构RGBA回读逐字节／CRC通过，渐变128×64 32900→387字节，真实纹理压缩结果不承诺。不是PS原生Save for Web命令；preview默认仍stored以免每次捕获新增压缩开销。新增png-test-utils.cjs仅测试使用，不部署。需与本轮边缘覆盖及滚轮焦点调整一起授权构建后实机验证。

- 用户最终明确边缘规则：应切菱形内部并包含辅助线覆盖范围。已以diamondMask统一转换／平面预览／cellPNG：内部并集gridRaster边界覆盖，保留源RGBA不烘焙线色、矩形外角透明。上一轮完整矩形方案被替代，现不是保留所有矩形像素；边界可在相邻切片重复。新增全部guide像素覆盖与四端转换／PNG检查通过，真实PS待验证，尚未重建EXE，版本0.1.0。旧转换丢失像素需源文档重新转换恢复。

- 最新PS源码修复转换丢尖角：移除readSlotPixels理想菱形判定，保留完整矩形RGBA（仍按设定尺寸／8位sRGB），每Slot独立摆放。新增全缓冲保留和四端尖角检查，模拟通过。旧转换doc不自动恢复，需源文档重新转换；cellPNG导出仍有独立硬遮罩，尚未宣称解决其边缘保真。未编译安装器，保持0.1.0；需与滚轮焦点调整一并交付验证。

- 最新PS滚轮兼容源码：用户确认预览wheel未接收、文档仍滚动；stage加tabindex=1、mouseenter／mousedown focus、捕获阶段非passive wheel、前景img pointer-events:none。模拟检查通过，真正PS事件分发待验证，未重建EXE。参考官方UXP正tabindex说明和开发者报告 https://forums.creativeclouddeveloper.com/t/bug-mouse-wheel-scrolling-not-working-in-uxp-panels-when-zoom-with-scroll-wheel-is-enabled/12437 （报告针对27.11+，不能直接认定PS2024同因）；没有修改全局偏好。
- 用户进一步询问单文档回落层范围，已说明建议仅当前普通像素层、排除辅助层及其他层；回落功能仍未实现，不能把该设计描述为当前能力。

- 2026-11-17最新交付：用户明确授权编译PS安装器，检查进程关闭和EXE未占用后Release成功。同路径EXE5178880字节，SHA-256 `44d2c616c8a4ace82220b70aa30000e875002b31629369704db46b0fd38ab83d`。插件保持0.1.0，包含最新像素中心格线、2／3／4预设、转换单文档、错位选择、1:1和滚轮。5项Rust及图标／PNG／模拟宿主与转换检查全通过，未自动安装、未发布；实机待复验，主程序未重建。
- 按EXE单一交付约定，本轮未调用旧格式package.ps1，未重新生成CCX／ZIP；以下资源包记录为已清理历史。

- 最新PS源码增加预览wheel缩放，仅preview区域监听，单位归一及单次幅度限制，0.1–10倍，与底部及1:1共享updateZoom。方向／边界／零增量和无额外采样模拟检查通过；实际PS待验证，尚未重建安装器，保持0.1.0。

- 最新PS源码在缩放条右侧新增zoom-reset（1:1），复用updateZoom同步数值／滑条、回到1倍；从10倍复位及不额外读取模拟检查通过。未编译安装器，版本0.1.0。

- 最新PS源码增加可选错位预览：多Slot下stagger-mode选择无／沿列／沿行／双向，列行各0–8整数、默认2，可组合1×2／2×1。按相邻循环组奇偶映射来源Slot，地面格点不变，标签／点击匹配来源；仅预览，不改绑定和转换原排列，不额外采样。纯映射与模拟UI验证四模式、负坐标双组周期、单行单列排列与1×2／2×1偏移通过，真实PS待验证、未生成EXE，版本0.1.0。前述待选方向现已落实为用户可选。

- 最新PS源码增加“转换为单文档”：多Slot平面排列转新doc，每格独立像素层含空格／重复引用、行列顺序，顶层锁定Multiply网格，自动切换单文档刷新；源可见画面8位sRGB按设定尺寸缩放／裁菱形，不保留原PSD内部层结构，源文档保持不合并。源去重读取、辅助层历史回滚、目标部分失败保留；3×2位置／顺序／空格／重复／切模式及三类失败模拟通过，实际PS未验证、未生成EXE，版本0.1.0。
- 用户追加“错一个2×2”预览，已异步询问沿列错2／沿行错2／行列各错2，等待回答，不应擅自把错位预览写入单文档转换几何。

- 最新PS源码将快捷排列改为2×2／3×3／4×4，8×8仅手填，仍支持64格及缩小后保留绑定。三个快捷值、手填8×8和3×5模拟检查通过；未重新编译安装器，后续与像素中心格线修正一并构建，0.1.0。

- 最新PS网格再修正：用户指出下移一像素；旧预览与PSD共用栅格仍有整数落点／像素中心偏差和底端clamp问题。gridRaster现按像素中心主轴求交、裁除越界、不压缩端点，新增独立对称与尖角检查通过。新版预览及新建辅助层受益，已有PSD层不自动重写；尚未编译安装器，0.1.0。

- 用户要求只通过 EXE 安装：已删除 dist 内22个历史 CCX／ZIP及对应.sha256，新增插件目录.gitignore忽略dist；package.ps1默认不生成，仅显式-GenerateLegacyArchives可生成备用旧格式，默认无产物检查通过。之后常规安装器编译不再附带调用该资源打包脚本；源码、当前EXE及本地构建／校验日志保留。以下资源包路径和哈希为已清理的历史记录。

- 最新交付：用户授权后检查安装器关闭、EXE未占用，Release成功；同路径EXE 5169664字节，SHA-256 `a4503a022ec62e7bbb244c7eaec4f9d732558b1ad22219d32aa69cf7c993e5c6`，内嵌0.1.0含底部0.1–10缩放条及Slot坐标开关前置。5项Rust及图标／PNG／模拟宿主检查全部通过，未自动安装、实机待验证，主程序未重建。
- 同步手动ZIP16304字节，SHA-256 `da7946d28dd3eb8414f825119152f9aeddd2355fbc93f26fd1e539105f685242`；CCX19675字节，SHA-256 `2f9d3faf16141aaf42beced79e767a0311083fb3075123303787109d7b6affcd`。以下旧哈希为历史产物。

- 最新PS布局源码：show-slots开关移至selected-slot下方、文档绑定／新建／导出之前，便于就近控制坐标标签。模拟检查通过；尚未与底部缩放条调整一起重建安装器，保持0.1.0。

- 最新PS源码：缩放移到预览区底部固定条，数值框加range滑条同步，0.1–10倍（旧EXE上限8），即时拖动复用捕获缓存。边界、双向同步、无效输入恢复、无额外采样模拟检查通过；尚未重建安装器，0.1.0。

- 最新交付（本轮“可以编译”按上下文编译 PS 安装器）：占用检查通过，Release成功，同路径EXE 5168640字节，SHA-256 `91928024ba85c3d85b009471894c76f3f310a5dfe4d4e9494969ca158ef5b9d9`。包含棋盘格固定图块、刷新恢复、网格对齐、Slot圆角和宽高前置，保持0.1.0。5项Rust测试及图标、PNG、模拟宿主检查通过，未自动安装，实际PS待复验；主程序尚未重新生成。
- 最新手动ZIP十文件16023字节，SHA-256 `1d93aae4287627ff49f875dc68ac55fa79afd79f97fd652427472b50c19c3afd`；CCX十一文件19329字节，SHA-256 `8b0433d16269a73135ee109b404f01e147ced46951bc07b11af35439adaedc7d`。以下旧哈希和未构建标记为历史记录。

- 用户确认“卡死”为插件状态异常，PS 未卡死。源码 refresh 统一捕获背景／状态校正异常，start 先建立轮询，mode 保持上次有效选择，reconcileControls 按配置变化修正显示；空文档记录 lastKey。模拟背景故障后恢复、无 change 配置更新、无效下拉保留模式及重新开文档通过；未确认实机确切触发点，未编译新安装器，0.1.0。后续交付需包含棋盘格、网格对齐、圆角、尺寸前置及此恢复逻辑。

- 最新 PS 棋盘格源码修复：新增 preview-stage／preview-background 底层，固定256px PNG图块平铺（棋盘格8逻辑像素），移除旧全视口缩略背景拉伸。复用节点、缩小回收、颜色模式隐藏，主预览节点不受影响。非整倍数视口和像素检查通过，真实PS待验证；现有EXE不含此修改以及格线对齐、Slot圆角和宽高前置调整，保持0.1.0。

- 最新 PS 布局源码将宽高输入及预计画布尺寸移到循环行列之前（带高度选项下方），避免新建操作上方找不到尺寸。模拟宿主检查通过；尚未重建安装器，后续与网格对齐、圆角修复一并打包，版本0.1.0。

- 最新 PS Slot 样式源码：固定2px浅色描边和13px圆角，蓝色选中／深色未选中，避免点击后默认边框消失；模拟检查覆盖选中／取消样式，实际PS待验证。尚未重建安装器，需与网格对齐修正一并打包，版本保持0.1.0。

- 用户最新实机反馈并截图确认 PS 折叠菱形图标已显示，图标该场景验证通过；先前“图标未验证／空白”为历史状态。其他主题／DPI及最新网格对齐修正仍待验证，版本不升级，保持0.1.0。

- 最新 PS 源码修正网格偏移：previewGridImage 不再按屏幕尺寸／宽高减一绘制，改用来源采样尺寸、与 PSD 共用 gridRaster，缩放时复用同一 PNG。新增2×2／3×5、0.5／1／2／4倍率逐像素比对，通过；实际 PS 待验证。现有安装器不含此修正，插件仍0.1.0，未重建。

- 最新主程序源码支持工具栏 HEX 颜色输入，#RRGGBB 保留 Alpha，#RRGGBBAA 可设置 Alpha，非法内容不修改颜色、失焦恢复；拾色器及 Alt 取色同步显示。cargo check --tests 通过；与布局／滚轮／关闭修复一起等待后续授权生成主程序。

- 最新主程序布局源码：按标注将倍率／网格放到各区标题旁，新增独立 preview_grid 状态；绘制工具集中到绘制区顶部 drawing_tools，可换行，左侧仅保留配置与文件／工程。cargo check --tests 通过；主程序未重建，后续需连同关闭弹窗与滚轮缩放一起验证。

- 最新主程序源码：绘制区及循环预览支持悬停滚轮缩放（独立预览同样支持），绘制区鼠标锚点、预览中心缩放，分别保持现有范围。cargo check --tests 通过；未生成主程序 EXE，需与关闭确认弹窗修复一起构建后验证。

- 最新主程序源码修复：用户反馈像素 Tile 点 X 无提示，截图实际左设置栏内有被裁切的行内确认。已改为主 Tile 视口中央 egui::Modal，继续／放弃关闭两按钮竖排，Esc／遮罩取消，关闭请求主动重绘。cargo check --tests 通过；未生成新主程序 EXE，实际窗口行为待验证。PS 安装器不受此项主程序修改影响。

- 最新安装器交付（用户明确授权）：先检查进程关闭和目标 EXE 未占用，Release 成功。路径仍为 `plugins/photoshop-isometric-tile/installer/target/release/ps-tile-installer.exe`，5167616 字节，SHA-256 `490e4566ede93dc2c2e9e30aa898d8005aab4f4c2f50fb7b86b3e81bb35c9780`。包含上述背景／辅助网格／Slot 缓存／图标兼容修改，版本保持 0.1.0。5 项 Rust 安装器测试及图标、PNG、模拟宿主检查通过；未自动安装，PS 实机仍待验证。
- 最新 0.1.0 手动 ZIP 十文件、15690 字节，SHA-256 `111e5a8a82eb99495615151509a3420c44efef251165edb5757858b06c04036d`；CCX 十一文件、18996 字节，SHA-256 `18f062769fcad33660f2b4677dd72e239a692f7e2915a453c95bab2809d9db90`。下文尚未编译或其他哈希均属历史构建。

- 最新用户实机反馈：折叠图标仍空白，不能标记修复完成。源码改 generic 图标用途，插件级同步备用 icons，补 tile-dark@1x.png／tile-light@1x.png（与基础图字节相同），安装／打包列表十文件，图标检查及 cargo check 通过。未确认根因，未生成包含此调整以及背景／预览网格／Slot 缓存修复的新安装器，版本保持 0.1.0。

- 后续 Slot 闪烁排查源码修复：slotUI 按排列形状复用按钮，隐藏模式不刷新文档下拉，重复绑定 change 不触发刷新；capture／refresh 缓存采用网格回滚后的 history ID，防止循环模态采样。新增模拟回滚改变 ID 后五轮无重复捕获、Slot 原节点选中／取消选中测试，通过。实际 PS 待验证，现有 EXE 不包含本轮修复及预览背景／网格，版本保持 0.1.0。

- 最新源码新增预览辅助网格开关 show-grid（默认关），单／多 Slot 显示地面菱形、单文档依实际行列分格，透明黄色 PNG 叠加并鼠标穿透，不影响 PSD／导出；与标签开关独立。模拟宿主测试通过，含 3×3 单文档及不额外 getPixels；尚未生成包含背景与此网格功能的安装器，插件继续 0.1.0。

- 后续源码新增预览背景选择，默认棋盘格，自定义颜色用 #RRGGBB 输入；仅当前会话，不影响源文档和 PNG。previewBackground 使用至多 512px 全视口 PNG，绕开 UXP background-repeat 不支持，背景切换不重建前景或调用 getPixels。模拟测试通过，实际 PS 待验证；当前已交付 EXE 不含此背景功能，尚未重新编译。

- 最新交付：用户授权后检查安装器已关闭且 EXE 未占用，Release 重新生成，插件版本仍为 0.1.0，包含 @2x 图标命名、预览节点复用和部署状态提示修正。安装器路径不变，5161984 字节，SHA-256 `4a53519cc317331e26663a1b6562037feff47e3a5335d3aa3cff8c944d1df34f`；5 项 Rust 测试及图标、PNG、模拟宿主检查均通过。
- 最新手动 ZIP（13834 字节）SHA-256 `225aedfb84d34f4e483b4a596447d7ffb01ac9cce523d29454ecde49edb1a4b7`；CCX（16956 字节）SHA-256 `dd939ae5cf3eae8cc599c84f20b84c19e4ff786a380ae676f45f1ba5457cd0da`。实际 PS 图标和预览闪烁待用户复验，未自动安装。以下“尚未编译”和旧哈希为先前状态。

- 用户确认 PS 可打开插件，当前待解决为图标空白与预览闪烁。源码改用 tile-dark.png／tile-dark@2x.png、浅色对应文件，manifest scale [1,2]；安装器嵌入列表、打包列表及 README 同步。新增 icon-check.cjs 校验实际路径、尺寸、透明轮廓，通过。
- main.js 新增 commitPreview 复用已挂载图片，两个预览模式不再清空整个 DOM；采样失败保留上一帧。模拟宿主、图标、PNG 检查全部通过，实际 PS 待复验。用户明确“稍等编译”，未生成新 EXE；当前 EXE 尚不包含安装提示、图标命名和节点复用修改。dist 0.1.0 图标修复 ZIP 是闪烁修复前的中间包，后续交付前需要重新打包。版本继续保持 0.1.0。

- 卸载重装排查：实际 `%APPDATA%/Adobe/UXP/Plugins/External/unityyamlviewer.isometric-preview` 八个文件哈希全部匹配当前源码，manifest 为 0.1.0，部署已成功；PS 加载结果未确认。已询问用户重新启动后的增效工具菜单情况。安装器当前进程仍运行（未关闭它），只改源码提示区分部署与宿主加载，未重新构建；现有 EXE 尚不含该文案修正。

- 最终测试版本按用户要求固定为 0.1.0（覆盖先前 0.1.5 约定）。为排查无法放大，清单明确 maximumSize 7680×4320，未锁定为固定大小；实际拖拽仍待 PS 验证。模拟检查通过，安装器重新生成且保留模态修复及菱形图标，SHA-256 `ca2f1b3b2680d14bd8ba0e58d130483a57c173c5e7f107e6d2d9d08f0dda903d`。0.1.0 手动包 SHA-256 `6af7fa0ec17f40f9af45fa087366c98c8405dccda6c0dd2fa5f12b54a720a39e`；未自动安装。

- 最新用户约定：测试未确认通过前不升级版本号。插件恢复并固定为 0.1.5，保留全部修复和图标；AGENTS.md 已记录。同路径安装器重新生成，SHA-256 `e13fb02357613003b66b566633d09f89cc0523ebc8c9b331a92d3d0b1ff6dc2e`。当前 0.1.5 手动 ZIP 为 13603 字节，SHA-256 `2e166a76e23100839f4efce27685cb83bc23999fea7c388186d080f6f2466437`。先前 0.1.6／0.1.7 及旧 0.1.5 构建哈希均是历史记录；单看面板版本无法区分本轮测试修订。

- PS 实机反馈 v0.1.5 普通 PNG 预览报模态作用域错误；已在 0.1.7 修复 withoutGrid 无辅助层直接读取分支，改为所有预览捕获均进入 executeAsModal。模拟宿主严格检查所有 getPixels 处于模态且不嵌套，全部通过；PNG 检查通过，真实 PS 效果待用户复验。
- 最新同路径安装器内嵌 0.1.7（含菱形图标），重建前脚本占用检查通过，Release 成功，SHA-256 `d49f48171dab410e770edd5987fcc3e1655590a988556b6dda18bcefb22acbcb`。0.1.7 四张图标加四个代码文件的手动 ZIP 为 13603 字节，SHA-256 `74a5c3abd4b997096a839eee07a5ff233033c8a76aade568a6f1dc9b3b24c4bc`；未自动安装。以下 0.1.6／0.1.5 哈希为前次构建。

- 后续图标更新：插件 0.1.6 新增透明空心等距菱形折叠面板图标，深浅主题各 23／46px；源图由 `plugins/photoshop-isometric-tile/generate-icons.cjs` 确定性生成。运行文件从四个增为八个，安装器和两种包均同步，PS 实际显示待用户验证。
- 同路径安装器已重新构建，内嵌插件为 0.1.6，最新 SHA-256 `f267d4b08996cb6cb0a97887fa3de518c0d1832f5a3aab0358fd5dc64ecaaced`。5 项安装器测试及模拟 PS 检查通过，未实际安装。0.1.6 手动 ZIP（13556 字节）SHA-256 `edd406b2512b9e6b1f3c9c1a6c2608c70ade924dda35d53eadf56b08c6d4fe70`；CCX（16571 字节）SHA-256 `87f65070700ee5d145f6adab628d5d112a3371b5af4b56e73dc2b74af16150bc`。以下安装器 0.1.5 数据为前次构建记录。

- 用户明确要求编译主程序和 PS 安装工具。构建前检查两程序未运行、主程序目标可独占打开、安装器目标不存在；两个 Release 构建成功，未自动启动、安装或发布。
- 主程序 1.3.6：`target/release/unity_yaml_viewer.exe`，33721344 字节，SHA-256 `6e4051397f627e3eeaba9d957d2e885dbf107b589d88c1aeae4209f8f91d1831`。
- 安装器 0.1.0，内嵌插件 0.1.5：`plugins/photoshop-isometric-tile/installer/target/release/ps-tile-installer.exe`，5140992 字节，SHA-256 `032a989460936325c975f3ad521369abf386e8e352f209d3be697d7b504a3601`。Windows EXE 头及版本资源核对通过。
- 主程序像素 Tile 9 项 Rust Release 测试、安装器 5 项 Rust Release 测试全部通过；PNG 编码和模拟 PS 宿主检查再次通过。安装器测试仅修改临时目录，未修改真实 Adobe 目录。
- 构建日志：`target/pixel-tile-release.log`、`plugins/photoshop-isometric-tile/installer/target/release-build.log`；测试日志：`target/pixel-tile-tests.log`、`plugins/photoshop-isometric-tile/installer/target/tests.log`。编译有既有依赖／无用方法警告，无错误。
- 用户待验证：主窗口三列、单／多格菱形画笔跨边、独立预览多屏 DPI 与重绘、PS 安装更新卸载和插件真实行为。安装／卸载前需关闭 Photoshop，安装器不会主动关闭它；PS 原生画笔菱形回绕仍未实现。

- 像素 Tile：互斥工具 Tab、B/I/E/U/G、Ctrl+Z/Y、[ / ] 笔宽 1–32、空格左拖及右拖平移、工程按钮置顶。cargo check --offline --locked --tests 通过，未生成新 EXE，交互待验证。

- 像素 Tile 复用独立拾色窗口，工具栏 HEX 替换为 Alpha 0–255 滑条；窗口内仍可输入 HEX。新增 editable 调用保留其他资源拾色的预览／编辑权限。未重新生成 EXE，UI 待验证。

- PS 安装器错误状态新增独立标志，PS 占用等失败提示加粗标红；重试清除错误样式。不改变进程检查，未生成新安装器。

- PS自动回落：paint事件200ms＋新画笔历史稳定500ms兜底，识别用户截图“画笔工具”；排除既有历史undo/redo、插件自身回读／回落和文档／图层切换。新增auto-wrap-check.cjs。未生成安装器，Wacom实测待验证。

### 2026-11-17 本轮双程序构建

- 用户明确授权后，检查两个固定目标进程均未运行，EXE 独占打开检查通过，再生成 release 产物；主程序1.3.6、PS插件／安装器0.1.0，不递增测试版本。
- 主程序：`target/release/unity_yaml_viewer.exe`，33622528字节，SHA-256 `e08396595cfb7c629d529b41073fa1d1d0e7977fd79ea9c27e46c8f22e5f96ca`。
- 安装器：`plugins/photoshop-isometric-tile/installer/target/release/ps-tile-installer.exe`，5199360字节，SHA-256 `a9fb56816c0aced781206c16b4e584ed0197ec74c31e40a2e75979a46f35c8a0`。对应.sha256已更新。
- 验证：像素Tile测试11项、安装器测试5项通过；Node自动回落历史、回落像素、面板转换与布局逻辑、PNG及图标检查通过。构建日志：`target/tile-ui-release.log`、`target/tile-installer-release.log`；测试日志：`target/tile-ui-tests.log`、`target/installer-tests.log`。
- 新EXE包含本轮工具快捷键、笔宽快捷键、平移、独立拾色器／Alpha、关闭弹窗及菜单排序；安装器包含历史兜底自动回落、预览设置集中、输入框对齐和安装错误标红。Wacom实际触发、PS文字与布局、主程序新增UI仍待用户实测；未发布。

- 像素Tile坐标格选择＋下方导入／清空，默认独立；去掉Tile素材下拉／添加空白／独立副本按钮。旧共享工程载入时分离，超预算拒绝且不改当前数据。适应画布已移到绘制区标题行。新测试仅编译检查，待授权构建／运行。

- 本轮新增像素Tile图层（基底默认锁定、独立绘制层、缩略图、≡拖序、右键删除／重命名、右侧锁与显隐），.uytile格式3、可见层合成及多格逐格PNG、2/3/4快捷预设；修复关闭确认重复居中原生窗口（retain_on_close_request＋CancelClose）。仅cargo check --tests，新增测试未运行；待授权编译和用户UI验证。

- PS背景色块新增原生调色板按钮，modal＋batchPlay showColorPicker，HEX／背景同步；取消不改、错误提示。color-picker-check.cjs及panel-check.cjs通过，PS实际兼容待验证，未打包。

- 用户确认PS历史兜底自动回落有效，但报告左下→右上部分像素缺色。已修复自动任务使用笔触前基线ID（连续笔触保留最早）、outside合成结束后重新同步周期边界副本。wrap-check新增软笔跨边RGBA一致性，auto-wrap-check新增基线断言；缺色修复待实机，未打包。

- PS自动回落增加文档ID绑定、显示绑定名／ID及手动改绑按钮；切其他文档暂停、关闭不改绑、取消勾选解除。事件／轮询／执行前均守卫，跨文档mock回归通过；尚未打包。

- PS自动回落重开恢复：按完整已保存文件路径匹配新ID（非文件名），网格校验、清队列与重建基线；未保存／多候选需手动绑定。修复执行前恢复导致空队列访问的边界。Node回归通过，尚未打包／PS实测。

- PS本次工作显式绑定后后台回落；收起仅停预览，销毁／取消勾选才停回落。独立wrapTimer、连续笔触不重置等待起点、错误9保留重试、最近执行信息，后台完成不展开面板。auto-wrap-check覆盖隐藏与重试等；未打包，Wacom真实持续绘制稳定性待验证。

### 2026-11-17 最新双程序构建（图层与后台回落）

- 用户明确授权，主程序与安装器固定目标均通过进程／独占占用检查。主程序仍为1.3.6，PS插件及安装器仍为0.1.0。
- `C:\Git\UnityYAMLViewer\target\release\unity_yaml_viewer.exe`：33888256字节；SHA-256 `0aded8ce0cda65e8b9b0e1a6390c177938075e88e2dbe6a162bc97c701690de8`。
- `C:\Git\UnityYAMLViewer\plugins\photoshop-isometric-tile\installer\target\release\ps-tile-installer.exe`：5207552字节；SHA-256 `ab362dab630916f4f681178e319d3a252a348b346d9b81ac2caa27c48f345356`。
- 对应.sha256已更新；主程序构建日志target/tile-layers-release.log，安装器target/tile-background-installer-release.log。
- 像素Tile测试14项通过（图层锁保护／Alpha合成／橡皮撤销、坐标格独立修改、3×3逐格导出及工程层结构等）；安装器测试5项通过。Node自动回落（隐藏生命周期、忙碌重试、绑定／重开及连续笔触）、边界像素、面板、调色板、PNG、图标检查通过。测试日志target/tile-layers-tests.log及target/tile-background-installer-tests.log。
- 本次产物包含本轮全部源代码调整；之前条目“未生成新EXE／安装器”为当时状态。主程序图层拖拽、右键／锁、光标／Alpha／关闭定位，PS Wacom持续绘制、收起后台／同文件重开／缺色修复及调色板实际行为仍需用户验证；未发布。

- 本轮像素Tile：竖向悬浮六工具＋L直线、方框笔宽快捷与滑条、图层下背景（棋盘格／自定义色块＋HEX）、.uytile可选背景字段。仅cargo check --tests，新增直线测试待运行，未生成EXE。

- 2026-11-18 像素Tile图层圆点替换眼睛／eye-off SVG与独立点击区，移除≡手柄，名称拖拽排序。新增显隐点击与composite验证测试（仅check编译），锁点击测试也待运行；未生成EXE。

- PS 单文档模式加入循环错位预览和子组＋整体联动回落设置：子组尺寸按列／行整除整体，Slot选择确定当前组，预览网格区分并高亮子组；子组同位边界联动到其他组。多文档错位预览保留。更新插件README、使用指南、1.3.6记录和七语言关于摘要。
- 当前仅修改源码与文档；未运行测试／静态检查，未打包插件或生成安装器，测试版本仍为0.1.0。需后续检查分组有效组合、PS像素边界和错位布局，尤其验证历史基线读取及自动回落实际行为。

### 2026-11-18 PS子组安装器已构建

- 用户明确授权后完成占用检查和固定目标release构建；安装器及插件0.1.0。产物：`C:\Git\UnityYAMLViewer\plugins\photoshop-isometric-tile\installer\target\release\ps-tile-installer.exe`，5,218,304字节，SHA-256 `eee038356fc66f1c21036272a4dd07b1bb98d1598f200ab8941e2c1bdb6d7f90`，相邻.sha256已更新。核对10个内嵌运行文件逐字节匹配当前源码。
- 编译前补齐模拟宿主新增控件／selected状态；新增subgroup-check.cjs及单文档错位／网格预算面板检查。七个Node脚本全部通过。双向错位预览使用缓存逐格映射，固定格点无空洞；子组网格缓存最长边512。无效配置时保留子组输入入口。
- 日志：`target/ps-subgroup-checks.log`、`target/ps-subgroup-installer-build.log`，核验：`target/ps-subgroup-installer-artifact.json`。未启动安装器或修改Adobe目录，PS2024／Wacom实际行为仍待实测；主程序未重建，先前像素Tile主程序源码改动仍不在旧EXE中。

### 2026-11-18 PS中心区域源码调整（未重编）

- 单文档网格支持更大画布，中心整数偏移统一用于预览、导出及当前层普通／子组回落；新建仍为最小尺寸，画布可中心扩展。参考内容放其他层，关闭自动回落后可编辑参考层，恢复时重新绑定；不引入同层参考内容识别或额外历史要求。
- workspace-check、wrap-check、panel-check、subgroup-check、auto-wrap-check通过。新增中心映射、奇数画布、逐格读取和未选中参考层不变检查；更新指南、插件README、版本记录及七语言关于摘要。PS实机行为待验证。
- 版本仍为0.1.0，本轮未重建安装器；上节5,218,304字节EXE及其SHA-256仍是现有产物，不包含本次中心区域修改。主程序也未编译。

### 2026-11-18 PS图层名单／扩展文档（未重编）

- 自动回落改为当前工作文档中累计记录图层ID。绑定／解绑按钮随活动层变化；暂停保留名单，解绑只删当前层，后台与重试均检查名单，写回前再次确认。跨文档主动绑定更换工作文档；重开同路径仅同ID层恢复，复制层不继承，重载插件清空名单。
- 文档设置可折叠，新建按钮简化，增加“扩展文档”。按用户确认原1,1保留为1,1；格子尺寸固定，新增行列扩展画布并保持原四周余量，通过两次原生画布补边保持旧格位置与新网格居中。重写辅助层，保留绘画层ID／像素／绑定，单步历史，失败回滚。不会自动复制Tile或重排参考图。
- 九个Node检查脚本通过（新增expand-check.cjs并扩充auto-wrap-check和wrap-check），功能／限制／验证写入1.3.6记录，七语言摘要和指南同步。仍需PS原生UI及Wacom实测。
- 本轮未生成EXE，现有安装器仍为上节5,218,304字节旧产物，不含中心区域、图层名单与扩展文档这些后续源码改动；插件测试版本保持0.1.0。

### 2026-11-18 最新PS安装器（图层绑定／扩展文档）

- 用户明确授权后通过进程与固定目标独占访问检查，release构建成功。`C:\Git\UnityYAMLViewer\plugins\photoshop-isometric-tile\installer\target\release\ps-tile-installer.exe`，5,226,496字节；SHA-256 `8b35402511bb519faf11ed9d0e6c79acc9c892779ce969f53a8df86e40dfbea3`，相邻.sha256已更新。
- 10个内嵌运行文件逐字节匹配当前源码；插件清单、EXE文件及产品版本均0.1.0。包含大画布中心区域、图层累计绑定／逐层解绑、可折叠文档设置及保留旧格位置扩展，前文“未重编”为当时状态。
- 日志`target/ps-layer-bind-expand-installer-build.log`，核验`target/ps-layer-bind-expand-installer-artifact.json`。九组Node检查已在源码修改轮通过，本轮只构建与核验。未运行安装器、未修改Adobe目录、未发布；主程序未重建，PS与Wacom实际操作仍待用户验证。

### 2026-11-18 PS折叠布局／加载文档入口（未重编）

- 修复侧栏折叠分组与按钮的布局、默认单文档格子控件初始化；提前注册宿主入口并延后执行UI工作，绑定读取异常不再阻断设置和预览。标题下新增原刷新按钮的位置，改名“加载当前打开文档”，仍只重新读取预览。
- 无文档时右侧提示打开或新建，扩展按钮禁用；关闭最后一个文档清除旧预览，暂停自动更新也生效；打开后恢复扩展入口。源代码保留扩展时的再次检查。
- panel-check、expand-check、auto-wrap-check、wrap-check通过。更新1.3.6记录、七语言关于摘要及使用指南；真实PS折叠／缩放布局尚未验证。未改动安装目录、未生成EXE、未发布。
- 当前安装器仍为上节5,226,496字节、SHA-256 `8b35402511bb519faf11ed9d0e6c79acc9c892779ce969f53a8df86e40dfbea3`，不包含本节源码修复；主程序未重建。后续编译需用户明确授权并重新检查目标占用，插件版本保持0.1.0。

### 2026-11-18 PS的1×1 Slot区简化（未重编）

- 1×1省略Slot选择／当前格／坐标开关，不显示预览标签；多格坐标默认关闭，可手动开启，临时缩成1×1保留多格偏好。仅隐藏独立选择分组，绑定、导出和回落入口保留。
- panel-check通过，使用指南、版本记录与七语言关于摘要同步，PS实机布局待验证。本次未生成EXE，现有安装器不包含这项和前述折叠布局修复，插件仍0.1.0。

### 2026-11-18 PS扩展文档锁定错误（未重编）

- 用户给出扩展失败的受保护图层错误。现在先临时解锁并选中插件辅助层，再扩展画布／更新网格，最后重新保护辅助层并恢复原选择；不解锁其他层。新增目标画布尺寸核对与失败步骤提示，操作状态移到文档设置分组下方。
- expand-check、panel-check、auto-wrap-check通过；增加真实尺寸2×2→3×3、锁定层／多选、局部锁、画布和写入失败的事务回滚检查。PS真实行为尚待用户验证，未编译、未安装或发布。
- 插件仍0.1.0，现有5,226,496字节EXE仍不包含本次及之前未重编改动；最新已构建安装器哈希仍为 `8b35402511bb519faf11ed9d0e6c79acc9c892779ce969f53a8df86e40dfbea3`。

- 后续文案调整：“自动更新”改为“自动更新平铺预览”，收笔时机说明放到title悬停提示；未改功能逻辑，未编译安装器，PS实机文字与悬停待验证。使用说明、1.3.6记录与七语言摘要已同步。

- 后续Slot布局调整：两个单文档PNG导出按钮紧接Slot坐标显示开关，位于错位和子组设置之前；1×1隐藏选择区时仍保留导出，其他模式不显示。panel-check与静态检查通过，PS实际排版待验证；版本仍0.1.0、安装器未重编，现有EXE不包含此调整。

### 2026-11-18 PS预览设置／绑定回落布局（未重编）

- 错位预览移到右侧顶部，与网格和背景设置一行显示；模式和偏移参数横排，窄窗横向滚动。只在开启错位时显示第二行说明；无文档或预览错误不影响控件切换。
- 左侧绑定／解绑按钮下依次为自动回落、子组＋整体回落及其参数；导出保留在Slot旁。刷新、偏移和回落功能逻辑不变。
- panel-check与静态差异检查通过，指南、1.3.6记录与七语言摘要同步。PS原生排版仍待验证，版本0.1.0不变；未编译或安装，现有5,226,496字节EXE不含本节及前述待编译修改。

- 随后按用户更正，回落区不再新增固定说明：去掉原重复说明／网格绘画提示，隐藏普通检测信息和次数，已有启用操作提示统一为“自动回落只在绑定的图层生效”；绑定对象、当前层和红色错误保留。panel-check、auto-wrap-check通过，文档同步，未重编。

### 2026-11-18 最新PS安装器（布局与扩展修复）

- 用户明确授权编译，进程与固定EXE独占访问检查通过，build.ps1离线release成功。`C:\Git\UnityYAMLViewer\plugins\photoshop-isometric-tile\installer\target\release\ps-tile-installer.exe`为5,231,104字节，SHA-256 `be575be5801f4783c5b7aff47868d2e01c4030570a2632a27f6e8348e8eca698`，本地.sha256已更新，版本资源和插件均0.1.0。
- 10个内嵌运行资源逐字节核对一致；已包含上次安装器后的全部PS源码调整，包括锁定辅助层扩展、折叠和缺失设置修复、加载入口、无文档提示、1×1简化、Slot导出、右侧错位设置与绑定／回落说明精简。上方未编译描述是各轮当时状态。
- 日志`target/ps-panel-layout-installer-build.log`，核验`target/ps-panel-layout-installer-artifact.json`。此前相关Node检查通过，本轮未重复测试或自动运行安装器；未修改Adobe目录、未发布。主程序EXE没有重编，PS真实UI与扩展仍待用户验证。

### 2026-11-18 PS启动与双面板源码（未重编）

- 实际PS2024日志确认entrypoints.setup因plugin.create缺失而抛错，已补齐并添加红色启动失败提示。保留0.1.0，未触碰Adobe安装目录。
- 设置与预览分为tilePreview／tilePreviewView两入口；旧入口变为窄设置面板，模式选择放入可折叠文档设置。加载会打开预览，预览可回到设置。显示面板通过Plugin Manager的自身ID调用，需要manifest IPC权限；关闭使用PS原生×，首次浮动需用户拖出标签。
- 所有控件保留直接引用；设置隐藏不停止独立预览，预览隐藏停止读取，面板关闭不主动清除绑定，插件仍运行时自动回落继续；整体插件退出／重载才清理。panel-check、auto-wrap-check、expand-check、wrap-check和icon-check通过，真实UXP多面板行为待用户验证。
- 本轮只修改源码／文档和执行Node检查，未编译或安装。现有安装器仍为5,231,104字节，SHA-256 be575be5801f4783c5b7aff47868d2e01c4030570a2632a27f6e8348e8eca698，不含启动修复和双面板。下次明确编译授权后，先检查固定EXE占用，再执行installer/build.ps1，核对10个嵌入运行文件；不递增版本。

### 2026-11-18 最新PS安装器（初始化修复与独立预览）

- 用户授权“可以编译”，安装器进程和固定EXE独占访问检查通过，离线release构建成功。产物：`C:\Git\UnityYAMLViewer\plugins\photoshop-isometric-tile\installer\target\release\ps-tile-installer.exe`，5,235,712字节，SHA-256 `86a95a2845178801a840bf17ffa099e85f3a98e6a0ddae847c5801a178e3b753`，插件／安装器／EXE版本均0.1.0。
- 10个运行资源内嵌内容与源码逐字节核对一致；已包含上节启动修复和双面板改动、模式收入文档设置，更新本地哈希文件。上方“未重编”表示各轮当时状态；当前EXE包含这些修改。
- 日志target/ps-dual-panel-installer-build.log，核验target/ps-dual-panel-installer-artifact.json。未启动安装器、未修改Adobe目录、未重编主程序、未发布。需关闭PS后安装／更新，再从插件菜单打开Tile设置，加载文档并验证独立预览；如PS把面板归组，可拖出预览标签独立浮动。实际PS行为待用户验证。

### 2026-11-18 PS设置面板固定尺寸（未重编）

- 设置入口tilePreview的最小／最大／建议尺寸统一280×700，设置区只纵向滚动；tilePreviewView仍自由缩放。用于处理用户要求移除右下角宿主缩放手柄，实际PS手柄显隐尚待验证，不能用静态尺寸声明代替实测。
- 静态核对通过，指南、1.3.6记录与七语言摘要已同步，版本保持0.1.0。未编译或安装；现有安装器5,235,712字节、SHA-256 86a95a2845178801a840bf17ffa099e85f3a98e6a0ddae847c5801a178e3b753不含本次调整。

### 2026-11-18 PS预览自动更新简化（未重编）

- 移除预览自动更新开关，显示时默认更新、未打开／关闭／收起时不读取预览，重开显示最新画面；自动回落仍独立运行，设置收起不影响显示中的预览。
- panel-check与auto-wrap-check通过，覆盖仅设置启动、预览关闭但设置保留、修改历史不读取、重开后自动更新和隐藏回落监测。中英文指南及七语言摘要同步；插件保持0.1.0，未编译或安装，实际PS显隐待验证。
- 当前5,235,712字节安装器（SHA-256 86a95a2845178801a840bf17ffa099e85f3a98e6a0ddae847c5801a178e3b753）尚未包含固定设置尺寸与本次自动更新调整；等待明确编译授权后再检查目标占用并构建。

### 2026-11-18 最新PS安装器（Slot编号与设置精简）

- 用户明确授权编译，进程与固定目标独占检查通过，离线release构建成功。安装器0.1.0，产物 5237248 字节，SHA-256 `ef4ceb4ccee4bc137e9cb132c2ab2afda6697e29cb9f467d96a60820074e4541`。10个内嵌运行文件与当前源码逐字节匹配，本地.sha256已更新。
- 包含固定设置面板尺寸、预览自动更新简化、TileSlot默认收起分组、标题右侧预览按钮、加载前网格校验与设置区错误提示、按钮及预览连续编号与两位数宽标记、移除重复回落提示。
- 面板及自动回落Node检查已通过；构建日志target/ps-slot-ui-installer-build.log，核验target/ps-slot-ui-installer-artifact.json。未运行安装器、未安装或发布、未重编主程序；PS实际布局与操作待用户验证。上述未重编是修改当时状态，本次产物已包含这些PS调整。

### 2026-11-18 最新PS安装器（统一错误与预览控件整理）

- 用户明确授权编译，安装器进程及固定EXE独占检查通过，离线release成功。产物 5239808 字节，SHA-256 `86d6582e77944ec78cffe13742f350f8f41c50f03f92f0a30ea52dd0f7f74125`，插件版本0.1.0，10个嵌入运行文件与源码逐字节核对一致；本地.sha256已更新。
- 包含标题／版本行布局、文档设置标题、统一错误区与清除按钮、空占位清理、预览编号开关迁移、Slot分组提示与分割线、隐藏背景HEX输入；包含辅助层先选择再解锁和写入前复核、空白层透明历史基线与真实历史读取错误提示。
- 相关面板、扩展、自动回落、普通／子组回落、选色检查及透明基线针对性检查已在修改轮通过；PS实机效果仍待验证。未运行安装器、未安装、未发布，主程序未重编。日志target/ps-settings-errors-installer-build.log，核验target/ps-settings-errors-installer-artifact.json。之前“未重编”是当轮状态，本次安装器包含上述全部PS调整。

### 2026-11-18 最新PS安装器（文档临时记忆与缩放恢复）

- 用户授权后检查安装器进程及固定EXE独占访问，通过后离线release构建成功；产物 5242368 字节，SHA-256 `adcdfacca93adaf8a23490a3aa8e53085e9e56f651b7e0ca0fe64d6f1024c6d3`。插件0.1.0，10个运行文件内嵌内容与源码逐字节一致，本地.sha256已更新。
- 包含文档网格／Slot／子组／错位会话记忆、设置面板恢复可调整大小及状态轮询避免重复UI写入。面板、文档设置及自动回落回归已通过；PS抖动是否消除和实际文档切换仍待验证。
- 日志target/ps-document-settings-installer-build.log，核验target/ps-document-settings-installer-artifact.json。未运行安装器、未安装或发布、未重编主程序；先前未重编为当轮状态，本次已包含上述PS修改。

### 2026-11-18 最新PS安装器（隐藏回落像素统计）

- 用户授权后安装器进程及固定EXE独占检查通过，离线release成功；产物 5241856 字节，SHA-256 `7aed4814fbbe613eb4e796130121b7fec5a8a245226cf8fce1cd444bf77cdb05`，插件0.1.0，10个内嵌运行文件与源码逐字节核对一致，本地.sha256更新。包含隐藏回落完成像素统计及前轮全部PS改动。
- 普通回落和自动回落Node检查已通过；未运行安装器、未安装或发布、未重编主程序，PS实际显示待验证。日志target/ps-wrap-status-installer-build.log，核验target/ps-wrap-status-installer-artifact.json。

### 2026-11-18 最新PS安装器（空白层首笔历史读取）

- 用户明确授权编译，安装器进程及固定EXE独占检查通过后离线release成功。产物 5242368 字节，SHA-256 `0a3d7e30407b3c6cc7804b00b7c9f321192c4f72c9415202298a1a3e1b59c617`，插件0.1.0，10个内嵌运行文件与当前源码逐字节核对一致，本地.sha256已更新。
- 已包含历史读取“No pixels in the requested area”按透明RGBA处理的修复，针对新建空白层→绑定→首笔绘制流程；相关历史像素／普通回落／子组检查已通过，PS实际回落仍待用户验证。
- 日志target/ps-empty-history-installer-build.log，核验target/ps-empty-history-installer-artifact.json。未运行安装器、未安装或发布，主程序未重编。上文未重编指修改当轮状态，本次安装器包含这项修复。

### 2026-11-18 最新PS安装器（路径网格试用）

- 用户授权后安装器进程及固定EXE独占检查通过，离线release成功；产物 5244416 字节，SHA-256 `f320e4cb9e5f9dd5ee65d67dad2a04c145335ff9219441be163daf57b175e22f`，插件0.1.0，10个运行文件内嵌内容与源码逐字节一致，本地.sha256已更新。
- 包含默认开启、可取消回退的路径网格新建入口，以及临时网格读取后的显式显隐恢复。路径文档不含辅助像素层，预览直接读合成，无临时显隐；旧文档方式保留，路径扩展暂不支持。
- 路径几何／不碰历史读取、面板、旧扩展及显隐恢复检查已在修改轮通过；路径轮廓持续显示、画笔和撤销重做仍待PS实测。未运行安装器、未安装或发布，主程序未重编。日志target/ps-path-grid-installer-build.log，核验target/ps-path-grid-installer-artifact.json。

### 2026-11-18 最新PS安装器（路径构造器修复）

- 用户明确授权编译，安装器进程及固定EXE独占访问检查通过，离线release成功；产物 5244416 字节，SHA-256 `fed4f68e55d85dcabede929dc59f56075fdf4732fcc8a74ca74d3102c3994f9a`，插件0.1.0。10个运行文件内嵌内容与当前源码逐字节一致，本地.sha256已更新。
- 包含从photoshop.app获取路径构造器的修复；路径与面板回归已通过，实际PS路径创建、绘制和撤销重做待实测。未运行安装器、未安装或发布、未重编主程序。日志target/ps-path-constructor-installer-build.log，核验target/ps-path-constructor-installer-artifact.json。

### 2026-11-18 最新PS安装器（恢复辅助图层网格）

- 用户确认保留原辅助图层及预览临时显隐方式：撤销／重做到隐藏状态时由用户手动显示网格，不增加强制显示监测。路径创建试用已撤回，已有路径文档仅保留读取兼容。
- 用户明确授权编译，安装器进程及固定EXE独占检查通过，离线release成功；产物 5243392 字节，SHA-256 `3c3b854858e53d34be221b4eca3ccd83b0a25769d46d12ebe9c323732d4f01dd`，插件0.1.0。10个运行文件内嵌内容与当前源码逐字节一致，本地.sha256已更新。
- 路径撤回、面板与扩展回归已通过；未运行安装器、未安装或发布、未重编主程序。日志target/ps-layer-grid-restored-installer-build.log，核验target/ps-layer-grid-restored-installer-artifact.json。PS实际恢复待验证，不宣称撤销历史交互问题已消除。

### 2026-11-18 最新PS安装器（绑定联动、焦点与半透明叠加）

- 用户明确授权编译，安装器进程及固定EXE独占访问检查通过，离线release成功；产物 5244416 字节，SHA-256 `3eded5e95e800de0dbdd0231284b05e23822dfeb6850af4102f6a108dca9e317`，插件0.1.0。10个运行文件内嵌内容与当前源码逐字节一致，本地.sha256已更新。
- 包含移除用户可见自动回落全局开关、绑定图层自动启用、预览不主动抢焦点及控件释放焦点、子组新增半透明笔迹叠加及擦除处理。当前和历史回落读取限定当前层；用户报告的少量跨层染色尚未复现。
- 面板、自动回落、普通回落、子组及新增Alpha检查已通过。快捷键恢复、半透明真实笔迹及染色仍待PS实测，未宣称全面解决。未运行安装器、未安装或发布、未重编主程序。日志target/ps-alpha-focus-installer-build.log，核验target/ps-alpha-focus-installer-artifact.json。

### 2026-11-18 最新PS安装器（软笔合成与绑定配色）

- 用户明确授权编译，安装器进程及固定EXE独占检查通过，离线release成功；产物 5245440 字节，SHA-256 `7de9c0632ff49bd8f501827cbf8ecef725a02c5a9d51e16c79eeb535a0c7b150`，插件0.1.0。10个运行文件内嵌内容与当前源码逐字节一致，本地.sha256已更新。
- 包含彻底移除内部auto-wrap输入控件、绑定淡绿／解绑淡红按钮，以及不透明底色上软笔增量估算。后者无法精确反推所有笔刷效果，实际接缝仍待PS测试。
- 面板、自动回落、普通回落、子组及Alpha针对性检查已在修改轮通过。未运行安装器、未安装或发布、未重编主程序。日志target/ps-soft-alpha-installer-build.log，核验target/ps-soft-alpha-installer-artifact.json。

### 2026-11-18 最新PS安装器（统一提示与圆角按钮）

- 用户明确授权编译，安装器进程及固定EXE独占检查通过，离线release成功；产物 5246464 字节，SHA-256 `8bfdd868f1544f19b671ae994455d271ac0a4a512aae95f063f9bee29b7c6a59`，插件0.1.0。10个运行文件内嵌内容与当前源码逐字节一致，本地.sha256已更新。
- 包含绑定／解绑按钮显式圆角、普通操作提示统一至标题下方、清除所有提示信息按钮及普通提示5秒自动消失。按用户决定不添加关闭／暂停预览功能。面板回归已通过，实际圆角和计时待PS验证。
- 未运行安装器、未安装或发布、未重编主程序。日志target/ps-notice-rounded-installer-build.log，核验target/ps-notice-rounded-installer-artifact.json。

### 2026-11-18 最新PS安装器（周期位置多笔迹叠加）

- 用户明确授权编译，安装器进程及固定EXE独占检查通过，离线release成功；产物 5246976 字节，SHA-256 `631842625bedf274a3da549fd0046609c426bc32b4a928e8e62faee1bb10b502`，插件0.1.0。10个运行文件内嵌内容与当前源码逐字节一致，本地.sha256已更新。
- 包含子组同一周期位置多个不同笔迹贡献合成，避免仅保留最后来源；用户确认在已有内容上叠画，实际缺口效果仍待PS实测。子组含周期冲突／Alpha及普通回落回归已通过，不宣称全面修复。
- 未运行安装器、未安装或发布、未重编主程序。日志target/ps-overpaint-installer-build.log，核验target/ps-overpaint-installer-artifact.json。

### 2026-11-18 最新PS安装器（隐藏自动检查统计）

- 用户明确授权编译，安装器进程及固定EXE独占检查通过，离线release成功；产物 5246976 字节，SHA-256 `38e75e85e0da9b74010d9e0099a9c945612922207239545e9d9587b645aad490`，插件0.1.0。10个运行文件内嵌内容与当前源码逐字节一致，本地.sha256已更新。
- 包含隐藏自动检查次数、像素数与历史ID；面板及自动回落回归已通过。用户实测软笔叠画接缝仍存在，决定保留当前方式，不做自动临时图层。遇到问题撤销笔迹，再新建透明图层绑定绘制，确认后合并；不得宣称透明合成已全面修复。
- 未运行安装器、未安装或发布、未重编主程序。日志target/ps-hidden-wrap-stats-installer-build.log，核验target/ps-hidden-wrap-stats-installer-artifact.json。

## 2026-11-19 PS 插件安装与更新引导

- 像素 Tile 设置顶部增加可折叠 Photoshop 插件入口。仅用户点击检查按钮时后台读取独立线上清单；打开窗口／展开区域不联网，不使用主程序 Latest。查询中禁用重复请求，同窗口至少间隔 60 秒，可重试；超时或错误保留手动下载页入口。
- 读取当前用户固定部署目录 manifest.json，并验证插件 ID 与版本；读取失败和未检测到分开提示。“已部署”不代表 PS 已加载。检查时刷新本地版本。按独立语义版本显示安装／更新／最新版／本地较新，支持主程序停留在 1.3.7 时获取未来插件版本。
- 清单校验格式版本、版本号、固定仓库发布地址与安装包名称，限制 64 KiB 和网络超时。只打开下载页，不自动下载安装。首版 0.1.0 尚未发布，清单 published=false，避免虚假可下载状态。需提交并推送清单至 master 后线上查询才可用，本轮未推送或发布。
- AGENTS.md 补充独立标签、版本记录、非 Latest Release、构建授权、附件核验和最后更新线上清单顺序；PS 0.1.0 独立记录已建立，版本保持不变。界面七语言同步。
- 实际界面、真实网络查询及 PS 安装后状态仍待运行验证；本轮不生成 EXE。

- 验证补记：cargo check --tests --locked --offline 通过（12.31 秒，target/ps-plugin-update-check.log）；新增清单地址／版本契约 Rust 用例仅编译未执行。七列翻译、七语言摘要条目数、默认两版与重开收起、未发布清单及唯一按钮请求入口静态核对通过。未运行测试 EXE、未运行应用或联网查询。

# PS 0.1.0 发布准备（2026-11-19，等待用户上传 Git）

- 用户要求只先发布 PS 插件，主程序 1.3.7 暂不发布；本轮仅准备，必须等待用户明确通知 Git 已上传后才发布插件。
- 复用 2026-11-18 已授权构建的安装器，未重新编译；版本／产品版本均 0.1.0，5246976 字节，SHA-256 38e75e85e0da9b74010d9e0099a9c945612922207239545e9d9587b645aad490。十个运行文件均在 EXE 中逐字节匹配当前源码。
- 候选 target/releases/ps-v0.1.0/PS-Tile-Installer-v0.1.0-windows-x64.exe；本地校验、核验 JSON 及回归日志同目录保存，不上传重复校验附件。
- 发布正文 plugins/photoshop-isometric-tile/docs/releases/0.1.0.md；计划标签 ps-v0.1.0，标题 v0.1.0，正式发布且 make_latest=false。不得创建主程序 v1.3.7 Release 或改变现有主程序 Latest。
- 发布时先核对用户推送提交及运行文件与候选一致，再上传核验 EXE；最后将 updates/ps-tile.json 改为 published=true 和准确发布地址并推送 master。当前清单仍 false，不提前声称可下载。用户本地通过主程序按钮手动检查，不自动联网。
- 尚未创建标签／Release、未上传附件、未推送。

- 准备核验完成：13 项插件 Node 回归检查全部通过，候选十个内嵌运行文件逐字节匹配；source-manifest.json 保存发布输入哈希供 Git 上传后复核。未执行安装或主程序发布。

## 2026-11-19 像素 Tile 默认移动工具

- 绘制区竖向工具栏在画笔上方新增四向箭头“移动（V）”，新编辑器默认选中。左键拖动平移绘制视图，不修改像素或新增撤销记录；B 切换画笔，原空格＋左键／中键／右键平移保留。
- 移动状态禁止可编辑循环预览落笔；独立只读预览保持只读。移动不受当前层显隐／锁定限制，悬停为抓手、拖动为抓取光标；输入文字时 V 不抢占，切换工具先结束已有笔触。
- 新增 SVG 图标，七语言移动文案及关于摘要、中英文指南同步；主程序仍 1.3.7。实际鼠标操作与工具栏外观待运行验证，本轮未生成 EXE、未发布。

- 移动工具验证：cargo check --tests --locked --offline 通过（target/pixel-tile-move-check.log）；既有工具快捷键用例补充默认移动及 V 选择，仅编译未运行测试 EXE。git diff --check、七语言摘要条目数及翻译列数检查通过。实际拖动及预览防误画待运行验证。

## 2026-11-19 PS 安装包下载、启动与定位

- 插件检查改为比较本程序管理的已下载安装包，不再读取 PS 部署目录。有效本地记录须通过版本、大小与 SHA-256 检查；记录不可读、文件丢失或损坏时按未下载处理。本地等于或高于远端时不显示下载按钮，保留打开安装器与定位目录。
- 用户点击下载后后台读取对应 Release 的附件元数据，限制同仓库固定版本／附件名、64 MiB 上限，下载进度可见；文件大小与 GitHub digest 校验通过后才写入本地版本记录。临时下载失败清理残留并允许重试，不将失败下载标记完成。
- 安装包保存在应用配置目录 ps_plugin_installers 下，完成后仅启动 EXE，不代替用户安装或更新、不关闭 PS。完整路径可见，可再次打开安装器或用 Explorer 定位文件；每次打开前核验文件。用户另行手动下载的文件不扫描纳管。打开失败保留下载记录，可再次打开或手动处理；文件失效则刷新为未下载。
- 打开界面无主动联网，检查仍须点击且有 60 秒间隔；只有明确点击下载才请求 Release API 与 EXE。手动下载链接指向对应版本页面，远端查询失败保留总下载页。
- AGENTS、中英文使用指南、能力概览及七语言关于摘要同步；主程序仍 1.3.7。未编译 EXE、未安装／启动安装器、未改线上发布；真实网络下载、EXE 启动与目录定位待运行验证。

- 下载入口验证：cargo check --tests --locked --offline 通过（target/ps-plugin-download-check.log），新增本地缺失／旧版／同版／新版／无效版本及非法缓存路径用例仅编译未执行；修正既有清单用例不再依赖线上清单未发布状态。git diff --check、七语言摘要条目数与七列翻译检查通过。未生成或运行测试 EXE，实际下载、启动、Explorer 定位仍待用户运行验证。

## 2026-11-19 透明底色填充与图层按钮交互

- 填充保留原闭合区域同 RGBA 四邻域行为；点击 Alpha=0 的透明区域时，忽略隐藏 RGB 差异，将菱形／矩形有限边界视为边界而非未闭合错误，填充连通空白。已有颜色不覆盖，闭合圈内外仍按连通性区分；仅当前可编辑层生效，支持整次撤销／重做，原大小限制及带高度模式限制保留。
- 图层眼睛／锁按钮改为仅分配布局空间后注册独立点击区域；移除包围整行的重复右键菜单交互，避免整行覆盖子按钮。名称右键重命名／删除及名称拖拽排序保留；显隐、锁定不要求先选中图层。
- 新增透明菱形底色、隐藏 RGB、已有半透明笔迹保留与撤销／重做用例，更新未闭合透明区原拒绝用例；既有眼睛及锁双向点击用例保留。实际点击、填充显示待运行验证。主程序仍 1.3.7，本轮未生成 EXE、未发布。

- 填充／图层检查：cargo check --tests --locked --offline 通过（4.87 秒，target/pixel-tile-fill-layer-check.log），仅既有依赖警告；Rust 用例仅编译未运行。git diff --check、七语言摘要条目数和七列翻译核对通过；未运行 GUI，不将按钮命中区调整视为已通过用户实测。

## 2026-11-19 数位板拖拽缩放

- 工具栏填充下方新增放大镜“缩放（Z）”。绘制区落笔／左键按下后，以初始落点为中心，水平向左缩小、向右放大，松开结束。按相对初始落点的总位移计算指数缩放，与帧率无关，竖向位移不改变缩放；0.25–64 倍限制，拖到极限再返回可恢复。
- 进入缩放模式不修改像素，不增加撤销记录；循环预览禁止落笔。保留空格／中键／右键临时平移和滚轮缩放，缩放拖拽期间不叠加滚轮。普通 Z 选工具，Ctrl+Z 保留撤销，文本输入不抢快捷键。
- 复用现有放大镜 SVG，七语言提示与关于摘要、中英文使用指南同步。实际数位板笔尖按下／拖动／抬起、鼠标缩放中心及光标待运行验证，主程序保持 1.3.7，本轮未生成 EXE。

- 拖拽缩放验证：cargo check --tests --locked --offline 通过（target/pixel-tile-pen-zoom-check.log）；新增方向、上下限与落点几何不变用例，并将 Z 纳入快捷键用例，仅编译未执行 Rust 测试。git diff --check、七语言摘要与翻译列数核对通过；实际数位板与界面仍待运行验证。

## 2026-11-19 循环预览独立平移

- 循环预览支持移动工具 V＋左键拖动，及空格＋左键／中键／右键临时平移；独立于绘制区视图偏移。平移不修改像素或新增撤销，平移开始结束已有笔触并清除预览笔迹连接，避免平移后跨位置连线。
- 显示原点同步用于平铺、网格、坐标命中、取色、带高度遮挡判断、笔刷指示与形状预览；可编辑预览继续支持原绘制操作。可见格搜索围绕平移后的视口重新计算，保留原数量上限，避免移出初始原点后整片空白。
- 独立预览仍只读，但可平移；停靠／分离共用预览偏移并请求重绘。偏移仅为会话视图状态，不写工程；原滚轮缩放保持。新增模拟拖动用例核对预览独立偏移及图像不变，待运行验证。版本 1.3.7，未生成 EXE。

- 循环预览平移验证：cargo check --tests --locked --offline 通过（target/pixel-tile-preview-pan-check.log），模拟拖动用例仅编译未执行；git diff --check 与七语言摘要完整性核对通过。实际平移后绘制、取色、形状及独立窗口仍待运行验证。

## 2026-11-19 像素 Tile 改进本地构建完成（未发布）

- 用户明确授权编译，事前确认主程序进程未运行、固定目标 EXE 独占访问通过；cargo build --release --locked --offline 成功，耗时 1 分 14 秒，仅既有 vendor 与 VideoSettings::configure 警告。
- 产物 target/release/unity_yaml_viewer.exe，文件／产品版本均 1.3.7，34011648 字节，SHA-256 c83c59a232615e8c427c5bb8b6866ab7564fd708c1a1f6bc3851710c76bb8fdd，完成时间 2026-11-19T16:54:30.0163000+08:00。旁存 .sha256，本轮未自动启动应用、未发布主程序或更新任何 Release。
- 包含此前默认移动 V、数位板缩放 Z、循环预览独立平移与绘制坐标同步、透明底色填充、图层眼睛／锁点击区域调整，以及 PS 安装包下载／校验／打开和定位。源输入快照 248 项在构建期间保存，构建后核对未变化；该快照不单独作为编译器来源证明。
- 沿用已通过的 cargo check --tests，不另行生成或运行测试程序；数位板操作、预览平移后绘制、图层按钮、PS 下载启动及目录定位均仍待用户实际运行验证。
- 证据 target/v1.3.7-tile-release-preflight.json、target/v1.3.7-tile-release-build.log、target/v1.3.7-tile-release-verification.json 和 target/v1.3.7-tile-build-inputs.json。

## 2026-11-19 新建图层矢量图标

- 图层标题旁新建按钮由字体加号改为带加号的折角纸张 SVG，复用通用矢量图标按钮，随主题着色并保留“添加图层”提示。新增、选中、撤销及图层数量／内存限制不变。
- 当前版本保持 1.3.7，本轮未重编 EXE；实际图标外观待运行验证。

- 新建图层图标验证：cargo check --locked --offline 通过（11.73 秒，target/pixel-tile-add-layer-icon-check.log），git diff --check 与七语言摘要完整性核对通过；未运行界面或生成 EXE。

## 2026-11-19 循环预览接入 Z 拖拽缩放

- 修正 Z 工具此前只在绘制区响应、循环预览不缩放的问题。循环预览内落笔／左键按下后以落点为中心，左拖缩小、右拖放大，松开结束；更新预览顶部数值，独立于绘制区缩放。停靠与独立只读预览均支持视图缩放，仍不将独立预览改为可绘制。
- 沿用循环预览 0.25–8 倍范围，按实际显示比例（包括最小 Tile 尺寸及带高度显示下限）计算落点偏移，避免低倍数或高 DPI 下缩放中心漂移。预览拖拽期间不叠加滚轮，平移优先，不修改像素或新增撤销。
- 主程序保持 1.3.7，实际数位板／鼠标缩放和顶部数值显示待运行验证；本轮未重编 EXE。

- 预览缩放检查：cargo check --tests --locked --offline 通过（target/pixel-tile-preview-zoom-check.log），七语言摘要完整性检查通过；实际界面待验证，未运行或生成测试 EXE。

## 2026-11-19 PS 下载折叠详情

- PS 插件区域增加默认折叠的“下载详情”，每次下载重新建立折叠状态，保留本次阶段日志及最终失败原因，可选中文本并复制详情。失败摘要仍在原位置显示，不再只能通过悬停查看具体原因。
- 日志记录准备、获取／校验附件信息、目录准备、连接安装包、写入、大小与 SHA-256 校验、保存版本记录及启动安装器阶段；记录固定请求地址、HTTP 状态、最终响应主机、限流剩余／重置与 Retry-After（响应存在时）、预期／实际大小和哈希、保存路径及底层网络错误链。下载前的元数据失败也有日志，界面显示当前准备阶段，不把尚未收到文件字节误判为无任务。
- 不增加自动联网或重试，不调整下载与安装授权方式；尚未定位用户本机失败根因，可能原因不能写为已确认。Release 显示标题与下载无关，代码按 ps-v<版本号> 标签查找，不读取 name。
- 七语言界面、关于摘要及中英文指南同步，主程序仍 1.3.7；真实失败原因展示与复制待运行验证，本轮未生成 EXE。

- 下载详情验证：cargo check --tests --locked --offline 通过（target/ps-plugin-download-details-check.log），git diff --check、七列翻译及七语言摘要完整性核对通过。未运行应用、未发起实际下载、未生成测试／主程序 EXE；本机失败根因待新构建运行后按详情确认。

## 2026-11-19 图层删除按钮与右键菜单

- 新建图层旁增加减号 SVG 按钮，删除当前选中图层；复用图标系统与“删除图层”七语言提示。锁定图层或仅剩一层时禁用，删除仍进入撤销历史并选中剩余有效图层。
- 图层名称取消通用 dnd_drag_source（其任意鼠标按钮都能触发拖拽），改为名称按钮自身处理点击／拖动；仅左键开始拖拽时设置排序载荷，且仅左键松开接受排序，右键保留名称上的删除／重命名菜单。不恢复覆盖整行的交互，眼睛／锁保持独立点击区。
- 主程序维持 1.3.7，本轮未生成 EXE。实际右键菜单、左键排序、删除按钮与撤销仍待运行验证。

- 图层菜单验证：cargo check --tests --locked --offline 通过（4.13 秒，target/pixel-tile-layer-menu-check.log）；git diff --check 与七语言摘要完整性核对通过。未运行测试 EXE／GUI，实际右键弹出和排序仍待用户实测。

## 2026-11-19 普通图层、最后一层删除与清空

- 不再自动创建 BaseLayer 及附带绘画层，新建只提供一个透明可编辑普通图层。导入当前图片建立默认锁定的普通图层；导入图片新增普通图层并默认锁定，解锁后可编辑／删除。旧工程图层名和内容保持，不将名为 BaseLayer 的历史层作为特殊层处理。
- 采用方案 1：删除最后一个已解锁图层后，同一操作内补一个透明、未锁定的普通图层，保持尺寸及格子排列；删除与自动补层整体参与撤销／重做。锁定层仍需先解锁。
- “清空当前格”改名“清空选中图层”，行为同步为清空选中层全部格子，不改变其他图层；为空、隐藏或锁定时禁用，保留明确提示及撤销。旧按钮只清当前层当前格，故空层或下方仍有图像时可能看不出变化。
- 多格导入扩展按用户要求暂缓：保留选格单张导入，每次新增默认锁定层；未支持批量导入自动排列及同层连续导入，不写成已实现。
- 新增普通层初始化、导入锁定／解锁、清空撤销及最后一层替换用例；既有合成与控件用例显式建立两层测试场景，不再依赖默认 BaseLayer。实际界面与操作待运行验证。保持 1.3.7，本轮未生成 EXE。

- 普通图层验证：cargo check --tests --locked --offline 通过（target/pixel-tile-ordinary-layers-check.log），新增与调整的 Rust 用例仅编译未执行；git diff --check、七列翻译和七语言摘要检查通过。未生成 EXE，实际清空、解锁删除及最后一层自动补层待运行验证。

## 2026-11-19 矩形／菱形／六边形模式

- 工程按钮下增加模式选择，替代原“菱形平铺”复选框；提供矩形、菱形、六边形，六边形下可选尖顶和平顶。带高度 Tile 保留菱形路径，与六边形互斥。切换模式保留原像素及图层，重置视图偏移，参与撤销；模式裁切只影响显示和导出，不删除隐藏角落的源像素。
- 六边形宽高为外接矩形，斜边由顶点自动计算，可独立调整宽高形成拉伸六边形。尖顶顶点在上下中点，四侧点位于高度1/4与3/4；平顶转置。尖顶高度须为4倍数，平顶宽度须为4倍数，另一边沿用偶数2–1024限制。切换不兼容尺寸明确提示而不修改已有画布；在六边形模式新建时对相应尺寸向上对齐4倍数。正六边形近似比例：尖顶宽/高=0.866，平顶宽/高=1.155，整数像素仅能近似。
- 两朝向共用蜂窝轴坐标与最近中心像素归属，绘制、橡皮、取色、直线／框画、周期回绕、透明底色填充、有限多格范围、平铺预览和 PNG 透明裁切使用同一归属。负坐标和边界不重复分配像素；尺寸满足条件时两轴周期位移为整数。预览保留已有移动、缩放和直接绘制。
- 工程格式升至4，保存六边形朝向并兼容读入格式1–3；旧工程无新增字段时按原矩形／菱形恢复。旧程序不支持格式4。软件版本仍为1.3.7；本轮未生成 EXE、未发布。
- 独立 JavaScript 几何模型核对两种朝向、三种尺寸、负坐标和两轴周期，共55296项周期检查通过；单格像素面积均为外接矩形3/4，像素局部坐标均在边界内。证据 target/pixel-tile-hex-geometry.json。新增 Rust 几何／多格填充导出撤销用例，仅编译未运行；实际 UI、笔触手感、多格排列和旧工程读写仍待运行验证。

- 六边形最终检查：cargo check --tests --locked --offline 通过（target/pixel-tile-hex-check.log）；新增 Rust 用例仅编译未执行。独立几何模型55296项检查、git diff --check、七列翻译及七语言摘要完整性通过；未生成 EXE，实际界面和工程往返仍待运行验证。

## 2026-11-19 工程素材库与固定 BaseLayer（替代此前取消 BaseLayer 的多格方案）

- 按用户新设计，多格模式保留专用 BaseLayer，固定最底部且不可删除、改名、解锁或排序，不直接绘画；名称右键菜单为“设置为空／导入素材”，只改变当前格基础素材，上方普通绘画层保持。删除最后一个普通绘画层会补一个透明普通层，BaseLayer 不计入可绘画层。单图的普通图层导入与解锁规则保留。旧工程已有锁定 BaseLayer 可识别为专用素材层，其他旧内容不删除。
- 素材库先随当前 .uytile 工程保存，非全局库。增加图片导入、缩略图网格、点击填入选中格、当前可见合成存为新素材；导出继续合成可见素材层与绘画层并按模式裁切。素材填入格子时复制内容，不随库条目移除而丢失。库支持最多64项、像素总量16 MiB，图片尺寸必须与单格一致，不自动缩放。
- 库区域支持外部本地图片拖拽，可多文件加入库而不自动分配格子，悬停高亮；仅库区域内接收文件并消费拖放事件，编辑弹窗绘制在主文件打开处理之前。尺寸不符、解码失败或超预算报告具体文件／原因，部分成功保留并显示数量。真实 Windows 拖入及主窗口路由仍待实测。
- 缩略图右键“移除素材库”，替代直接叉号；已填格子和绘画层保留，素材库增删及格子素材替换／清空进入工程撤销历史。BaseLayer 角色固定，不能通过右键删除或按钮删除。
- 工程格式升至5，内嵌库名称／像素并保存图层素材角色，兼容读取格式1–4；旧程序不能读取格式5。此方案取代上方“多格同层素材填入暂缓”及“取消 BaseLayer”的当前行为描述，原条目保留历史事实。批量自动排格、全局跨工程库仍未实现。
- 普通图层上绘制可跨格，素材库区域不改画笔状态；素材层可切换显隐。模式／导出沿用矩形、菱形和两种六边形。README、双语指南及七语言摘要同步；主程序仍1.3.7，本轮未生成 EXE。

- 素材库最终验证：cargo check --tests --locked --offline 通过（target/pixel-tile-material-library-check.log），新增素材赋值不改上层、清空恢复、BaseLayer不可删除及普通层补层用例仅编译未执行。七列翻译、七语言关于摘要与 git diff --check 通过。关于摘要同步归纳为六项，保留已知限制。保存前增加256 MiB序列化大小检查，超限不覆盖目标文件，避免生成无法重开的超大工程。真实 Windows 外部拖入、缩略图右键、保存重开仍待用户运行验证；未生成或运行 EXE。

## 2026-11-19 合并绘制与循环预览、双视图与定位

- 主界面由设置／绘制／循环预览三列改为设置＋统一绘制区，移除右侧重复绘制面板。顶部提供“有边界（Q）／无边界（W）”：前者显示设置的有限格子，后者在同一组中心格子周围重复，并可直接编辑周期对应像素。中心格子以黄色轮廓标出；普通多格统一编辑整组，不再显示“编辑整个循环单元”开关。
- 两种视图共享绘制区缩放、平移和工具，切换不重置视图或改变像素；无边界复用此前循环预览的遮挡／命中逻辑，中心原点改为设置循环单元的几何中心，覆盖矩形、菱形、两朝向六边形及带高度显示。无边界下编辑重复副本写回中心对应格，不依赖有限模式的边缘回绕开关；填充仍按有限循环单元执行。
- “无边界”后增加圆环十字矢量定位图标，快捷键 H；定位只重置主视图偏移，不改变缩放。Q／W／H 在文字输入时不触发，保留 Ctrl+Z 等组合键；切换视图或定位会结束已有笔触，避免跨位置连线。
- 保留可选独立只读预览窗口，拥有独立视图状态；主界面无边界绘制不会改动独立窗口的倍率和拖动状态。极小格子／低倍率保留原预览每方向约32格的绘制预算，不宣称真正无限绘制数量。双视图状态为会话视图，不写入工程。
- 新增 Q／W／H 只影响视图、回中保持倍率，以及各平面模式中心格几何对齐用例；仅编译检查，实际视图切换、带高度遮挡、外圈绘制和回中心仍待运行验证。版本保持1.3.7，本轮未生成 EXE。

- 合并视图最终验证：cargo check --tests --locked --offline 通过（target/pixel-tile-unified-canvas-check.log），Q／W／H视图状态及四种平面几何中心用例仅编译未执行；git diff --check、七语言摘要及七列翻译核对通过。未运行或生成EXE；真实视图切换、定位、数位板、重复副本绘制与独立窗口仍待用户实测。

## 2026-11-19 绘制区工具栏拖动与位置记忆

- 工具栏顶部增加双横线拖动区，仅左键拖动移动工具栏；工具按钮继续只切换工具，不将整条工具栏作为拖动区。工具栏拖动期间阻止画布落笔／平移穿透，兼容有边界与无边界视图。
- 位置保存为相对绘制区左上角的逻辑坐标，在用户结束拖动时写入应用配置目录 pixel_tile_toolbar.json；新开编辑器恢复最后保存位置，不改工程内容或撤销历史，文件写入失败显示提示。
- 每帧根据绘制区实际可见裁切范围和工具栏测量尺寸约束位置，窗口移动、缩放和 DPI／布局变化后自动回到可见范围；不是使用桌面绝对坐标。可用高度不足时工具按钮区域纵向滚动，顶部拖动区保留。
- 新增缩小窗口、不同绘制区原点、负值／NaN和极小区域的位置约束用例，仅编译检查；真实拖动、窗口缩放、高DPI与重开位置恢复仍待运行验证。版本保持1.3.7，本轮未生成EXE。

## 2026-11-19 设置折叠与统一 Slot 编号

- 画布尺寸／新建、模式与朝向、导入当前图片／另存PNG、带高度与地面尺寸、边缘回绕、独立预览、多格行列及快捷预设集中到“设置”，默认收起并可展开；保存／打开工程、Slot选择、素材库、图层和背景控件保留在外部。仅改变界面分组，不新增主程序全局设置项。
- 绘制区“网格”后增加默认关闭的“显示 Slot”，名称与 PS 插件一致；有／无边界及独立预览显示相同的逐行连续编号。左侧格子按钮改为1…N，3×3为1–9，当前格信息改为当前Slot编号；悬停按钮仍可查看行列，内部坐标／图像引用及工程数据保持不变。
- 画面编号使用半透明底，不写图像、PNG或工程像素；画面格子过小时省略标记避免重叠，显示开关是会话视图状态。多格行列改变后按当前行列重新编号，重复副本显示所属中心Slot号。
- 主程序保持1.3.7，七语言提示、关于摘要及中英文指南同步；实际折叠布局、Slot对应、高DPI和工具栏拖动／位置恢复待运行验证，本轮未生成EXE。

- 工具栏／设置／Slot最终验证：cargo check --tests --locked --offline 分别通过（target/pixel-tile-floating-toolbar-check.log、target/pixel-tile-settings-group-check.log、target/pixel-tile-slot-labels-check.log）；工具栏范围用例仅编译未执行。git diff --check、七列翻译及七语言摘要检查通过；未生成EXE，实际工具栏拖动、折叠和编号显示待用户运行验证。

## 2026-11-19 绘制区顶部 Tab 与缩放位置

- 有边界／无边界改用与主题切换共用的紧凑连体Tab组件，保留蓝色选中态、浅深主题适配和Q／W切换；原视图切换逻辑不变。
- 缩放数值移至“适应画布”按钮之后、撤销之前；定位、网格、显示Slot及其功能不变。
- 仅UI布局及组件复用，主程序仍1.3.7；实际显示待运行验证，本轮未生成EXE。

## 2026-11-19 画面 Slot 选中高亮

- 修正左侧Slot选择后画面编号无区别的问题：当前Slot编号徽标采用主题选中底色／文字色、加粗描边和略大字号，普通编号保持半透明黑底白字。深浅主题均读取主题配色。
- 有边界、无边界及独立预览使用相同逻辑；无边界中属于同一Slot的重复副本同步高亮，负行列用周期取模对应，编号及选择数据不变。仅显示叠加，不修改素材、像素、撤销及导出。
- 原显示Slot开关与低倍率省略规则保留，1.3.7不变；本轮未生成EXE，实际深浅主题及连续切换待运行验证。

- 顶栏／Slot高亮核验：cargo check --locked --offline 通过（target/pixel-tile-header-tabs-check.log、target/pixel-tile-slot-highlight-check.log）；git diff --check与七语言摘要完整性核对通过。未运行GUI或生成EXE，主题Tab、缩放顺序和Slot高亮待新构建实测。

## 2026-11-19 单格／多格统一保留 BaseLayer

- 按用户最新决定，替代此前“单格不保留BaseLayer”的分支：单Tile、新建空白、多Tile切换回单Tile都保留唯一固定BaseLayer；素材库与设置为空／导入素材在单格也可用，专用层仍不可删除、解锁、改名或排序。
- 单格图片导入也改为加入工程素材库并填入当前格基础层；“导入当前图片”重建画布时将源图放入BaseLayer，上方保留一个透明、可编辑普通绘画层，新建空白则BaseLayer与绘画层都透明。导入源图自动加入工程素材库，保留尺寸／容量限制。
- 旧工程有固定素材层时复用，不重复创建；无BaseLayer时按现有层数和像素预算补充透明素材层，不覆盖旧图层内容。极限预算不足时沿用明确错误提示，不静默删除或转换普通图层。相关初始化、模式往返、源图／空白重建用例仅编译未运行。
- 主程序维持1.3.7，本轮未生成EXE；单格库操作、模式切换、源图显示、撤销与旧工程迁移仍待运行验证。

## 2026-11-19 素材库原生拖放坐标、连通填充及简化加号

- 源码确认素材库此前复用主窗口拖放位置，原生Tile子窗口可能使用错误客户区坐标，普通指针事件在OS拖放时也可能中断。现按当前原生子视口的客户区桌面边界及实际pixels_per_point，把系统光标物理坐标转换到该窗口局部；根视口保持原HWND逻辑。负屏幕坐标、高DPI及右下半开边界纳入检查。Windows拖放不再回退到可能过期的普通指针位置。
- 库区域下方直接显示加入数量和逐文件失败原因；目标未命中时提示拖入素材库边框内。已有尺寸／预算／格式限制不放宽，成功接收仍消费本窗口的拖放事件。新建、切换工程和主动导入清除旧状态，实际Explorer多文件拖入仍待运行验证。
- G填充改为对当前层连通的相同RGBA区域替换，包括触及格子边界的已绘制颜色，不覆盖断开的同色部分；透明Alpha=0继续忽略隐藏RGB并填充连通空白。统一以有限格子范围截断，不再要求闭合。提示仅显示“填充(G)”，不附加行为说明。
- 新增图层SVG简化为纯加号，与减号使用相同笔宽、圆端点和长度；功能／提示不变。主程序保持1.3.7，本轮未生成EXE。

- 本轮最终验证：cargo check --tests --locked --offline 通过（target/pixel-tile-unified-base-layer-check.log、target/pixel-tile-drop-fill-check.log），新增单／多格BaseLayer、源图初始化、原生子窗口拖放坐标和边界连通同色填充用例仅编译未执行。git diff --check、七列翻译及七语言摘要核对通过；未生成EXE。真实拖入、填充和单格BaseLayer仍待新构建运行验证。

## 2026-11-19 单格精简与侧栏标题折叠

- 多Tile预设在2×2之前补充1×1，保留2×2／3×3／4×4。实际循环只有一格时隐藏左侧Slot按钮与当前Slot提示，绘制区保留网格，不显示“显示Slot”开关，也不绘制Slot徽标；单Tile同样省略。1×N／N×1等多格仍显示编号。隐藏不影响格子选择和素材归属。
- 返回多格时恢复原显示Slot偏好；1×1仍保留BaseLayer和素材库，切换不删除图像。
- 设置、工程素材库及图层统一使用Heading标题字号并加粗。设置保留默认收起；素材库使用可折叠标题、默认展开，收起时隐藏库内按钮、缩略图、拖入区、结果和说明，不改变已填素材及导出。收起时不能向库内拖入文件。
- 图层标题行最小高度与28逻辑点加减按钮一致，沿原水平居中布局排列。主程序保持1.3.7，本轮未生成EXE，实际标题、折叠与1×1往返仍待运行验证。

- 单格／标题核验：cargo check --locked --offline 通过（target/pixel-tile-single-slot-settings-check.log），git diff --check与七语言摘要完整性核对通过；实际标题对齐、素材库折叠和单格Slot隐藏待运行验证，未生成EXE。

## 2026-11-19 绘制区顶部垂直居中修正

- 顶栏不再用交互默认高度启动、被后续24点Tab和28点定位按钮逐步撑高；改为预先分配不小于主题Heading文字高度的24点行，整行使用垂直居中布局，保留自动换行。
- 定位按钮改为与主题Tab相同的24×24尺寸，图标保持14点；按钮、数值框等仅在该行统一交互高度，不修改全局样式或其他工具栏。缩放仍在适应画布后，Q／W／H功能不变。
- 主程序仍1.3.7，本轮未生成EXE；实际顶栏、多语言及高DPI对齐待运行验证。

- 顶栏对齐检查：cargo check --locked --offline 通过（target/pixel-tile-header-alignment-check.log），git diff --check及七语言摘要完整性核对通过；未生成EXE或运行界面，实际垂直对齐待验证。

## 2026-11-19 安装器版本比较与同版本覆盖（发布后源码调整，未重建）

- 安装器读取已部署版本并进行语义版本比较：未部署显示安装、旧版显示更新、同版本显示覆盖安装；同版本明确提示重新部署并校验，用户点击后直接执行覆盖，不额外确认。读取失败／版本无效禁用安装并提示原因，较新部署禁用旧安装器覆盖；底层安装执行前再次检查，防止状态刷新后发生误降级。
- 保留Photoshop进程保护、暂存／切换／回滚、额外文件保留及SHA-256校验，不因同版本绕过原保护。卸载确认文件数改为按当前内嵌清单显示。源码与插件仍0.1.0，未重编安装器、未修改公开附件或发布状态；已发布安装器尚无本次按钮比较提示。
- 新增未安装／同版覆盖／较旧更新／较新阻止／无效版本及阻止较新部署写入用例；既有同版重部署及保留额外文件用例继续适用。仅编译检查，实际按钮与安装行为待新版安装器验证。

## 2026-11-19 用户验证：主程序下载并启动PS安装器

- 用户明确反馈“已测试主程序能成功下载并运行”。主程序手动查询后下载安装包、完成现有校验并启动安装器的用户链路实测通过。此结论仅覆盖下载和运行安装器，不代表新版本比较界面已验证或PS插件全部功能通过。

- 安装器版本比较核验：cargo check --tests --locked --offline --manifest-path plugins/photoshop-isometric-tile/installer/Cargo.toml 通过（target/ps-installer-version-action-check.log），新增Rust用例仅编译未运行。git diff --check和七语言摘要完整性检查通过，未生成EXE。


## 2026-11-23 绘Tile 本地验证构建完成（未发布）

- 经用户明确授权，编译前主程序进程与固定 EXE 独占访问检查通过；cargo build --release --locked --offline 成功，耗时 1分12秒。
- 产物 target/release/unity_yaml_viewer.exe，文件版本 1.3.7，产品版本 1.3.7，34083840 字节，SHA-256 8cd10c623e92d2c40b31bec9ed771df99ac429799504aa71e716fb0250cc59c9；本地 .sha256 已同步。
- 包含硬边圆形铅笔、铅笔／柔边画笔 Tab、共用 B 与对应 E 橡皮、工具图标及绘Tile入口更名。压感、硬度／流量／间距调节尚未实现，带高度模式仍为单像素限制。
- 未自动启动、未发布；实际界面与绘制行为仍待用户验证。构建日志 target/tile-painter-release-build.log，产物核验 target/tile-painter-release-verification.json。


## 2026-11-23 绘Tile 与图片预览调整本地构建（未发布）

- 用户明确授权，构建前主程序进程与固定 EXE 独占访问检查通过；cargo build --release --locked --offline 成功。
- 产物 target/release/unity_yaml_viewer.exe；文件／产品版本 1.3.7／1.3.7，34187264 字节，SHA-256 30c0ba991db28145cbfab9ab4d51efb9c0a1907b72c88d2b309cef743adb8d9e。本地 .sha256 已同步。
- 包含图片预览共用缩放模式／采样／通道／应用Alpha、默认适应窗口仅重启初始化、绘Tile单行工具与单一尺寸预览、不透明度文案、半透明亮边显示修正、未锁图标灰色、清空图层按钮归位、素材导入入口合并、可用加减图标提亮加粗。
- 未自动启动或发布；实际跨图预览、重启初始化、绘制效果、界面布局与各主题按钮仍待用户运行验证。画笔压感、独立硬度／流量／间距仍未实现。
- 日志 target/tile-refinements-release-build.log，核验 target/tile-refinements-release-verification.json。


## 2026-11-23 画笔样式与取色修正本地构建（未发布）

- 用户授权，构建前主程序进程及固定 EXE 独占访问检查通过；cargo build --release --locked --offline 成功。
- 产物 target/release/unity_yaml_viewer.exe；文件／产品版本 1.3.7／1.3.7，34056192 字节，SHA-256 53517d960c80f89b316c7356bdd2329fda14fb898e41fbeadcdc9d2ac4fc2373。本地 .sha256 同步。
- 包含柔边／硬边圆及硬度、七种画笔混合模式（大小数值框后）、工程参数保存、无边界合成取色、有边界有限范围取色、吸管光标、绘制颜色／预览背景色独立窗口置顶及点击唤回。
- 未自动启动或发布。实际取色边界、吸管热点、各模式／硬度、工程读写及调色窗口层级待用户运行验证；流量、压感与其他 PS 模式未实现。
- 日志 target/tile-brush-picker-release-build.log，核验 target/tile-brush-picker-release-verification.json。


## 2026-11-23 选区／压感与素材库本地构建（未发布）

- 用户授权，构建前主程序进程及固定 EXE 独占访问检查通过；cargo build --release --locked --offline 成功。
- 产物 target/release/unity_yaml_viewer.exe；文件／产品版本 1.3.7／1.3.7，34345984 字节，SHA-256 ea735efd061643ec07a741280242a823b7877f5bb5642da93ac355c27758e6f9。本地 .sha256 同步。
- 包含样式箭头／硬度滑条修正、百分比缩放、画笔衰减与抗锯齿／单笔覆盖、Windows Ink 压力大小／不透明度、素材缩略图等比居中与5至1列大小滑条、BaseLayer分范围复制／普通图层复制及Ctrl+J、四模式选区及M记忆、选区增减／移动／Ctrl剪切移动与复制裁切、工具组再次点击展开、手柄右键横竖排列及菜单边缘换侧。选取工具紧随移动工具。
- 未自动启动或发布。界面、选区编辑／右键／复制／撤销、菜单边缘布局、软硬笔触与Wacom实机压力仍待运行验证；单元用例此前仅编译未运行。流量、WinTab专用驱动、压感曲线编辑、选区羽化／旋转缩放及系统剪贴板未实现。
- 日志 target/tile-selection-pressure-release-build.log，核验 target/tile-selection-pressure-release-verification.json。


## 2026-11-23 用户指定绘制参考：PhotoCraft

- 用户指定 https://github.com/storytold/photocraft 作为后续绘制参考。已在线核对README：项目自称纯Rust的Photoshop clean-room reimplementation（净室重实现），不据此称为Adobe源码逆向。仓库workspace标注MIT OR Apache-2.0；本轮只读参考，未复制其源码或添加依赖。
- 已读 crates/paint/src/lib.rs、render.rs、dynamics.rs：独立笔画缓冲、笔尖间距与动态输入、压力插值、流量逐落点累积但受笔画不透明度上限限制，再与笔前像素合成；可参考以改进当前最大覆盖近似。流量仍按用户约定最后接入，不能据阅读标记已实现。
- 已读 crates/tablet/src/lib.rs：Windows Ink补充笔状态，以及WinTab后备、倾斜／旋转／笔尾信息；当前项目Windows Ink压力大小已用户验证，不因参考而替换现有输入链路。
- 已读 crates/compose/src/lib.rs 与 crates/ops/src/lib.rs：显示RGB合成参考与CPU/GPU对照、写时复制像素块／事务快照历史；用于后续颜色／撤销行为对照，不保证其全部功能已独立验证。
- 来源：https://raw.githubusercontent.com/storytold/photocraft/main/crates/paint/src/render.rs 、https://raw.githubusercontent.com/storytold/photocraft/main/crates/paint/src/dynamics.rs 、https://raw.githubusercontent.com/storytold/photocraft/main/crates/tablet/src/lib.rs 、https://raw.githubusercontent.com/storytold/photocraft/main/crates/compose/src/lib.rs 、https://raw.githubusercontent.com/storytold/photocraft/main/crates/ops/src/lib.rs 。链接随main变化，正式采纳实现前应记录当时提交并按实际文件保留许可归属。


## 2026-11-23 PhotoCraft参考范围与Tile流量实现

- 用户明确只优化Tile绘制体验，完整编辑需求直接使用PhotoCraft，不重复造完整编辑器。本轮独立实现距离落点／流量缓冲与压力流量，未复制外部源码、未加依赖。以笔画前快照合成，区分流量与整笔不透明度；旧最大覆盖近似替换。
- 仅流量／间距／压感流量及当前Tile交互；不扩展完整笔刷、滤镜或PSD编辑体系。工程可选参数保持旧文件兼容，版本1.3.7，未重建EXE；检查证据 target/tile-brush-flow-check.log，Rust用例仅编译，实机待验证。


## 2026-11-23 工程预览／子组／流量预设本地构建（未发布）

- 用户明确授权，构建前主程序进程及固定 EXE 独占访问检查通过；cargo build --release --locked --offline 成功。
- 产物 target/release/unity_yaml_viewer.exe；文件／产品版本 1.3.7／1.3.7，34558464 字节，SHA-256 57fed713e90e9b6444db4f38ec2d2411af4120c809d5d110478a5b809c3d3a33。本地 .sha256 已同步。
- 包含工具组菜单输入锁重入修正、工程标签后台预览与布局形状信息、高度Tile只读限制、子组边缘抬笔联动、Delete保护BaseLayer与Ctrl+Shift+J剪切新层、压感抬笔状态提示、Tile画笔距离采样／亚像素／流量／间距／压力流量，以及8种预设圆图标与笔触列表双向联动。
- 未自动启动、未发布。实际菜单、预览刷新、子组与选区组合、图层快捷键、流量手感、预设联动及旧工程读写待用户验证；Rust用例此前仅编译未运行。Wacom压力大小既有用户验证不代表本轮所有流量压感行为通过。
- 日志 target/tile-flow-presets-release-build.log，核验 target/tile-flow-presets-release-verification.json。

## 2026-11-23 Tile图层组／蒙版链接适配（未构建）

当前1.3.7源码新增layer_groups.rs和layer_properties.rs，实现层级组与基础图层外观；多选Ctrl／Shift、图层间链接、独立的蒙版内容链接、V移动和Tile回绕。schema 7保存，旧1–6兼容读取。详细范围与限制见当前版本记录；未生成新的EXE。

参考：https://github.com/storytold/photocraft/blob/main/crates/doc/src/lib.rs （LayerMask.linked、Layer.link_group、Group）；https://github.com/storytold/photocraft/blob/main/crates/compose/src/composite.rs （composite_layer_plain的穿透／隔离及预乘覆盖插值）。为现有Tile模型独立适配，无源码复制。公开API目录请求曾网络超时，后通过raw源码核对模型。

检查：cargo check --tests --locked --offline通过；新增测试仅编译未运行，界面及设备交互待验证。

## 2026-11-23 图层组与蒙版链接本地构建（未发布）

- 用户明确授权编译；构建前未发现unity_yaml_viewer进程，固定target/release/unity_yaml_viewer.exe独占访问通过。
- cargo build --release --locked --offline成功，日志target/tile-groups-release-build.log；保留依赖及media_trim既有警告。
- EXE文件／产品版本1.3.7／1.3.7，34565632字节，SHA-256 110a7372641a16cb09c8a13eafab719aee15c79af8bfe7d030e26977966167f8；本地unity_yaml_viewer.exe.sha256已更新。
- 本次包含图层外观、组容器与穿透合成、多选链接、蒙版内容独立移动及此前选区轮廓／菜单调整。未自动启动、未发布；新增测试仅编译检查，实际交互、旧工程读写与导出效果仍待用户验证。

## 2026-11-23 图层面板图标化（源码，未重建）

按用户PS截图合并图层首行操作，新增图层使用方框加号、删除使用垃圾桶，锁定改图标；不透明度／填充保留直接输入和水平DragValue，不提供滑条下拉。组文字行移入文件夹图标菜单，清空操作保留图层右键菜单。cargo check --tests --locked --offline通过；未重建EXE，界面待实测，版本1.3.7。

## 2026-11-23 蒙版缩略图右键（源码，未构建）

右键蒙版缩略图提供启用、删除、应用、选区替换／加／减／交叉、反相及内容链接。灰度转硬选区以128为阈值；组及调整层禁用应用。cargo check --tests --locked --offline通过，新增用例仅编译，未生成EXE，界面待验证。

## 2026-11-23 锁定图标联动（源码）

绘制锁清除并禁用透明度锁；父组绘制锁也禁用成员透明度锁操作。cargo check --tests --locked --offline通过，未重建EXE，版本1.3.7，界面待验证。

## 2026-11-23 移动光标层级（源码）

移动三角光标改用独立Tooltip绘制层，避免画布及图层遮挡；未重建EXE，待实际界面验证。

## 2026-11-23 工具上下文选项栏（源码）

第二行按移动、选区、吸管、缩放、笔刷／擦子、形状及填充切换，隐藏无效参数。未扩展自动选层／对齐／变换。cargo check --tests --locked --offline通过，未重建EXE，界面待验证。

## 2026-11-23 放弃修改恢复工程预览（源码）

显式discard_requested事件使ProjectPreview重新异步加载保存文件，替换接收通道，防止空默认文档和过期渲染覆盖。新增回归用例仅编译，未运行；未生成EXE，版本1.3.7。

## 2026-11-23 工程预览静默限频（源码）

移除已有预览的后台更新转圈，保留首次加载状态。任务启动最小间隔1秒、变化稳定250ms、抬笔后取快照，无并发队列；纹理复用。cargo check --tests --locked --offline通过，未重建EXE，实际卡顿改善待验证。

## 2026-11-23 绘Tile背景Tab（源码）

背景仅棋盘格／自定义，颜色控件同排，无灰色；状态沿用本工程独立字段，不与全局背景共用。cargo check --tests --locked --offline通过，未重建EXE，界面待验证。

## 2026-11-23 擦子图标清空图层（源码）

图层操作栏复用Eraser图标调用clear_selected_layer，保留原权限与撤销；蒙版目标下禁用以区分图层清空。cargo check --tests --locked --offline通过，未生成EXE。

## 2026-11-23 图层面板与预览调整本地构建（未发布）

- 用户明确授权，构建前未发现unity_yaml_viewer运行，固定EXE独占访问通过。cargo build --release --locked --offline成功，日志target/tile-ui-refinements-release-build.log，保留依赖及media_trim既有警告。
- 产物target/release/unity_yaml_viewer.exe，文件／产品版本1.3.7／1.3.7，34902016字节，SHA-256 47f47bc19032465732db28b88e0c22d5485bbeb0f895ebec969c1df2b6a46933；本地.sha256已更新。
- 包含图层操作与锁定图标、蒙版右键、绘制锁与透明度锁联动、三角光标顶层、上下文工具栏、放弃修改恢复工程预览、静默限频刷新、独立背景Tab及擦子图标清空图层。
- 未自动启动、未发布；实际交互与流畅度待用户验证，新增回归用例目前仅通过编译检查。应用版本保持1.3.7。

## 2026-11-23 图标清晰度（源码）

移动／画笔／擦子／搜索／新增／删除采用原生像素对齐绘制，面板统一正方形16px，垃圾桶简化重画，透明度锁改实心棋盘格。未重建EXE，不同DPI实际清晰度待验证。

## 2026-11-23 直接添加蒙版（源码）

顶部蒙版按钮单击添加白色链接蒙版并切到蒙版编辑；已有时禁用，不再开菜单，管理统一缩略图右键。cargo check --tests --locked --offline通过，未重建EXE。

## 2026-11-23 清理孤立图层链接（源码）

删除单层／多选／组、解散组及工程加载时清理单成员link_id；删除原快照支持撤销恢复链接。新增回归用例仅编译，cargo check --tests --locked --offline通过，未重建EXE。

## 2026-11-23 锁图标像素对齐（源码）

Lock／Unlock统一原生矢量，图层行与锁定栏复用；灰色与选中状态保持，未重建EXE，实际清晰度待验证。

## 2026-11-23 锁定对象眼睛开关（源码）

移除自身／祖先锁定对显示切换的限制，保留撤销和其他编辑权限；未重建EXE，界面待验证。

## 2026-11-23 移动自动选择与Tab（源码）

增加默认关闭的自动选择，图层／组改相邻Tab；启用时按可见像素和蒙版命中，关闭时只移动当前对象。组取最外层，保留多选／链接移动。新增用例仅编译，cargo check --tests --locked --offline通过，未重建EXE。

## 2026-11-23 曲线／剪贴／图层目标／工具栏／打开保护（源码，未构建）

新增curve_editor.rs：RGB和通道三次贝塞尔锚点／手柄、增删点、平滑、LUT；旧五点保持读取与节点转换，新存schema 8，应用1.3.7。新增同父级Alt间隙剪贴与右键切换、连续剪贴调整合成，调整图标与内容／蒙版互斥高亮。浮动工具栏方向独立缓存、取消滚动默认宽度并收缩。打开工程有未保存内容时暂存路径并弹确认，取消不替换。

检查日志target/tile-curves-clipping-ui-check.log、target/tile-project-open-guard-check.log及target/tile-toolbar-orientation-check.log；cargo check --tests --locked --offline通过，用例仅编译未运行，未生成EXE。限制：组剪贴隔离、调整层不能作剪贴基底，无PS全功能色彩／直方图兼容。

## 2026-11-23 组拖放／行对齐／新层位置（源码）

组仅文件夹图标，开闭两态；眼睛最前固定、箭头统一列。组中部拖入、边缘排序与跨父级、根区域移出，多选根对象保留像素与索引映射，拒绝循环及受保护对象。组选中时新增层在孩子顶部并展开。新增用例仅编译；未重建EXE，实际拖放待验证。

## 2026-11-23 外侧软硬笔尖预览（源码）

外侧图标复用round_tip_coverage生成的缓存纹理，跟随硬度，尺寸仍在固定框内变化；铅笔预览不变。未重建EXE，实际显示待验证。

## 2026-11-23 组右键文字（源码）

复制／删除按组显示，组隐藏Ctrl+Shift+J剪切新层。未重建EXE，菜单待验证。

## 2026-11-23 曲线与图层组交互本地构建（未发布）

- 用户明确授权编译；构建前无unity_yaml_viewer进程，固定EXE独占访问检查通过。cargo build --release --locked --offline成功，日志target/tile-layers-curves-release-build.log。
- 产物target/release/unity_yaml_viewer.exe，文件／产品版本1.3.7／1.3.7，34876416字节，SHA-256 e9b7d08834355d7d456bd2cca728abd5b06e7c361fd01d4c29cd9cfd6f520099；本地.sha256已更新。
- 包含图标清晰度、蒙版直接添加、孤立链接清理、锁定眼睛开关、自动选择Tab、贝塞尔曲线和schema 8、Alt剪贴、调整图标与目标高亮、工具栏方向尺寸、打开未保存工程保护、组拖入拖出与新层顶部插入、软硬笔尖同步及组右键文字。
- 构建保留依赖警告，以及identity_curves旧曲线测试辅助未在release使用、media_trim configure未使用警告。未自动启动、未发布；新增用例此前仅编译未运行，实际界面、曲线手柄、连续剪贴与拖放待用户验证。

## 2026-11-23 矩形填充／清空删除确认／fx（源码）

矩形新增内部填充，正常Alpha与回绕去重、选区和锁定约束，4Mi工作框；填充时隐藏笔尖参数。清空／删除图层与组各UI入口统一确认，取消不改动、确认可撤销。启用样式行显示fx并预留宽度。cargo check --tests --locked --offline通过，用例仅编译，未生成EXE，界面待验证。

## 2026-11-23 图层行空隙收紧（源码）

普通层移除空箭头占位，组箭头10、文件夹区域28、层级步进6、间距2，眼睛保持最前固定。未重建EXE，布局待验证。

## 2026-11-23 多边形选区实时首段（源码）

首点即开放预览，起点圆圈与8物理像素吸附闭合，按用户确认不改套索。cargo check --tests --locked --offline通过，新增用例仅编译，未重建EXE。

## 2026-11-23 工具选项固定高度（源码）

固定预留工具选项行，子Ui控件垂直居中；画布分配不再依赖各工具控件高度。未重建EXE，不同字号与切换待验证。

## 2026-11-23 缩放比例下拉（源码）

缩放工具显示self.zoom，改为25–6400%常用预设下拉，与顶栏和鼠标拖拽同步；切预设按比例调整pan保留中心。未重建EXE，交互待验证。

## 2026-11-23 选区填色（源码）

选区栏共享颜色／不透明度和填充按钮；Alt+Enter全绘制工具生效，按选区正常Alpha合成，保留选区与单步撤销，尊重锁定。新增用例仅编译；未重建EXE。

## 2026-11-24 调整与fx参数框（源码）

调整层行末三角、样式行fx切换独立参数框，点击选择对象和内容目标，再点／切层收起；移除侧栏常驻参数以避免列表跳动。复用现有编辑与撤销，锁定只读。新增用例仅编译，未重建EXE，交互待验证。

## 2026-11-24 亮度／对比度滑条（源码）

按参考图标签+数值、下方滑条，亮度-150～150，对比度用户确认-50～100；旧超范围值不在打开界面时截断。cargo check --tests --locked --offline通过，未重建EXE。

## 2026-11-24 色阶／HSL控件（源码）

新增levels_editor.rs，输入RGB直方图及黑／Gamma／白多滑块、输出渐变双滑块；输入上下文按组／剪贴计算并缓存至下次展开。HSL增加彩色滑条。输出色阶进入schema 9，旧值默认0／255，应用1.3.7。新增用例仅编译，未生成EXE，实际滑块待验证。

## 2026-11-24 填充与调整控件本地构建（未发布）

- 用户明确授权；构建前无unity_yaml_viewer运行，固定EXE独占访问通过。cargo build --release --locked --offline成功，日志target/tile-adjustments-ui-release-build.log。
- 产物target/release/unity_yaml_viewer.exe，文件／产品版本1.3.7／1.3.7，34926080字节，SHA-256 7f7b3c70fdc61ddd948fec584c56f51a0fd5a0b24e04451e196f9dfa8756b4a2；本地.sha256已更新。
- 包含矩形填充、清空／删除确认、fx标记、图层间隔、多边形预览、统一工具栏高度、缩放预设同步、Alt+Enter选区填色、调整／fx展开框、亮度／对比度滑条、色阶直方图与输出色阶及HSL彩色滑条；工程新存schema 9，应用版本仍1.3.7。
- 仅本地构建，未自动启动、未发布；新增用例此前仅编译未运行，界面、快捷键和颜色结果待用户验证。保留依赖及未使用辅助函数警告。

## 2026-11-24 参数框收缩（源码）

去重复调整标题／正文标签，内容宽260，Window自动尺寸+内部自动收缩滚动；独立紧凑窗口缓存。未重建EXE，实际高度和位置待验证。

## 2026-11-24 统一参数框宽度（源码）

统一DETAIL_WIDTH=240，与曲线绘图区相同；曲线提示显式换行，不撑宽窗口，保留自动高度。未重建EXE，界面待验证。

## 2026-11-24 调整层右键剪切项（源码）

调整层同组一样隐藏Ctrl+Shift+J通过剪切的新层，仅普通像素层显示；执行端已有保护。未重建EXE。

## 2026-11-24 继承隐藏的眼睛灰显（源码）

眼睛高亮取visible&&ancestors_visible，未有效显示的Eye／EyeOff灰色；不改自身visible标记、不禁用开关。未重建EXE，主题与嵌套待验证。

## 2026-11-24 继承父组锁图标（源码）

父组锁行为保持，仅子对象显示灰色闭锁、不高亮，顶部继承锁不高亮；自身锁标记不变。未重建EXE，主题显示待验证。

## 2026-11-24 继承锁BaseLayer禁用样式（源码）

继承锁行内按钮直接复用BaseLayer相同helper与禁用状态，顶部继承锁也保留锁定但禁用。自有locked不变，眼睛独立。未重建EXE，颜色待验证。

## 2026-11-24 参数框与继承状态本地构建（未发布）

- 用户明确授权；构建前无unity_yaml_viewer进程，固定EXE独占访问通过。cargo build --release --locked --offline成功，日志target/tile-panels-lock-state-release-build.log。
- EXE文件／产品版本1.3.7／1.3.7，34912768字节，SHA-256 756ee6ec88e91a0ec17c34324a06e83d968569f72d681a0dc44468cbd9a889c9；target/release/unity_yaml_viewer.exe.sha256已更新。
- 包含参数框自动收缩、标题简化、统一240曲线宽度、调整层隐藏剪切菜单、父组隐藏时子对象眼睛灰显、继承锁复用BaseLayer禁用样式；子对象自身状态保留，眼睛独立。
- 未自动启动、未发布；实际参数框宽高、菜单及组状态仍待用户验证，应用版本保持1.3.7。

## 2026-11-24 停用蒙版斜线（源码）

mask_enabled=false时缩略图加红色斜线，启用即移除，不改数据或合成。未重建EXE。

- 2026-11-24：FX统一开关面板及样式复制／粘贴／清除菜单完成；检查通过见 target/tile-fx-context-check.log。包含此前停用蒙版红线的修改均尚未重建 EXE，待用户授权及界面验证。

## 2026-11-24 绘 Tile 八种图层样式

- 主程序 1.3.7 的 fx 现按效果分页编辑，补齐内阴影、内外发光、渐变叠加及斜面和浮雕，并扩展描边、投影、颜色叠加。参考 PhotoCraft 提交 `b84c777860324526e8da83690331a911e5c57931`，源码路径、Tile 适配范围与限制见当前版本记录。
- 填充为 0% 时保留样式，图层不透明度统一控制整体。工程格式 10 写入参数及工程全局光，兼容旧格式。静态检查见 `target/tile-fx-photocraft-check.log`。尚未构建新 EXE，界面及像素回归用例待运行。

## 2026-11-24 Tile 文字水印、自由变换和多项 fx

- 主程序源码保持 1.3.7。矩形文字层可通过 T 添加，行末箭头展开字符／段落属性，系统字体按需读取，样张后台缓存，手动刷新识别新安装字体。移动和选区增加 Ctrl+T。fx 使用独立置顶窗口，五类效果支持多项。工程格式、适用对象和限制见当前版本记录。
- 编译检查日志 `target/tile-text-fx-check.log`。未重建 EXE，交互、实际字体安装刷新和导出仍待实机核验。

## 2026-11-24 Image / Tile 和 PSD

- 普通图片与 PSD 共用“编辑图像”。Image 和 Tile 有独立工作状态，工程文件固定 Tile。Image 可原位保存或另存六种格式。支持的 8 位 RGB PSD 可保留像素层、组及蒙版。原生复杂结构保留源文件，仅允许将兼容合成图另存。
- 核验入口和兼容范围见当前版本记录。测试目标与主程序的编译检查日志为 `target/image-tile-psd-check.log` 和 `target/image-tile-psd-app-check.log`。未生成测试程序或新 EXE，Photoshop 文件往返与窗口实机交互待验证。

## 2026-11-24 单图拆分与图层拖放

- 主程序 1.3.7 的 Tile 设置使用“拆分 Tile / 多 Tile”。1×1 保持单图，应用拆分可生成互相独立的矩形或菱形格子。切换预览和 Slot 不标记修改。Image/Tile 标题随当前页切换，支持外部图片拖入普通图层。
- 逐像素核对 432 组几何组合。常规及测试目标的检查日志见 `target/tile-split-check.log` 与 `target/tile-split-check-tests.log`。新 EXE、Rust 测试程序和窗口实测均未执行。

## 2026-11-24 当前格与整图导出

- 当前格导入与 PNG 保存位于格子选择下方。多格额外提供逐格和合并 PNG 导出。合并图使用矩形、菱形或六边形的原始像素排列与透明度。检查日志见 `target/tile-merged-png-check-tests.log` 与 `target/tile-merged-png-check.log`。版本仍为 1.3.7，导出对话框和真实窗口操作待验证。
- 2026-11-24 经用户授权编译。主程序进程及固定 EXE 独占访问检查通过后，`cargo build --release --locked --offline` 成功，耗时 1 分 29 秒。产物 `target/release/unity_yaml_viewer.exe` 的文件版本和产品版本均为 1.3.7，大小 35,784,704 字节，SHA-256 为 `58e14bce1984bb52a0257faae89ced4ade8649e143019944290087551b0ec3e6`。相邻校验文件已更新，构建日志为 `target/tile-image-split-export-release-build.log`。窗口和 PNG 导出待实机验证。

## 2026-11-24 Image 尺寸调整和背景色输出

- 主程序源码 1.3.7 增加 Image 画布裁扩和整图重采样，可切换百分比／像素并选择四种插值。Alpha 开关控制普通图片的透明或背景色输出，分层和合成 PSD 始终保留透明度。
- 静态编译检查日志为 `target/image-size-alpha-test-check.log` 和 `target/image-size-alpha-check.log`。上次构建的 EXE 早于这项改动，窗口、实际输出和新回归用例仍待运行验证。
- 2026-11-24 经用户授权，通过主程序进程与固定 EXE 独占检查后，`cargo build --release --locked --offline` 成功，耗时 1 分 24 秒。产物 `target/release/unity_yaml_viewer.exe` 为 35,960,832 字节，文件版本与产品版本均为 1.3.7，SHA-256 为 `d23e31067fd98d9d9b6af009c94f55c833e9221cae7a902d0a8f6b709c819c4f`。已更新相邻校验文件并核对内嵌的尺寸和 PSD 透明度提示。日志为 `target/image-size-alpha-release-build.log`，界面与实际导出待验证。

## 2026-11-24 Image 相对尺寸和输入框对齐测试版

- 经用户授权并确认主程序和固定 EXE 均无占用后，Release 构建完成，耗时 1 分 25 秒。产物 `target/release/unity_yaml_viewer.exe` 为 35,893,248 字节，文件及产品版本均为 1.3.7，SHA-256 为 `ba723c434cc65abf0e7b69ede631909b038a26a22cc5cee944db21e195033a54`。已核对内嵌的相对输入提示和“两次线性”名称，并更新相邻校验文件。
- 尺寸模块 4 项回归测试全部通过。构建和测试日志分别为 `target/image-size-relative-release-build.log` 与 `target/image-size-relative-regression.log`。输入框等宽、垂直居中与鼠标交互待实机验证。
## 2026-11-24 PSD 原生样式与画布编辑测试版

- 经用户授权并确认主程序和固定 EXE 无占用后，`cargo build --release --locked --offline` 成功，耗时 1 分 11 秒。产物 `target/release/unity_yaml_viewer.exe` 为 35,988,480 字节，文件及产品版本为 1.3.7，SHA-256 为 `1fe7ac056304153d614f3ad2531b812fd1a361b86b45d17039777a50f689b824`。已更新相邻校验文件，构建日志见 `target/editor-psd-guides-release-build.log`。
- 本地测试版包含 PSD 原生 FX、画布文字、标尺及辅助线吸附、紫罗兰色对齐线和图层键盘微移。实际窗口交互和 Photoshop 双向兼容性待验证。
## 2026-11-24 矢量与文字编辑测试版

- 按用户授权并确认 EXE 无占用后完成 1.3.7 Release 构建，耗时 1 分 23 秒。产物 `target/release/unity_yaml_viewer.exe` 为 36,283,392 字节，SHA-256 为 `3e68906845c333e0c4fc0317ee8c02e056998763c8e5a2467f438139f19c5194`。已核对文件及产品版本并更新相邻校验文件。日志见 `target/editor-vector-text-release-build.log`。
- 本地测试版包含矢量图形 U、像素框画 K、PSD 矢量和图层元数据读写、文字区间样式及最近的面板调整。实际窗口及 Photoshop 往返待验证。
## 2026-11-24 PSD 图案资源和矢量工具栏测试版

- 经用户授权并确认目标程序无占用，1.3.7 Release 构建通过，耗时 1 分 12 秒。产物 `target/release/unity_yaml_viewer.exe` 为 36111872 字节，SHA-256 为 `137255736c021831aa453e31c7119c235bde850d19895203c85e4e4169bfa728`。已核对版本并更新相邻校验文件，构建日志见 `target/psd-pattern-toolbar-release-build.log`。
- 测试版包含 PSD 图案库分层读取修复、无滚动浮动工具栏及重绘的矢量图标。用户原 PSD 和窗口显示待实机验证。

- 2026-11-24 经用户授权并检查目标 EXE 无占用，PSD 兼容性调整后的 Release 构建成功。文件版本 1.3.7，大小 36572160 字节，SHA-256 131fe22954216169ab83230c91274a613caf36d62d11d8488d3b31367748fd80。日志 target/psd-compatibility-release-build.log。

- 2026-11-24 经用户授权并检查程序无占用，Txt2 同步的 Release 构建成功。文件版本 1.3.7，大小 36571136 字节，SHA-256 0ad08cbea332b0793c6936ff54411c489f1d762127653a6857afa62139e89046。构建日志 target/psd-txt2-release-build.log，SABI 回归日志 target/psd-txt2-fixture.log。仅修改像素层、修改文字及字体的两个副本均通过 Photoshop 2024 无提示打开和继续编辑验证。

- 2026-11-24 经授权并检查固定 EXE 无占用后构建 PSD 元数据往返版。版本 1.3.7，大小 36475392 字节，SHA-256 7a2bd85599f71b75afcd816813048e04b262a3dd089f40f4020a7b125afe5b7a。SABI 改字导出与 Photoshop 实测副本哈希一致，Photoshop 改字、重存、重开后四个块的内容与原件一致。日志 target/psd-metadata-release-build.log 和 target/psd-metadata-fixture.log。

- 2026-11-24 经用户授权并检查目标 EXE 无占用，保存状态和标题星号的 1.3.7 Release 构建成功。文件大小 36473344 字节，SHA-256 c07191984cde70b9c2f8c9329842ff99e9fdebdf8351f5598daa53d921b640c6。日志 target/image-save-state-release-build.log，界面待实测。

- 2026-11-24 经授权并检查 EXE 无占用后完成 Tile 工程保存相关 Release 构建。版本 1.3.7，大小 36456960 字节，SHA-256 7228db73a65d860451c44f4263569c43bd36103982a3b73ea123888245dd61e7。日志 target/tile-project-save-release-build.log，界面待实测。

- 2026-11-24 经授权并检查目标 EXE 无占用后构建菱形选区修复版。版本 1.3.7，大小 36456960 字节，SHA-256 87fef8fbcd5ab9a6bd4a7c3446e7379c030b85e231720bbef84971e9aee2e91a。日志 target/diamond-selection-release-build.log，松手交互待实测。

- 2026-11-24 检查固定 EXE 无占用后按授权构建 Tile 整组绕回版。版本 1.3.7，大小 36619264 字节，SHA-256 01381333b34b0f9f144d7aa4b2d8299811b317e007f178427936ec1a787895ea。日志 target/tile-geometry-wrap-release.log 和 target/tile-geometry-wrap-tests.log。2×2 回归通过，未覆盖源工程。

- 2026-11-24 经授权并检查目标 EXE 无占用后重新检查 Tile 绕回版 Release 构建。版本 1.3.7，大小 36619264 字节，SHA-256 d781de55455bc8691cf8aaebb6cb00b30a6bd9808787d15c72d827e5da5935cb。日志 target/tile-wrap-verification-build.log。


- Canvas 粒子和右下角父子播放控制，真实样例 ui_double_production_drop.prefab 自动验证通过。Release 构建完成，窗口视觉核验待完成。产物 target/release/unity_yaml_viewer.exe · 36734464 bytes · SHA-256 15297A297EB540777AF61ED6BBAA9B651111940E364AF424014A013FC2C93EBA。


- 多格 Tile 文字绕回渐变测试版已构建。产物 target/release/unity_yaml_viewer.exe · 36716032 bytes · SHA-256 C8409E6827DAC336B3EEEFFF7C76B92588082A55648A258D231728FD08CED603。用户已在 2×2 菱形工程中验证文字绕回渐变连续。


- Prefab 动画预览窗口测试版已编译。产物 target/release/unity_yaml_viewer.exe · 36653568 bytes · SHA-256 51D14728013E5E3A9D2088121E579690B8DCD7A9F79B4E32213CBDD0A3CAC7CA。跨屏窗口、播放和写回待界面验证。


- Animator／Animation Inspector 动画预览入口已纳入 1.3.7 测试版。产物 target/release/unity_yaml_viewer.exe · 36728832 bytes · SHA-256 BF4A5CBAE90489D1131B34034A1E14B2CDBA77F5990E050EF50D25EB6B141173。入口与窗口交互待实测。


- 动画窗口布局和关键帧过滤锁已纳入 1.3.7 测试版。产物 target/release/unity_yaml_viewer.exe · 36835840 bytes · SHA-256 7CCD8DD93A72ADFF89CCDA408FAE817569A1EC8AF8FE03DE5C8632B3375BB150。界面待实测。


- Controller 参数分栏、逐行 Clip 时间轴、准星过滤和图标播放控件已纳入 1.3.7 测试版。产物 target/release/unity_yaml_viewer.exe · 36878336 bytes · SHA-256 0E8F54DE0B1C3E90000FFE1C54F5C9673A13D8DB191A6093FF3015543C3BE85E。界面待实测。


- AnimationClip 总时间轴和关键帧编辑合并已纳入 1.3.7 测试版。产物 target/release/unity_yaml_viewer.exe · 36782592 bytes · SHA-256 1438BC57FC370B07E4ECD555E720E25F5739587EABEA9967EE50ACE7489C7473。界面待实测。


- AnimationClip 关键帧／曲线页签、固定标尺及精简轨道名已纳入 1.3.7 测试版。产物 target/release/unity_yaml_viewer.exe · 36720128 bytes · SHA-256 D802BE2534D2D0A61D9CF60B8D0B6D68120E888BD24FF4F8158AFA7FBB38D3C5。界面待实测。


- AnimationClip 曲线右栏铺满、轨道色点、分量缩进、连体 Tab 和分割线已纳入 1.3.7 测试版。产物 target/release/unity_yaml_viewer.exe · 36833792 bytes · SHA-256 D5E8AC64E2E23872AAA9C6CD882163BB8569CEA2F6CB4565114F1E97FE2A9AE7。界面待实测。


- AnimationClip 的 IsActive 粒子启停、Image Alpha 曲线及布尔复选框已纳入 1.3.7 测试版。产物 target/release/unity_yaml_viewer.exe · 36995072 bytes · SHA-256 E29BB4C4385930F860B6989813831BF109B349D996A8A5D8905267328A46D653。实际 Prefab 与界面待验证。

## 2026-11-26 1.3.9 画中画录屏测试构建

- 已在确认目标 EXE 无占用后完成 Release 构建。产物 target/release/unity_yaml_viewer.exe，文件版本 1.3.9，产品版本 1.3.9，38166016 字节，SHA-256 7CA76811600D2311A7B05AC645570D26F6684447B4012D8AC3083C3AA6EA691F。构建日志 target/pip-1.3.9-release-build.log。
- 用于 USB 摄像头及画中画录屏实测。本包基于上次通过检查的矢量功能，PSD 多子路径和异色分组写回仍待实现和 Photoshop 往返验证。

## 2026-11-26 1.3.9 镜像预览及复合形状 PSD 验证

- Release EXE 文件及产品版本均为 1.3.9，大小 38,437,376 字节，SHA-256 775E083C8CEBE95214F7076A0CD8934DCBC144426EA204E711EF77596195318E。产物 target/release/unity_yaml_viewer.exe，日志 target/mirror-psd-1.3.9-release-build.log。
- PSD 回归测试通过。Photoshop 2024 25.3.1 对同色、异色样例分别打开、移动可编辑形状层、另存、重开。同色保留一个形状层，异色保留一个组内的三段形状层，移动保留。另存前后 PSD 路径操作码 1、2、3、0 一致。样例与日志在 target/psd-1.3.9-qa。
- 摄像头和画中画镜像切换待用户实测。画中画录制掉帧未解决，镜像预览的修复与此独立。

## 2026-11-26 1.3.9 画中画时钟修复实测

- Release 已构建。产物 target/release/unity_yaml_viewer.exe，版本 1.3.9，38,402,560 字节，SHA-256 1FE33C94A0CFFBAA4E20CFAC052FCE2D5EB149C507E7FB51E2664A185185C97F，日志 target/pip-timing-1.3.9-build.log。
- USB 摄像头、系统声音和麦克风全开启，1080p 30 FPS。样本 recording-1795702824766322100.mp4，347 帧、视频 11.588 秒、平均 29.94 FPS、最长帧间隔 54.7 毫秒，首帧从 0 秒可正常解码。NVENC 实时编码，停止后约 2.6 秒完成。倒计时结束到首次编码报告仍约 4.6 秒。

## 2026-11-26 1.3.9 画中画预热及全屏播放测试构建

- Release 构建通过，产物 target/release/unity_yaml_viewer.exe，文件版本 1.3.9，产品版本 1.3.9，38401024 字节，SHA-256 B5EE04F3F221B8959ECD1FD7C26CD1070324743A4B442567B7A9B988143E838C。日志 target/pip-warmup-1.3.9-build.log。
- 画中画预热、倒计时结束到首帧时间、黄边及本地 1080p 视频从窗口切换全屏的清晰度由用户实测。本轮未启动 Computer Use 截图。

## 2026-11-26 1.3.9 仅屏幕录制预热测试构建

- Release 构建通过。文件及产品版本分别为 1.3.9 与 1.3.9，产物 target/release/unity_yaml_viewer.exe，38178816 字节，SHA-256 F4F375148E13945320741083DC9C0825754ACBF91AE7FD3843F0B67B1C5B1BF6。日志 target/screen-warmup-1.3.9-build.log。
- FFmpeg 合成源验证仅屏幕预热支路可在成片通道开启前收到帧，开启后输出从 0 秒开始。实际屏幕录制、悬浮窗箭头和音频收尾待用户实测。

## 2026-11-26 1.3.9 画中画音频同步测试构建

- Release 构建通过。文件版本 1.3.9，产品版本 1.3.9，产物 target/release/unity_yaml_viewer.exe，38179328 字节，SHA-256 886AE0D5E76BF050920CAADD528A4D851C4E8ABADFB8626A75872E67D4DB2D60。日志 target/pip-audio-1.3.9-build.log。
- 双路音频合成源验证通过。实际 USB 摄像头 1080p 30 FPS、系统声音加麦克风的口型同步及人声清晰度待用户验证。

## 2026-11-26 1.3.9 录制诊断测试构建

- Release 构建通过。文件版本 1.3.9，产品版本 1.3.9，产物 target/release/unity_yaml_viewer.exe，38226944 字节，SHA-256 4F50535B017EA7FB3695000C32F635DAFC864BA08D6EC153A60628BF96D3FE35。日志 target/pip-diagnostics-1.3.9-build.log。
- FFmpeg 模拟源验证正常混音成片、两条 WAV 和输入时间戳可同时输出。实际 USB 双音源拍手样本待用户录制。

## 2026-11-26 1.3.9 画中画音频预热测试构建

- Release 构建通过。文件版本 1.3.9，产品版本 1.3.9，产物 target/release/unity_yaml_viewer.exe，38005760 字节，SHA-256 AC3934F5E22CE9FC29A45B155C076FAFD933FD38B57368C747B3BDF29D579A7C。日志 target/pip-audio-warmup-1.3.9-build.log。
- 合成双音源验证两路放行命令成功，输出音画均从零开始。真实 USB 双音源拍手样本待用户录制核对。

## 2026-11-26 1.3.9 画中画合成时钟测试构建

- Release 构建通过。文件版本 1.3.9，产品版本 1.3.9，产物 target/release/unity_yaml_viewer.exe，38030848 字节，SHA-256 B17824D67DF82F84E6E01DDC314FB8056BFF7CF7696094F822CCCDBB7BC089DD。日志 target/pip-composite-clock-1.3.9-build.log。
- 合成双视频和双音源验证通过。实际 USB 1080p 30 FPS 诊断拍手样本待用户录制。

## 2026-11-26 1.3.9 画中画混音前预热测试构建

- Release 构建通过。文件版本 1.3.9，产品版本 1.3.9，产物 target/release/unity_yaml_viewer.exe，38024704 字节，SHA-256 219CA40D178888CEE66DD4BD89DC2EAD426F4B457350E52F8E461E78DA178B93。日志 target/pip-premix-clock-1.3.9-build.log。
- 合成双音源验证三路放行命令成功。实际 USB 摄像头 1080p 30 FPS 两次拍手复测待用户录制。

## 2026-11-26 1.3.9 Photoshop 同层多矩形读取测试构建

- Release 构建通过。文件版本 1.3.9，产品版本 1.3.9，产物 target/release/unity_yaml_viewer.exe，38350336 字节，SHA-256 D9DEDBF611FF665EDBBC5E6CB366446E7C4C50E3E3B4F9B0E9676EFF36AFE345。日志 target/psd-vowv-1.3.9-build.log。
- 已用样本核对 vowv 版本 2 和两条 vsms 闭合矩形路径。实际应用重开、编辑与 Photoshop 往返待用户实测。

## 2026-11-26 1.3.9 矢量缩略图色板修复测试构建

- Release 构建通过。文件版本 1.3.9，产品版本 1.3.9，产物 target/release/unity_yaml_viewer.exe，38351360 字节，SHA-256 45CBD3DD79563578F12282BC5B03937945AFB5C84F93B2724E20874D63BD55EF。日志 target/vector-fill-1.3.9-build.log。
- 修复选色时在列表遍历中清空缩略图导致的越界，移除缩略图的填充悬浮提示。界面待实测。

## 2026-11-27 1.3.9 矢量锚点和填充测试构建

- Release 构建通过。文件版本 1.3.9，产品版本 1.3.9，产物 target/release/unity_yaml_viewer.exe，38395904 字节，SHA-256 D1CA96A59134D2F2D7219B19EBBD410BF69E6EC5F92E4587BE900600D5B5B0D9。日志 target/vector-anchor-fill-1.3.9-build.log。
- 新建矢量默认填充、已有形状独立填充与复合形状锚点选取待用户实测。

## 2026-11-27 1.3.9 路径选择、锚点框选与子路径分层测试构建

- 主程序 Release 构建完成，用时 1 分 42 秒。文件版本和产品版本均为 1.3.9。产物 `target/release/unity_yaml_viewer.exe` 为 38,371,840 字节，SHA-256 为 `9347F4B86159E1AB0D5CC4A5DBCE92C06FD81FFF969FBD46BAF3A0AD3A328D98`。相邻校验文件已更新，构建日志在 `target/path-selection-1.3.9-build.log`。
- 2026-11-27 用户确认路径选取、框选锚点及两个分层快捷键实测通过。Ctrl+J 复制选中形状并保留原形状，Ctrl+Shift+J 将选中形状剪切到新层并从原层移除。

## 2026-11-27 1.3.9 画中画录屏 CPU 优化测试构建

- 主程序 Release 构建完成，用时 1 分 42 秒。文件版本和产品版本均为 1.3.9。产物 `target/release/unity_yaml_viewer.exe` 为 38,407,680 字节，SHA-256 为 `1FB344473BFF13A957E3021CB32587487287F0A5766B4532CFBE126BE9C593FA`，已核对相邻校验文件。构建日志在 `target/pip-cpu-1.3.9-build.log`。
- 已在 EXE 中核对单像素预热滤镜和 FFmpeg CPU 诊断日志标记。G HUB 运行与退出两种状态下的画中画实际帧率及 CPU 用时待用户对照实测。

## 2026-11-27 1.3.9 画中画掉帧修复测试构建

- 用户关闭主程序后，进程和固定 EXE 独占检查通过。Release 构建用时 1 分 33 秒。产物 `target/release/unity_yaml_viewer.exe` 的文件版本和产品版本均为 1.3.9，大小为 38,572,544 字节，SHA-256 为 `89C05055B50EBA20EAE00FAA7A7B5F0AA5E07A83FFBAA071ED38A424D417A305`。相邻校验文件已更新，构建日志位于 `target/pip-capture-pacing-1.3.9-build.log`。
- 已在产物中核对独立采集滤镜标记。用户确认双音源画中画实录流畅、开销低、拍手音画同步，实时预览无可感延迟。此次 1080p NVENC 成片为 9.575 秒、261 帧，首个帧间隔为 142 毫秒，之后最长约 67 毫秒。详细测量见 `docs/versions/1.3.9.md`。

## 2026-12-02 Model 分屏控制构建

- 用户授权后检查主程序进程和固定 EXE 独占占用，均通过。cargo build --release --offline 成功，用时 1 分 18 秒。
- 产物：target/release/unity_yaml_viewer.exe；文件版本 1.4.1，产品版本 1.4.1，大小 39252992 字节；SHA-256 31E0ADA12ED83EF5CCD0FA4E472826950D68D8537AF9BCBB8E051BD70F21E650。相邻校验文件已更新。日志：target/model-split-controls-release-build.log。
- 包含网格颜色、1 像素且默认锁定的 UV 图层、可拖动分屏及同排独立 Image/Model 适应和比例控制；单视图保留原单组控制。运行交互待用户测试，未发布。


## 2026-12-02 Model 与锁定图层控件构建

- 用户授权后检查主程序进程及固定 EXE 独占占用，通过后执行 cargo build --release --offline，构建成功，用时 1 分 44 秒。
- 产物 target/release/unity_yaml_viewer.exe；文件与产品版本均为 1.4.1；大小 39508992 字节；SHA-256 067C514BF992E7EFE6D854A41CF40EA68C3D11544FF921A1F46113DD6143E3D1，相邻 .sha256 已写入并回读核验。日志 target/model-layer-controls-release-build.log。
- 包含侧栏单排布局、共用浮动工具栏、细分隔线、分屏矢量按钮、移除重复适应入口、线框名称，以及锁定图层的调整图层/编组/新建入口；文件夹左键直接将选中图层编组并保持锁定状态。运行交互待用户测试，未发布。


## 2026-12-02 UV 预览与贴图确认构建

- 用户授权后，主程序进程与固定 EXE 独占占用检查通过，cargo build --release --offline 成功，用时 1 分 24 秒。
- 产物 target/release/unity_yaml_viewer.exe；文件与产品版本均为 1.4.1；大小 39322624 字节；SHA-256 0A08B7D36758CF79284724F0CE9AF6E5ABCE0E5158BBE36701371E897FEB6F23；相邻 .sha256 已更新并回读核验。日志 target/model-uv-overlay-release-build.log。
- 包含加载贴图时取消/放弃修改并加载/保存后加载确认，以及 Model、Image 独立线框开关和共用颜色；Image 为矢量 UV 预览叠加，不占图层、不参与导出。添加 UV 图层原功能不变。实际交互待用户测试，未发布。


## 2026-12-02 OBJ 与 UV 边界构建

- 用户授权后，主程序进程与固定 EXE 独占检查通过，cargo build --release --offline 成功，用时 1 分 18 秒。
- 产物 target/release/unity_yaml_viewer.exe；文件与产品版本均为 1.4.1；大小 39486976 字节；SHA-256 00D6E779BE8FE1F32E13C02F1634964D4B5E661C0F1A6A3158987858BAEECFF7；相邻 .sha256 已写入并回读核验。日志 target/obj-uv-boundary-release-build.log。
- 包含带 UV 的 OBJ 模型加载绘画、UV 预览以及 Model/Image UV 边界模式；分屏按钮移回添加 UV 层之后。C4D 与 MAX 按用户决定不支持，不增加对应组件入口。运行交互待用户测试，未发布。


## 2026-12-02 独立线框与边界构建

- 用户授权后，主程序进程与固定 EXE 独占检查通过；cargo build --release --offline 成功，用时 1 分 20 秒。
- 产物 target/release/unity_yaml_viewer.exe；文件与产品版本均为 1.4.1；大小 39544832 字节；SHA-256 ADECEC5C47A7B44785F4A418FCB3E5A2D1AA708B4373DAA90C622D630EC0BCEF；相邻 .sha256 已更新并回读核验。日志 target/independent-borders-release-build.log。
- 包含独立两排线框/边界 Model 与 Image 开关和颜色、粗边界下层与细线框上层叠加、同侧折叠 UV 边界保留。实际粗细、层级、遮挡与用户示例缺口待测试，未发布。


## 2026-12-02 绿色上层边界构建

- 用户授权后，主程序进程与固定 EXE 独占检查通过；cargo build --release --offline 成功，用时 1 分 31 秒。
- 产物 target/release/unity_yaml_viewer.exe；文件与产品版本均为 1.4.1；大小 39544832 字节；SHA-256 403EDB3236F5F830DF703F008BF9130B8502D5007C713ED2EF95210183B28FB8；相邻 .sha256 已更新并回读核验。日志 target/green-border-top-release-build.log。
- 包含默认绿色 UV 边界、Image/Model 边界绘制在线框上层，同时开启时继续加粗且 Model 保留深度遮挡。实际界面效果待用户测试，未发布。


## 2026-12-03 1.4.1 发布文档准备

- 用户确认当前测试版验证通过，要求先整理文档，待其提交 Git 后另行通知发布。本次不提交、不推送、不创建标签或 GitHub Release，不上传附件。版本保持 1.4.1。
- 发布说明已整理到 docs/releases/1.4.1.md；正文只含面向用户的功能更新与修复，限制、验证和后续核验安排独立保留。版本记录及索引同步为“测试通过，待发布”，不标记已发布。
- 当前候选 EXE 为 target/release/unity_yaml_viewer.exe，39,544,832 字节，文件及产品版本 1.4.1，SHA-256 403EDB3236F5F830DF703F008BF9130B8502D5007C713ED2EF95210183B28FB8。本次重新核验但未重建；相邻校验文件保留。
- 待用户提交后检查目标提交与构建源码/嵌入资源对应关系，再按其发布指令处理。Release 标题/标签 v1.4.1；公开附件仅程序，上传后核对大小及 GitHub 哈希；不额外上传校验附件。

## 2026-12-03 发布前录屏设备补充修复

- 新增摄像头/麦克风“无”、友好名称显示、无设备麦克风关闭与禁用、启动前重新枚举。当前仅 cargo check --offline --tests 通过，未构建 EXE，设备缺失/恢复与区域录制需用户复测。系统声音报错根因尚无日志证实，勿宣称已全面解决。
- 源码与嵌入关于摘要已变化，前一候选 EXE 不包含此修复。最终发布须在另获授权后检查占用并重建复测，再更新大小/哈希；继续等待用户提交和后续发布通知。

## 2026-12-03 录屏设备修复试用构建

- 用户授权后检查进程与固定 EXE 独占占用，通过后 cargo build --release --offline 成功，用时 1 分 24 秒。
- 产物 target/release/unity_yaml_viewer.exe，文件/产品版本均为 1.4.1，大小 39,224,320 字节，SHA-256 845A5CD136044A2F218649FBC6FF557DEC99C10190D2D89899F979C92234E51D；相邻校验文件已回读核对。日志 target/record-device-none-release-build.log。
- 包含设备名称、无设备选项、麦克风关闭与禁用和开始前重新枚举。区域录制与系统声音错误仍待用户复测，未发布。后续发布以最新经确认的产物为准，旧产物哈希仅作历史记录。

## 2026-12-03 最终候选复测通过，等待提交与发布通知

- 用户确认最新录屏修复构建验证通过，要求更新发布文档，待其提交 Git 后另行通知发布。当前 1.4.1 整体状态为测试通过、待发布；上文构建前及待复测内容为历史记录。
- 已统一 docs/releases/1.4.1.md 与版本记录顶部的候选信息：target/release/unity_yaml_viewer.exe，39,224,320 字节，文件/产品版本 1.4.1，SHA-256 845A5CD136044A2F218649FBC6FF557DEC99C10190D2D89899F979C92234E51D。本次重新核对，未重新构建，未修改源码或嵌入关于摘要。
- 保持 Release 标题/标签 v1.4.1，附件 UnityYAMLViewer-v1.4.1-windows-x64.exe；后续按用户通知核对提交与产物、上传后核对大小/哈希，不公开重复校验附件。当前未提交、未推送、未建标签、未创建 Release 或上传。

## 2026-12-03 v1.4.1 正式发布

- 用户完成提交并明确授权发布，发布前工作区干净，本地与远程 master 均为 d44da6a3586ba1be1662a3a09462229d4da0a614。
- 已发布 https://github.com/EkyoZZ/UnityYAMLViewer/releases/tag/v1.4.1，Release ID 467282621；显示标题与标签均为 v1.4.1，标签指向上述提交；北京时间 2026-12-03 13:10:26 发布，draft=false、prerelease=false，已核对 Latest。PS 插件渠道未改动。
- 仅上传 UnityYAMLViewer-v1.4.1-windows-x64.exe。GitHub 返回大小 39,224,320 字节，digest sha256:845a5cd136044a2f218649fbc6ff557dec99c10190d2d89899f979c92234e51d，与本地测试 EXE 一致。未重新构建，没有额外校验附件。
- API 核验结果保留在 target/v1.4.1-release-verified.json；本地相邻 .sha256 保留。发布说明、版本记录和索引已回填结果。回填文档尚未提交，未自动提交或推送，后续由用户管理。

## 2026-12-03 独立视频窗口与录屏自动保存测试构建

- 用户明确授权后，主程序进程与固定 EXE 独占检查通过；cargo build --release --offline 成功，用时 81.7 秒。未自动启动程序。
- 产物 target/release/unity_yaml_viewer.exe，文件与产品版本均为 1.4.1，大小 39,465,984 字节，SHA-256 73A8B9E33B058BE1961623123A2232A51121B5468F75FB2EAAE36BD9661C7D0C；相邻 .sha256 已更新并回读核验。日志 target/floating-video-release-build.log。
- 包含录屏设置即时应用／持久化、进入指定区域与停止录制快捷键顺序调整，以及视频页签／置顶独立窗口／全屏互切。小窗固定适应窗口，支持移动缩放、圆角投影及主题 1 物理像素描边；X 暂停并保留进度、不恢复或聚焦主窗口；返回箭头保持播放状态并恢复、聚焦对应页签。全屏没有 X。
- 实际置顶、透明边缘、多屏与 DPI、主窗口最小化后的小窗持续播放、X 不唤醒主窗口、返回页签焦点、六向模式切换与录屏配置持久化均待用户实测。本地测试产物，不代表更新 GitHub 已发布附件；未提交、推送或发布。

## 2026-12-03 独立窗口试用反馈修复（待重建）

- 去除人为黑色内边距，对视频与悬浮控件最终画面统一圆角裁切；主题 1 物理像素描边最后叠加，投影保留。修正下方两角热区受约束／控制栏覆盖的问题，四边四角按下即可启动系统缩放。
- 顶部整行保持可拖动，保留延伸至 X 下方的悬浮标题背景，显示本地文件名／网络视频标题／电视台名称；长标题截断并可悬停查看。此方案按用户后续要求替代短胶囊。独立窗口底部取消整块半透明背板。
- cargo check --offline --tests 通过，仅编译检查。实际圆角着色器、抗锯齿、标题切换、四角缩放和小窗原有焦点行为待复测。七语言摘要及当前版本记录已更新，保持 1.4.1。
- 占用检查发现 unity_yaml_viewer.exe 正在运行（PID 28552），未自动关闭、未构建或覆盖 EXE。须用户关闭后再次明确确认编译，再检查进程及固定 EXE 占用。当前磁盘 EXE 仍为上节 73A8B9E3... 测试构建，不包含本节修复；未发布。

- 同轮补充：点击切入独立窗口后仅最小化主窗口一次，待小窗创建后执行；手动恢复主窗口后不再干预。七语言摘要和使用指南同步，实际操作待复测。

## 2026-12-03 独立窗口反馈修复测试构建

- 用户关闭程序并再次明确授权编译，重新检查进程与固定 EXE 独占占用通过；cargo build --release --offline 成功，用时 93.3 秒。未自动启动程序。
- 产物 target/release/unity_yaml_viewer.exe，文件／产品版本均为 1.4.1，大小 39,577,600 字节，SHA-256 84DE2C95B12C4C561B0CFABFD6683909C77C543FB02EA0496AAFE9DFC7A579C0；相邻 .sha256 已更新并回读。日志 target/floating-window-fixes-release-build.log。
- 包含去除人为黑边、视频及悬浮控件最终画面圆角裁切、主题细描边、下角缩放热区修复、顶部整行拖拽及当前文件／网络视频／电视台标题、去除底部整块半透明背板，以及切入独立窗口后仅最小化主窗口一次。
- 实际 GLSL 圆角效果、四角缩放、频道标题切换、单次最小化与后续手动恢复、X 暂停不唤醒、返回页签继续播放并聚焦均待用户复测。此为本地测试构建，未提交、推送或发布；既有 GitHub 附件未改动。

## 2026-12-03 蜻蜓动作兼容与悬浮控件测试构建

- 读取实际 dragonfly_skin.fbx 及 7 个动作，确认 51 个骨骼内部路径均一致，差异为模型多出 DragonFly_Mesh 外层分组。增加双侧唯一的骨架内部路径匹配，保留完整路径优先、扁平骨骼兼容和安全检查；源素材及 Unity 工程未改动。
- 用户授权编译、进程与固定 EXE 占用检查通过后，执行 cargo test --release --offline dragonfly_actions_ignore_only_the_outer_mesh_container -- --ignored：1 项通过、0 失败，763 项未执行。测试覆盖 7 动作各 5 时间点的世界姿态矩阵与原动作对照，并确认动作有变化；运行 0.31 秒。日志 target/dragonfly-action-regression.log，结构证据 target/dragonfly-path-verification.json。
- 主程序 cargo build --release --offline 成功，用时 86.4 秒。target/release/unity_yaml_viewer.exe 的文件／产品版本均为 1.4.1，大小 39,421,440 字节，SHA-256 715E91D5E8581B231AD65FE7675697B4B1EC913B0B1F495AD685DF741B946D53；相邻 .sha256 已写入并回读。日志 target/fbx-overlay-feedback-release-build.log。
- 同轮包含取消独立窗口 1 物理像素线框、单次最终画面圆角遮罩与屏幕导数抗锯齿、X 无按钮底框、全屏／独立窗口控件及进度条底色 35% 透明（Alpha 166/255），图标文字保持不透明。进度条已播／未播部分分区绘制，避免底色重复叠加；播放与缩放控件不再叠加整块底板。
- cargo check --offline --tests 与 git diff --check 通过。实际材质／相机下动作播放、不同 DPI 的圆角观感、底色和 X 交互待用户复测。未自动启动主程序，未提交、推送或发布；历史构建与公开附件未改动。

## 2026-12-03 标题层级、原比例小窗与 idle2 密集动作源码修复（待重建）

- 标题和 X 合并到同一 Area，分离点击区域，避免标题前置后背景盖住关闭图标；新增拖动标题后继续点击 X 的 egui 交互回归代码。
- 小窗按原始视频比例初始化一次（目标内容面积约16万逻辑平方点、最大640×600，并按屏幕限制），不取原视频像素大小；加24点投影留白，之后自由缩放，重绘及小窗全屏返回不反复改尺寸。页签重新进入时重新初始化；未知比例暂用16:9。小窗画面按原比例适应，不用页签16:9/4:3覆盖。新增横竖屏及低分辨率视频初始尺寸测试。
- 实际 idle2 为460曲线×3810键=1,752,600键，352曲线为常数；源含三次插值与保持值键，旧减帧逻辑整条跳过含保持值曲线。新增两类保持值区段的保守误差界检查，允许恒值及末尾保持值减帧，不能安全线性化的跳变保留。新增3810键与实际idle2减帧数量、65时间点曲线误差回归代码；原素材未改动。
- 只读时间轴缓存分组摘要、时长和采样率，解析移至模型后台任务；只读键标记按可见行／时间范围构建并按物理像素消除重复绘制，不删除原始键。编辑路径保持完整；新增密集时间轴绘制数量与原始键保留测试。首次解析和非常密集选择仍需实测。
- 初次选择新动作时按首个实际求值网格确定稳定取景范围，避免蜻蜓静态根缩放100与动作根缩放1导致沿用静态取景后模型显得异常小；播放中不逐帧重设取景，不改动作数值。
- cargo check --offline --tests 与 git diff --check 通过。新测试尚未执行，实际减少键数、FPS、首次打开耗时与界面交互待复测；上一测试程序占用曾被检测到（PID33956），未自动关闭或重建。须关闭后再次明确确认编译，届时重查占用并执行测试／构建。保持1.4.1，当前磁盘EXE仍为715E91D5...上一测试构建，未包含本节改动，未发布。

## 2026-12-03 模型连续旋转（待重建）

- 模型预览及模型绘画取消俯仰 ±1.5 弧度限制，横纵角度按整周循环，可连续通过顶部与底部；保留平移、缩放、固定 XY 行为与既有手势。新增旧边界、完整周投影一致性、有限矩阵及平移缩放保持测试代码。
- cargo check --offline --tests 通过；新增测试尚未执行，实际旋转与倒置绘画待复测。模型连续旋转与前述小窗、密集时间轴／减帧修改均未重建，仍检测到 PID33956 的上一测试程序运行；按占用规则等待关闭及再次确认。保持1.4.1，未发布。

## 2026-12-03 连续旋转、原比例小窗与密集 idle2 测试构建

- 用户明确授权编译，主程序进程及固定 EXE 独占检查通过；测试程序编译与问题修正后，主程序 cargo build --release --offline 成功，用时100.4秒。未自动启动程序。
- target/release/unity_yaml_viewer.exe 文件／产品版本均为1.4.1，大小39,498,240字节，SHA-256 AE1E9E489FBE63BD88DCABCCAD24AE541E60929074B2CBBD4B6107E17A3B4891；相邻.sha256已更新回读。构建日志 target/dense-orbit-release-build.log。
- 本轮8项定向回归通过：小窗标题拖动后X点击、原始比例初始尺寸（2项）；保持值／Take外端点保护；欧拉整圈及三次曲线误差；密集只读时间轴缓存与标记绘制数量；连续旋转；实际idle2减帧与曲线误差；原蜻蜓7动作×5时点姿态（共8项）。未运行完整770项测试集。
- 首次实际idle2测试发现含保持值修正后仍未减帧，诊断出最后一个键比Take末尾多0.00052秒。现按完整曲线验证误差并保留端点；回归结果1,752,600→76,063，减少约95.66%，上界0.0009998951001594647，65时点逐曲线对照通过。原FBX未更改，用户需重新生成优化草稿并自行决定是否保存。
- 测试输出 target/floating-window-ui-regression.log、hold-key-reducer-regression.log、euler-reducer-regression.log、dense-timeline-ui-regression.log、continuous-orbit-regression.log、idle2-reduction-regression.log及.err.log、dragonfly-poses-regression.log。中途诊断 target/idle2-diagnostic.err.log 保留为历史失败证据；最终以回归通过日志为准。
- 产物包含X同层绘制、原比例适中小窗首次初始化且用户可自由缩放、密集时间轴缓存／后台解析／可见区域与同像素减绘、首帧动作固定取景及模型预览／绘画连续旋转。GUI真实FPS、首次解析内存、倒置绘画、实际多屏缩放等仍待用户复测；编译与自动回归不代替全部实机验证。
- 未提交、推送或发布，既有GitHub附件未改动。历史“占用／待重建／未执行新测试”等记录为当时状态，当前以本节为准。

## 2026-12-03 Model背景与材质预览模式（待重建）

- 绘画窗口Model画布改为使用编辑器现有棋盘格／自定义背景，Surface移除固定深灰覆盖；单独Model及Model/Image分屏共用此路径。缓存模型图像保留Alpha，背景不进入贴图像素、保存导出或撤销，切背景不重算投射。
- mat槽下拉框后新增SVG齿轮按钮，弹出透明／不透明、双面／单面两行选择，当前槽即时生效。默认透明双面，模式随Surface各材质保留，换槽／绑定贴图不清除；重新加载模型恢复默认，未新增跨会话设置格式。
- CPU采样增加最终Alpha强制不透明模式，保留RGB；CPU栅格化按与GPU一致的正面绕序进行背面剔除，绘画命中同样剔除背面。贴图Alpha和图层未改写。
- 新增 model_surface_keeps_alpha_and_does_not_cover_caller_background 与 material_preview_modes_are_per_slot_and_match_paint_hit_culling 回归代码，覆盖0/128 Alpha、棋盘格／自定义背景、每槽模式、重绑保留及单面绘制／命中一致。cargo check --offline --tests 与git diff --check通过，测试尚未执行，真实材质／背面及分屏视觉待复测。
- 当前检测到上一测试程序仍运行（PID16132），未关闭或构建EXE；按AGENTS占用规则等待用户关闭并再次明确确认。版本保持1.4.1，磁盘产物仍为AE1E9E48...上一测试版，不包含本节源码改动；未发布。既有暂存内容保留，新修改未自动暂存或提交。

## 2026-12-03 小窗阴影、播放控件与快进退提示（待重建）

- 圆角裁切后再向画面背后合成完整圆角阴影，移除此前被矩形裁切截断的框架阴影；未恢复1像素边框。新增四边阴影预留范围回归代码，尚未执行。
- 播放／暂停、停止、上一项／下一项、展开三角和左右箭头统一采用最终画布矢量绘制并按DPI对齐，不再缩放小SVG纹理。图标不透明度与半透明底色独立。共享图标的其他工具栏同步生效。
- 快进退中央时间提示去掉毫秒，底部精确时间与帧信息保留。
- cargo check --offline --tests 通过（target/floating-shadow-icon-check.log）；git diff --check通过。实际图标清晰度、浅色桌面四角及GLSL阴影尚待运行复测。
- 仍检测到固定EXE运行，PID16132；未构建、未启动、未提交或发布。与前述Model背景／材质改动一并待用户关闭程序并再次授权编译。

## 2026-12-03 小窗设置（待重建）

- 左侧菜单：置顶小开关默认关闭；整体不透明度20%–100%、默认100%，本次运行保留，重启重置。最终圆角及阴影合成之后统一乘预乘RGBA，实现包括视频／字幕／控件／阴影的整体不透明度，全屏不受影响。层级通过ViewportBuilder与WindowLevel即时同步。
- cargo check --offline --tests通过，GUI与真实桌面透明合成待验证；未构建、提交或发布。

## 2026-12-03 小窗设置、图标及Model预览测试构建

- 用户明确授权编译，主程序进程及固定EXE独占检查通过。cargo build --release --offline成功（83秒），日志target/floating-settings-release-build.log；未自动启动程序。
- target/release/unity_yaml_viewer.exe 文件／产品版本1.4.1，大小39,562,752字节，SHA-256 9FF5FA9CEC6FE25E6E81C534BCC4F5E42084855F6937B7C8EBEF8D99CB10A462，相邻.sha256同步更新。
- Release测试程序构建成功；5项定向回归通过：Model背景及Alpha保留、每槽透明／单面绘制与命中、小窗四边阴影预留、原比例初始尺寸、标题拖动后X可点击。日志target/settings-*.log；未运行完整773项测试集。
- 产物包含本轮Model背景及材质设置、圆角阴影合成、矢量播放／展开图标、快进退整秒提示、左上菜单及默认关闭的置顶开关、整体窗口20%–100%不透明度。实际桌面透明合成、不同DPI图标清晰度、四角视觉和菜单交互仍待用户实机复测；自动测试不替代GLSL及窗口管理器验证。
- 历史待构建／未执行条目为当时状态，当前构建和上述定向测试以本节为准。版本保持1.4.1，未提交、推送或发布。

## 2026-12-03 不透明度紧凑数值框（待重建）

- 移除悬浮设置不透明度Slider，改用DragValue，整数百分比、拖拽步速1、范围20%–100%，仍可直接输入并即时生效。菜单不再为滑条预留宽度。
- cargo check --offline --tests通过，菜单实机宽度与交互待验证；未重建、提交或发布。

## 2026-12-03 小窗鼠标穿透（待重建）

- 菜单末尾新增默认关闭的鼠标穿透开关，Windows原生鼠标位置16毫秒轮询，设置按钮／展开菜单恢复命中，其余区域使用ViewportCommand::MousePassthrough。查询失败恢复命中，穿透期间设置入口持续可见，全屏停用穿透，新建窗口重置原生命中缓存。层叠窗口初始化Alpha255，整体不透明度仍走GPU最终合成。非Windows开关禁用。
- 新增保护区域回归代码，尚未执行；cargo check --offline --tests通过。跨进程点击／不同DPI／暂停后关闭穿透及层叠窗口效果待实测。未生成新EXE、提交或发布。

## 2026-12-03 鼠标穿透与紧凑菜单测试构建

- 用户明确授权，进程与固定EXE独占检查通过；cargo build --release --offline成功（80秒），日志target/passthrough-release-build.log；未自动启动程序。
- target/release/unity_yaml_viewer.exe 文件／产品版本1.4.1，大小39,547,392字节，SHA-256 7F97A8E17E479BA7E7E15A7DB26B2680068195135A2FC1D9332810B7291E779E；相邻.sha256已更新并回读核验。
- Release测试程序构建通过，3项小窗定向测试通过：设置按钮及展开菜单保护与其他区域穿透判断、原比例初始尺寸、标题拖动后X可点击。日志target/passthrough-floating-regression.log及.err.log；未运行完整774项测试集。
- 新产物包含可拖拽／输入的紧凑不透明度百分比、菜单末尾默认关闭的鼠标穿透开关；穿透期间保留设置入口。真实跨软件点击、不同DPI与暂停状态下恢复设置命中、原生层叠透明合成和菜单宽度仍待用户实机复测，自动回归不代表这些运行效果已验证。
- 本节覆盖此前对应的待重建及新测试未执行状态。保持1.4.1，未提交、推送或发布。

## 2026-12-03 穿透时仅显示三横线（待重建）

- 穿透状态标题Area仅分配28×28设置入口，不绘制底条、标题、X，不注册标题拖动／X命中。三横线使用click_and_drag，单击开菜单，超过拖动阈值发送StartDrag，拖动不触发菜单。恢复非穿透后保留原有标题自动隐藏规则。
- 新增UI回归代码检查仅三条线、无标题／底条、点击与拖动分离；cargo check --offline --tests通过（target/passthrough-title-check.log），测试尚未执行。真实原生拖动、跨软件穿透及菜单显示待重建实测，未生成新EXE、提交或发布。

## 2026-12-03 穿透三横线入口测试构建

- 用户授权编译，测试程序及两次主程序构建前均通过进程／固定EXE独占检查；未自动启动程序。首次构建后按用户追加要求缩小三横线，最终cargo build --release --offline成功（79秒），最终日志target/passthrough-menu-compact-release-build.log。
- 最终target/release/unity_yaml_viewer.exe 文件／产品版本1.4.1，大小39548928字节，SHA-256 AC158EB1FA329280D3D38AD29E58EC3A80E4F1A2C6E307B125A089E33BDAF410；相邻.sha256已更新回读核验。
- 4项小窗定向测试通过：仅三横线／无标题与底条，菜单单击与窗口拖动分离；穿透设置区域保护；原比例初始尺寸；标题拖动后X可点击。日志target/passthrough-menu-ui-regression.log及.err.log。随后仅缩小图标为宽12、高8、间距4逻辑像素，保留28×28命中区域；该尺寸调整后主程序重建通过，未重复运行行为测试。未运行完整775项测试集。
- 穿透时仅保留三横线，可单击开菜单或拖动窗口；隐藏标题底条、标题与X。实际原生窗口拖动、跨软件穿透与不同DPI图标观感仍待用户实机复测。历史待重建／新测试未执行以本节为准，保持1.4.1，未提交、推送或发布。

## 2026-12-03 小窗设置持久化及菜单不透明（待重建）

- 三项设置修改立即保存floating_video.json（现有应用设置目录），首次懒加载并缓存；默认false/100/false，缺失字段兼容，不透明度读入限制20–100。临时文件sync后rename替换，失败菜单提示并记录日志。新增独立临时目录磁盘往返／覆盖／缺失字段／范围及损坏JSON测试代码，尚未执行。
- 自定义设置弹窗使用Tooltip层及不透明Frame，最终圆角／不透明度回调改为置顶Foreground层，菜单在合成后绘制而不随窗口透明；完整菜单包含错误提示均保留穿透命中。
- cargo check --offline --tests通过（target/floating-persist-menu-check.log），真实重启恢复、菜单不透明与穿透交互待运行验证。未重建EXE、提交或发布，保持1.4.1。

## 2026-12-03 预览背景色即时调色（待重建）

- 绘画background_controls改用已有edit_rgb_live，移除取消／确定，色盘及通道值变化直接更新自定义背景，关闭窗口保留结果。Image／Model共用预览路径；不改贴图像素，背景仍随工程保存，未增加全局跨启动记忆。
- cargo check --offline --tests通过（target/live-preview-background-check.log），真实交互待重建验证。与小窗设置持久化及不透明菜单修改一起尚未生成新EXE；保持1.4.1，未提交、推送或发布。

## 2026-12-03 调色板对照色上移（待重建）

- 共用color_property调色窗口将当前／之前色块与恢复原始颜色移动到palette之前；绘制颜色、预览背景等入口共用。未改变入口原有实时应用／确认行为。
- cargo check --offline --tests通过（target/color-palette-top-check.log），布局实机待复测。与前述小窗持久化、不透明菜单及即时预览背景一起尚未重建，保持1.4.1，未提交、推送或发布。

## 2026-12-03 Model多材质与换图刷新（待重建）

- Preview导出完整槽位贴图路径，Workspace新建Model时加载已绑定槽并保留各槽Editor与源路径；现有草稿重开不覆盖。Surface新增按槽绑定并清除stamp，无效槽忽略。图像加载结果复用apply_opened_image保留PSD图层元数据，更新revision／缓存并立刻重绑当前模型槽，避免重置Editor后revision撞旧stamp。
- Model背景改用static_preview::background_shape，灰度190/230、格12，与主模型一致；Image／Tile未改。材质工具栏interact_size高度22，与齿轮／分屏一致。
- 新增model_slots_inherit_bindings_and_loaded_texture_updates_without_slot_switch，使用UYAV_MODEL_SWITCH_FBX真实双材质FBX，尚未执行。cargo check --offline --tests通过（target/model-slots-refresh-check.log），真实PSD、mat0/mat1、缓存刷新与布局待构建实测；未生成新EXE、提交或发布。

## 2026-12-03 网络音画同步及共享材质（待重建）

- PCM输出源迭代累计实际消费样本，调度与position_now使用相同音频时钟；断流不再墙钟空跑，正常音频结束回退连续计时。网络视频解码供给落后约200ms暂缓sink；8秒无输出或异常视频EOF2秒后整体重开音视频，正常结尾不重连。独立直播源真实PTS校准仍有限，弱网及设备延迟需实测。新增消费时钟／缓冲门限／重启条件测试，尚未执行。
- Document按源路径归并共享编辑组；同文件切槽保留同一Editor与撤销／图层，不同文件停放独立草稿，换图拆当前槽且保留原共享组草稿。渲染按revision同步全组材质，命中／UV接受同组槽，另存为不自动拆组。扩展真实FBX回归代码，尚未执行。标题纯黑改灰度28半透明。
- cargo check --offline --tests通过（target/network-shared-material-check.log），未生成EXE、提交或发布。此前用户授权构建因PID32100占用停止，须再次明确授权并检查占用后构建；本轮累计的小窗持久化、不透明菜单、实时背景、调色板布局及材质贴图刷新均仍待重建。

## 2026-12-03 网络同步、共享贴图及累计调整测试构建

- 用户再次授权后进程／固定EXE独占检查通过，主程序构建前重新检查通过。cargo build --release --offline成功（84秒），日志target/network-material-release-build.log；未自动启动程序。
- 最终target/release/unity_yaml_viewer.exe 文件／产品版本均1.4.1，大小39454720字节，SHA-256 DE56A602F018C8B82E40947FA28D17AEBA10218208ABF68A7C490244D61C03DD；相邻.sha256已更新并回读核验。
- 9项定向回归通过：消费音频时钟／视频缓冲门限／网络恢复条件（1）；小窗持久化磁盘覆盖恢复、穿透保护、菜单点击拖拽／仅三横线、初始比例、X层级（5）；真实双材质FBX完整贴图传递、同文件切槽保留实际笔迹／图层／版本及换图当帧生效（1）；Model背景保留Alpha、材质透明／剔除与命中（2）。未运行完整778项测试集。
- 日志target/final-consumed_audio_clock_does_not_advance_during_network_starvation.log、final-media_preview-floating-tests.log和target/verified-*.log及对应.err.log。最初真实材质测试因只新增空图层却断言已有未保存笔迹而失败；补充真实plane_stroke及修改前置断言后通过，原失败日志保留，未掩盖产品失败。
- 产物含本轮网络时钟／停滞整体重启、同贴图共享编辑与不同图拆分、深灰半透明标题；此前累计的小窗设置自动保存／不透明菜单、背景即时调色、颜色对照上移、多材质绑定和即时刷新、Model棋盘格及工具栏对齐一并包含。
- 真实网络波动／独立直播PTS与设备延迟、跨启动设置恢复及跨软件穿透、调色窗口布局和多材质绘画完整流程仍待用户实机复测；上述自动测试不代表所有直播源的音画同步已验证。历史待重建／测试未执行状态以本节列明结果为准。版本保持1.4.1，未提交、推送或发布。

## 2026-12-03 绘画镜像绕序（待重建）

- 用户确认页签FBX剔除正确，仅修painting::Surface导入的X镜像：每个三角镜像后交换points1/2与uv1/2，修复手性翻转，保留源正面约定和纹理映射。渲染／hit共用现有面积判定，不改全局剔除符号或页签预览。
- 新增painting_mirror_preserves_imported_front_winding_and_vertex_uv_pairs代码；cargo check --offline --tests通过（target/painting-front-winding-check.log），测试尚未执行，真实FBX与共享材质单面显示／绘画待验证。未重建、提交或发布，保持1.4.1。

## 2026-12-03 穿透依赖置顶（待重建）

- 通过WindowSettings::passthrough_active统一标题精简／持续入口及原生命中条件：topmost且passthrough才穿透，全屏仍停用。未置顶禁用菜单末尾开关，保留原穿透偏好不清除，重开置顶恢复。更新已有UI测试前置置顶条件，并新增组合／偏好保留测试代码。
- cargo check --offline --tests通过（target/passthrough-topmost-check.log）；测试尚未执行，与绘画镜像绕序修复一起待重建和实机验证，保持1.4.1，未提交、推送或发布。

## 2026-12-03 绘画绕序与置顶穿透联动测试构建

- 用户明确授权，测试与主程序构建前进程／固定EXE独占检查均通过。cargo build --release --offline成功（77秒），日志target/winding-topmost-release-build.log；未自动启动程序。
- target/release/unity_yaml_viewer.exe 文件／产品版本均1.4.1，大小39562752字节，SHA-256 6F7890EB2E03758B28565C34B1E5DB8707B65C7619F8AC807F5BEBAA8EBFA5E0；相邻.sha256更新并回读核验。
- 8项定向测试通过：绘画镜像后绕序及顶点UV配对（1）、材质透明／单面渲染与绘画命中（1）、小窗设置恢复、置顶穿透组合／偏好保留、入口保护、仅三横线及点击拖动区分、原比例尺寸、X层级（6）。日志target/winding-topmost-*.log及.err.log；未运行完整780项测试集。
- 产物已包含仅绘画导入镜像后交换points及uv1/2的单面方向修复，页签FBX预览未改；穿透仅在置顶开启时实际生效，未置顶开关禁用并恢复普通命中／标题，保存偏好不清除。真实FBX正背面、共享材质绘画、不同DPI及原生穿透联动仍待用户实机复测。
- 历史待重建／测试尚未执行以本节为准。版本保持1.4.1，未提交、推送或发布。

## 2026-12-03 绘画透明面遮掉身体（待重建）

- 用户确认页签FBX透明正确；仅painting入口启用render_raw_edges的painting_transparency参数。透明材质先分类，不透明遍写深度，透明三角按相机中心深度远到近source-over混合且不写深度，接受已有不透明深度测试；场景排序层、页签CPU回退与GPU不改。复杂相交透明三角仍有排序局限，未实现逐像素无序透明。
- 新增translucent_front_faces_blend_over_body_without_hiding_its_depth，覆盖身体保留、输入顺序、零Alpha、显式不透明及背后透明遮挡；尚未执行。cargo check --offline --tests通过（target/model-transparency-depth-check.log），真实翅膀／身体与线框待重建复测，未生成EXE、提交或发布，保持1.4.1。

## 2026-12-03 1.4.2构建核验

- 用户确认其他功能通过并授权升级／编译；Cargo.toml与主包Cargo.lock均为1.4.2，PS插件维持0.1.0。测试及主程序构建前进程／固定EXE独占检查通过，未启动程序。
- cargo build --release --offline成功（80秒），日志target/v1.4.2-release-build.log。target/release/unity_yaml_viewer.exe文件／产品版本1.4.2，大小39655936字节，SHA-256 189E467DEACA648C179EF74FD945752B9715910857DA95132E958198F7AA36FE；相邻.sha256已写入并回读核验。
- 最后透明混合、镜像绕序及UV配对、单面材质渲染／命中3项定向回归通过。日志target/v1.4.2-translucent_front_faces_blend_over_body_without_hiding_its_depth.log、v1.4.2-painting_mirror_preserves_imported_front_winding_and_vertex_uv_pairs.log、v1.4.2-material_preview_modes_are_per_slot_and_match_paint_hit_culling.log及对应.err.log。未运行完整781项测试集。
- 关于1.4.2七语言统一为视频／模型／操作三条简短摘要；构建验证七语言完整且条数一致。索引默认两版，顺序1.4.2、1.4.1，其他折叠；源码核对重开调用reset_on_open沿用默认折叠。新产物关于窗口真实展开／收起／重开及最后透明修复的真实蜻蜓画面仍待实机验证。
- 按用户反馈记录其余测试功能通过，不扩大为全格式／设备／弱网兼容性保证。复杂透明面交叉仍有三角排序限制。未提交、推送或创建Release，构建成功不代表已发布。

## 2026-12-04 恢复即时设置与移动缓存工作（待重建）

- 昨日暂停时layer_move局部坐标Pos2/Vec2类型错误已修复，新增测试导入Vector/Geometry问题也已修复；cargo check --offline --tests通过。共用调色、渐变、播放／编辑预览字幕样式与RTF字号改为即时应用，保留文件／破坏性／尺寸／变换／新建事务确认；AGENTS明确无特殊说明设置默认即时生效。
- drawing_colors新模块持久化前背景RGBA并跨Editor同步；常规UI测试跳过真实配置读写，独立临时路径回归覆盖磁盘往返。
- 文字与非复合／非反相填充形状缓存Arc局部栅格，位置独立，跨手势复用；字体Arc／文本／尺寸或归一化形状变化失效，编辑器约32MiB预算。Image按覆盖行拷贝，不重复排版；矩形／菱形Tile按局部覆盖生成预览，释放100ms再最终重算，finish_stroke先结算pending_geometry_move以保护保存／撤销／切层。独立蒙版与复合形状保留旧路径，仍有CPU合成与纹理上传，完整FX缓存及保留式GPU渲染未实现。
- 新增cached_text_move_matches_fresh_raster_and_restores_off_canvas_content、cached_shape_moves_match_image_rectangular_and_diamond_tile_rendering、drawing_colors_roundtrip_and_replace_keep_both_alpha_channels代码；尚未运行，真实流畅度待验证。当前EXE仍是此前用户通过的1.4.2（SHA256 189E467D...），不含本轮增量；未构建、暂存、提交、推送或发布。
- 参考PhotoCraft公开move_ui.rs：拖动临时预览、松手一次layer.translate、局部damage；ShapeLayer保留path/fill/stroke/cache。Photoshop官方说明智能对象保留源内容及变换，不据此断言其内部零像素复制。研究地址 https://github.com/storytold/photocraft/blob/main/crates/ui-egui/src/canvas/move_ui.rs 与 https://helpx.adobe.com/photoshop/desktop/create-manage-layers/smart-objects/smart-objects-overview-and-benefits.html 。

## 2026-12-04 移动缓存与即时设置测试构建

- 用户明确授权构建，测试与主程序构建前进程及固定EXE独占检查通过。cargo build --release --offline成功（100秒），日志target/move-cache-release-build.log；未自动启动程序。
- target/release/unity_yaml_viewer.exe文件／产品版本1.4.2，大小39632896字节，SHA-256 48D3F838823F922D8138B428A3A9D3C30C79D3F9C76257168DA3C37B403D256A；相邻.sha256已更新并回读核验。
- 27项定向回归通过：图层移动5项（文字跨手势复用／内容变化失效／出画布再回、Image／矩形和菱形Tile形状预览对照、跨格和独立／链接蒙版），绘画颜色磁盘往返1项，编辑器独立字幕样式2项，普通字幕18项，渐变1项。日志target/verified-move-cache-*.log及.err.log。未运行完整784项测试集。
- 初次文字测试误将硬编码0号素材底层作为文字层却读取实际活动层，断言失败；改为实际active_layer并保留可见像素、缓存Arc身份与失效断言后通过。原失败日志target/move-cache-graphic_editor-layer_move-tests.*保留，最终以verified日志为准。
- 产物包含跨拖动内容栅格缓存、矩形／菱形Tile释放100ms结算、即时调色／渐变／字幕样式、RichEdit字号直接应用及前背景色保存。真实流畅度、复杂FX、Native RTF字号界面和设置重启恢复仍待实机验证；测试不等于性能基准或完整GUI验证。
- 此前用户验证通过的是上一EXE；本轮增量需用户复测。保持1.4.2，未暂存、提交、推送或发布，历史待构建状态以本节为准。

## 2026-12-04 用户实测反馈

- 用户确认当前 1.4.2 测试构建验证通过，文字层操作已很流畅；提供菱形 Tile 场景截图。文字层交互流畅度标记为用户实机验证通过，不据此扩大其他设置恢复、RTF 或全部 FX 场景的验证范围。版本保持 1.4.2，未重新构建、提交或发布。

## 2026-12-04 菱形文字投影绕回修正

- 用户实测文字层移动流畅，但原有投影在菱形顶点出现黑色碎片，且未开启子组绕回。定位到文字 repeat 被直接用作 FX 矩形周期采样标志；菱形外接矩形错误绕回会制造额外投影。
- 编辑器仅对开启绕回的单个矩形单元启用 FX 矩形周期采样；菱形、六边形及多单元不再将各自外接矩形当独立循环纹理。保留投影和文字移动缓存；未实现跨异形／多单元邻格的完整 FX 连续采样，单元边缘效果仍可能截断。
- 新增定向回归用例覆盖禁止对边虚假投影与保留矩形重复投影。cargo check --offline --tests 通过（target/diamond-shadow-check.log）；未运行测试、未构建新版 EXE，截图场景待实机复测。版本保持 1.4.2。

## 2026-12-04 菱形投影修复测试构建

- 经用户授权且两次固定 EXE 进程／独占检查通过，cargo test --release --offline --no-run 与 cargo build --release --offline 均成功（各 78 秒）。图层 FX 定向回归 8 项全部通过，包含非矩形禁止对边虚假投影且矩形保留周期采样。日志 target/diamond-shadow-test-build.log、diamond-shadow-tests.log 和 diamond-shadow-release-build.log。未运行完整 785 项测试集。
- 固定产物 target/release/unity_yaml_viewer.exe，文件／产品版本 1.4.2，大小 39663616 字节，SHA-256 D094615677AF25FF646C103ED5CDB41E770619522E64AA537242A8AD48C14CA1；相邻 .sha256 已更新。未启动程序，菱形截图场景待用户实机验证；未提交、推送或发布。

## 2026-12-04 异形文字 FX 斜边缺口修正（待构建）

- 用户反馈菱形斜边上的文字存在像素缺口；上轮禁用矩形周期采样只解决虚假投影，未补齐真实邻格 FX 计算上下文。
- 对开启绕回的单单元菱形／六边形重复文字，按实际晶格重建描边、投影等 FX 所需邻域及蒙版／背景，先计算 FX 再裁回归属单元。根据实际样式范围扩展，保留原渐变参考范围与文字移动缓存。多单元及抬高模式仍沿用原路径，完整跨格 FX 连续性待后续验证。
- 新增菱形斜边描边连续性用例，同时检查文字本体保留及外接矩形角无碎片。cargo check --offline --tests 通过，日志 target/diamond-edge-check.log；新用例尚未运行，未生成新 EXE，真实画面及性能待复测。保持 1.4.2，未提交或发布。

## 2026-12-04 菱形斜边 FX 修复测试构建

- 用户授权编译，测试与主程序构建前固定 EXE 进程及独占检查均通过。cargo test --release --offline --no-run 成功（72 秒）；图层 FX 定向回归 9 项全部通过，包含跨斜边描边连续、文字本体保留、无矩形角碎片。未运行完整 786 项测试集。
- cargo build --release --offline 成功（79 秒）；target/release/unity_yaml_viewer.exe 文件／产品版本 1.4.2，大小 39665152 字节，SHA-256 42BDE7C5B7DD3477FB8D81CCA330A80BEB02FEDF7290A9B7BA77EF99D70BB2B0；相邻 .sha256 已更新并回读核验。日志 target/diamond-edge-test-build.log、diamond-edge-tests.log、diamond-edge-release-build.log。
- 未启动程序。单单元异形文字斜边真实画面、复杂 FX 及性能待实机复测，多单元与抬高模式限制保持前节所述。未提交、推送或发布。

## 2026-12-04 2×2 菱形无子组绕回的 FX 邻格修正（待构建）

- 用户明确实际场景为 2×2 且关闭子组绕回；上轮邻域修复仅覆盖单单元，未覆盖该场景，用户仍观察到文字描边与投影斜边缺口。
- 异形文字 FX 邻域扩展到多格布局：按当前 Slot 的布局位置映射真实相邻 Slot，读取对应图层原始内容、活动层像素及蒙版；不依赖子组联动、不修改邻格内容，保留文字移动缓存。多处复用同一 Slot 且各处邻接不同的布局仍按首次布局位置合成，抬高模式保持原路径；复杂混合／渐变跨格一致性仍待验证。
- 新增 2×2 无子组联动回归用例，分别检查跨格描边和投影、无错误 Slot 自复制、原始像素不被改动。cargo check --offline --tests 通过（target/multicell-diamond-edge-check.log）；新用例尚未运行，未生成新 EXE。保持 1.4.2，真实场景需复测，未提交或发布。

## 2026-12-04 2×2 菱形 FX 修复测试构建

- 用户授权编译，各次生成程序前均完成固定 EXE 进程和独占检查。初次测试底图仅含一个 Slot，2×2 用例访问第二 Slot 越界；补齐底图为四 Slot 后保留全部断言重新运行。最终图层 FX 定向回归 10 项全部通过，包含 2×2 关闭子组绕回时跨格描边和投影、不复制当前 Slot 及不改变邻格内容。未运行完整 787 项测试集。
- cargo test --release --offline --no-run 最终成功（71 秒），cargo build --release --offline 成功（78 秒）。日志 target/multicell-diamond-test-build-final.log、multicell-diamond-tests-final.log、multicell-diamond-release-build.log；首次失败日志保留供追溯。
- target/release/unity_yaml_viewer.exe 文件／产品版本 1.4.2，大小 39781888 字节，SHA-256 9C7FBD092FE956DC323166ADE20CE58D7CD3728EF6C6FC0E7059859F0C54BD6D；相邻 .sha256 更新并回读核验。未启动程序，用户截图中的真实 2×2 斜边画面及性能仍待实机复测；未提交、推送或发布。

## 2026-12-04 用户确认 2×2 菱形 FX 修复通过

- 用户反馈测试通过、已经正常：当前 1.4.2 测试构建在 2×2 菱形、关闭子组绕回场景下，斜边文字、描边及投影缺口修复实机验证通过。对应产物 SHA-256 为 9C7FBD092FE956DC323166ADE20CE58D7CD3728EF6C6FC0E7059859F0C54BD6D。
- 此结论仅覆盖本轮反馈场景，不扩大为全部异形、多处共享 Slot、复杂混合／渐变或抬高模式验证。保持 1.4.2，未重新构建、提交、推送或发布。

## 2026-12-04 1.4.2 发布文档已准备，等待用户提交

- 用户要求先准备文档，提交 Git 后再通知发布。已新增 docs/releases/1.4.2.md，公开正文保持五条简洁功能更新；构建、限制、校验与发布步骤留在本地发布说明中。
- 当前版本记录增加最终状态入口，保留逐轮历史证据并明确过期的待构建状态；版本索引及 CHANGELOG 补充发布说明链接。README 继续保持能力概览，未加入内部发布状态；本轮未修改嵌入摘要或源码，无需重建。
- 重新核验当前 EXE：1.4.2，39,781,888 字节，SHA-256 9C7FBD092FE956DC323166ADE20CE58D7CD3728EF6C6FC0E7059859F0C54BD6D，与用户通过产物一致。关于摘要七语言各三条，默认两版 1.4.2／1.4.1，旧版默认收起，静态核对通过。
- 后续仅在用户提交后通知发布时继续：核对最终提交包含本轮全部源码和文档（特别是新文件 drawing_colors.rs 与发布说明），核对候选哈希，按主程序渠道发布 v1.4.2，附件 UnityYAMLViewer-v1.4.2-windows-x64.exe，上传后核验大小和 GitHub SHA-256。公开正文仅使用发布说明的功能五条，不上传重复校验附件，不修改 PS 插件渠道。
- 当前未暂存、提交、推送、创建标签或 Release；不将文档准备或用户测试通过视为已经发布。

## 2026-12-04 v1.4.2 已正式发布

- 用户完成提交并明确授权发布；开始时工作区干净，本地 HEAD 与远端 master 一致，为 8112989a5d535fddba4a8140f59c64cd7996bb97。未重建，直接使用用户已通过测试的 EXE。
- GitHub Release ID 468741027，标签／显示标题 v1.4.2，正式版 draft=false、prerelease=false，已核验 Latest；北京时间 2026-12-04 13:44:05 发布。地址 https://github.com/EkyoZZ/UnityYAMLViewer/releases/tag/v1.4.2 。独立核验标签指向上述用户提交。
- 唯一附件 UnityYAMLViewer-v1.4.2-windows-x64.exe，附件 ID 830680346，大小 39,781,888 字节，GitHub SHA-256 9c7fbd092fe956dc323166ade20ce58d7cd3728ef6c6fc0e7059859f0c54bd6d，与本地已测试文件一致。未上传重复校验附件。
- 公开正文仅为用户认可的五条更新，已回读对照；PS 插件 ps-v0.1.0 状态核验未变，未修改插件清单。发布元数据存于 target/v1.4.2-release-*.json。
- 已回填发布说明、版本记录、版本索引及 CHANGELOG。发布后文档变更保留本地，未暂存、提交或推送；源码及嵌入摘要未改变。

## 2026-12-04 / 1.4.3 Clip 批量优化、报告与 CLI

- 升级主程序 1.4.3，PS 插件保持 0.1.0。文件菜单批量工具及 clipopt 共用 animation_workspace/batch.rs，支持多个 .anim、同 FBX 多 Clip／Take、多个 FBX，以及单文件／多文件／目录混合输入；新目录输出副本及 report.json／report.csv。
- CLI 及七语言“指令查看”MD 已更新，完整语法／字段／限制见 docs/command-line.md 和 docs/versions/1.4.3.md。
- cargo check --offline --tests 通过（target/v1.4.3-batch-check.log）；新增测试仅编译、尚未执行。未生成 EXE、提交、推送或发布。后续生成测试程序／EXE 需按 AGENTS 先获得明确授权并检查目标进程／固定 EXE 占用。
- 运行待验证：多 Take 与 Unity 拆分 Clip、导出 .meta 新 GUID、GUI／CLI 实际处理和退出码、报告计数、七语言及关于历史折叠。批量暂不提供原位覆盖、取消或逐 Clip 选择／姿态对比；单 Clip 原有流程保留。

## 2026-12-04 / 1.4.3 批量优化改为原位替换

- 用户纠正保存语义：批量 .anim／FBX 必须原位替换。现默认原位处理，不创建备份，无减键不重写；GUI 执行前取消在左、确定在右，CLI 默认直接原位执行，--in-place 可选。
- 临时文件独占创建、同步与读回，覆盖前重新核对源及 .meta；元文件和 GUID 不动。报告另存，--report-dir 可选且为新目录，默认工作目录时间戳目录；--output 仅作报告目录别名。此前本轮“资源副本输出／移除 GUID”说明已被此方案取代。
- 七语言 CLI MD、README、关于摘要和当前版本记录同步。cargo check --offline --tests 通过（target/v1.4.3-batch-inplace-check.log）；未运行测试／GUI／CLI，未生成 EXE 或发布。

## 2026-12-04 / 1.4.3 已授权构建与 CLI 验证

- 用户明确授权编译，进程与固定 EXE 独占检查通过后执行。批量常规测试 4 项通过；本地真实 FBX 定向 1 项通过；动画相关回归 19 项通过、2 项默认忽略（包含前述常规用例，不能相加）。未跑完整 792 项集。
- Release 构建成功（target/v1.4.3-release-build.log，1 分 33 秒）。产物 target/release/unity_yaml_viewer.exe，文件／产品版本 1.4.3，39,824,384 字节；SHA-256 D81BE376F8C0B6880335D4FF7552F9FAE4174DC6986170D4E42031A9915FA885。相邻 .sha256 已核验，元数据 target/v1.4.3-build-verification.json。
- 成品 CLI 7 场景通过，退出码 0/0/0/0/1/2/0。覆盖单文件空格路径、多文件含两个 FBX／拆分 Clip、目录递归及默认报告、无变化不重写、失败继续、非法参数、帮助。源路径原位、元文件哈希、前后大小、CSV 均核验。详情见 target/v1.4.3-cli-smoke-20261204-142032/smoke-results.json 与各报告。
- 本地 GUI 未启动，用户界面／Unity 重导入／复杂多 Take 和性能仍待验证。未提交、推送、发布。

## 2026-12-04 / 1.4.3 Clip批量优化独立窗口（待重建）

- 批量工具改用 native_window::Window 原生窗口；确认弹层放在子窗口上下文，固定 ID，菜单重开唤醒。关闭保留任务与输入、清除未执行确认。
- 文件菜单最下方入口“Clip批量优化”，窗口同名，去掉中文空格及省略号。关于七语言同步。版本不变，cargo check --offline --tests 通过；本增量尚未编译 EXE／实机验证。

## 2026-12-04 / 1.4.3 目录树、实时进度、时间轴和导出（增量待构建）

- batch 拆分 tree／ui／preview 模块；独立目录根、目录先文件后，按需后台扫描。工作线程流式发送阶段与逐文件事件；当前文件高亮／展开定位，右侧虚拟列表追加结果，单选源文件显示只读时间轴并支持 Clip 切换。
- 模型动作区新增“批量优化”，去重加入已加载动作并打开批量工具。默认原位，另存模式可选；勾选“输出到其他目录”后 ... 选目录，下一行显示实际目录，缺失时红字并禁用开始。导出不改源，带序号防覆盖，副本元文件去 GUID。
- CLI 新增 --export-dir，不改变默认原位或 --output 报告别名。文档／七语言摘要同步。cargo check --offline --tests 通过（target/v1.4.3-batch-tree-progress-check.log），新测试未运行；当前 EXE 尚不包含本增量。

## 2026-12-04 / 1.4.3 最终构建：树状批量工具＋悬浮关闭

- 当前产物 target/release/unity_yaml_viewer.exe，文件／产品版本 1.4.3，40,151,552 字节；SHA-256 520908F746A679E8DC974D25EA335AF34890D6B094F815E884C151C602980119。相邻 .sha256 及 target/v1.4.3-build-verification.json 已更新。最终日志 target/v1.4.3-floating-close-release-build.log（1 分 25 秒），此前所有 EXE 哈希不再代表当前固定路径。
- 当前包含：独立 Clip批量优化窗口、目录树／目录优先、当前文件高亮定位、流式日志、单选只读时间轴、动作区添加、默认原位／可选另存及目录缺失红字；悬浮穿透保留 X，菜单末行设置关闭键、默认 Ctrl+Q，自动保存，Windows 悬浮存在期间全局注册并报告冲突。
- 批量常规 7 项通过，真实 FBX 额外 1 项通过；视频 9 项通过。批量成品 CLI 7 个原位场景＋3 个导出场景通过，结果 target/v1.4.3-cli-smoke-20261204-151108；最终 EXE help 冒烟通过。未跑完整 798 项集，原生 GUI 与全局按键实机待用户验证。
- Ctrl+Q 源码默认、当前录屏配置及 Windows 临时注册未发现冲突；检查记录 target/v1.4.3-ctrl-q-conflict-check.json。未启动 GUI、提交、推送、发布；版本维持 1.4.3，PS 0.1.0。

## 2026-12-04 / 1.4.3 拖放与绿色默认提示（待重建）

- Clip批量优化窗口可混合拖入目录／多个 .anim／FBX，按目录优先去重加入独立根；当前批次快照不变，运行中添加用于下一批。子窗口消费自身拖放，悬停提示可接收类型。
- 默认原位提示改为绿色“默认原位替换”，七语言同步。cargo check --offline --tests 通过（target/v1.4.3-batch-drop-check.log），新测试未执行，原生拖放待验证。固定 EXE 正在运行（检查时 PID 34772），本增量未重建。

## 2026-12-04 / 1.4.3 批量工具布局调整（待重建）

- 报告／跟随行移到输出设置上面，开始按钮独立固定右上并放大，启用绿色、禁用灰色。三个添加／清空按钮改在左栏待处理文件标题上方。
- 维持 1.4.3，cargo check --offline --tests 通过（target/v1.4.3-batch-toolbar-check.log），实际布局待重建验证。此前拖放与绿色默认原位提示一并待重建。

## 2026-12-04 / 1.4.3 拖放＋布局增量已构建

- 用户再次授权后复查进程和固定 EXE 占用通过。批量定向 8 项通过、1 项默认忽略（target/v1.4.3-batch-drop-tests.log）；Release 1 分 24 秒成功（target/v1.4.3-batch-layout-release-build.log）。
- 当前固定 EXE：target/release/unity_yaml_viewer.exe，版本 1.4.3，40,030,720 字节，SHA-256 06363070961A51A69AF6075B33D3F3A95444C9555A11DD9CF9A7F96C4AF66315；.sha256 及 target/v1.4.3-build-verification.json 已更新。此前固定路径的哈希均已过期。
- 包含目录／文件拖放、绿色默认原位提示、报告行在输出行上方、右上放大开始按钮（绿色／禁用灰色）、左侧添加／清空按钮，以及之前的悬浮视频关闭功能。成品 CLI help 通过，GUI 未启动，实际拖放与布局待用户验证。未提交、推送或发布。

## 2026-12-04 / 批量窗口排版再次调整（待重建）

- 顶行：报告位置＋跟随在左，误差阈值＋开始按钮在右；第二行报告路径，后续为输出设置及目录／警告。
- 左栏两行操作：添加文件／添加目录；递归扫描子目录／清空列表。保持绿色默认原位提示、开始按钮绿色／禁用灰色。
- cargo check --offline --tests 通过（target/v1.4.3-batch-toolbar-order-check.log），1.4.3 版本不变，当前固定 EXE 尚不包含本次增量。

## 2026-12-04 / 时间轴布局与空动画灰显（待重建）

- 时间轴标题／文件名同一行，动作下拉移至播放工具栏首项。空 Clip 不绘制空白控制／网格，显示“没有可预览的时间轴”，多 Clip 保留切换。
- 后台按需读取确认整文件无可预览关键帧后树中灰显保留，不自动过滤；当前 Clip 为空但其他有效不整体灰显。损坏格式保持错误，处理状态仍按真实优化结果判断。
- 七语言摘要／提示同步；cargo check --offline --tests 通过（target/v1.4.3-batch-timeline-layout-check.log），新增用例尚未运行，当前 EXE 尚不包含本次及前一次排版增量。

## 2026-12-04 / 1.4.3 最新排版与空状态已构建

- 授权及占用复查通过后执行。animation_ 定向 24 项通过、2 项默认忽略（target/v1.4.3-timeline-layout-tests.log）；Release 1 分 24 秒成功（target/v1.4.3-timeline-layout-release-build.log）。未跑完整 800 项集。
- 当前 target/release/unity_yaml_viewer.exe：版本 1.4.3，40,093,696 字节，SHA-256 466B04237ADAC7C9CD518501F92A8D23E1744436E6FB009131FD1DA9B7731F39；.sha256 与 target/v1.4.3-build-verification.json 已更新，旧固定路径哈希过期。
- 包含最新顶部／左栏排版、时间轴标题与文件名同行、动作下拉与播放控件同栏、整文件无可预览键时灰显保留和当前空 Clip 提示；此前拖拽、导出与视频关闭功能保留。成品 CLI help 通过，GUI 未启动，实际交互待用户验证。未提交、推送或发布。

## 2026-12-04 / 顶栏左右整块布局（待重建）

- 左侧完整纵向块：报告按钮／跟随、报告路径、输出选项及地址／警告；右侧独立误差阈值＋开始按钮。消除报告按钮下方由 44 点开始按钮撑出的空白。
- cargo check --offline --tests 通过（target/v1.4.3-batch-toolbar-blocks-check.log），版本 1.4.3 不变，本增量未生成 EXE／实机验证。

## 2026-12-04 / 批量时间轴去播放控件（待重建）

- 批量工具只做关键帧／曲线查看，没有模型预览，移除播放／循环／时间滑块；标题、文件名与动作下拉同一行，保留手动定位与缩放滚动。共用时间轴拆出 show_grid，其他模型播放入口保持原有控件。
- cargo check --offline --tests 通过（target/v1.4.3-batch-static-timeline-check.log），保持 1.4.3，未生成新 EXE。用户另提确认弹窗需核对 AGENTS；当前文档仅要求取消在左确定在右，现有弹窗已符合，等待明确其余调整意图。

## 2026-12-04 / 批量覆盖确认弹层按用户明确布局修正（待重建）

- 用户澄清保留现有弹层、不用独立原生窗口；标题／说明／按钮组居中，按钮放大，取消仍左、确定仍右。
- cargo check --offline --tests 通过（target/v1.4.3-batch-confirm-layout-check.log）。本次弹层、去播放控件及此前顶部左右块排版均尚未重建；版本维持 1.4.3。

## 2026-12-04 / 结果着色、文件大小单位及总耗时（待重建）

- 结果流：文件名蓝，前值红，后值绿；大小／变化量格式化为 B／KB／MB／GB，报告原始字节字段不变。进度旁显示实时总耗时，工作线程结束时冻结，下一批重置。
- 七语言摘要与文案同步，cargo check --offline --tests 通过（target/v1.4.3-batch-result-colors-check.log）。连同前述顶部紧凑左右块、去播放控件、确认弹层居中大按钮，当前固定 EXE 尚不包含这些增量。

## 2026-12-04 / 最新界面增量已构建

- 授权及占用检查通过，animation_ 定向 24 项通过、2 项默认忽略（target/v1.4.3-result-ui-tests.log）；Release 1 分 26 秒成功（target/v1.4.3-result-ui-release-build.log）。
- 当前 target/release/unity_yaml_viewer.exe：1.4.3，39,989,760 字节，SHA-256 6AAC05E418F28A8060B8282EDF59AA18A3B6F064FB0311D2E97DE2A997B87598；.sha256／target/v1.4.3-build-verification.json 已更新，旧哈希过期。
- 包含紧凑左右设置块、静态时间轴去播放且标题同行、居中大按钮弹层、结果流蓝文件名／红前值／绿后值、KB／MB 等界面单位和总耗时。报告原格式保留，成品临时 CLI 核验 schema／字段及原始字节通过（target/v1.4.3-report-units-20261204-162627）。
- GUI 未启动，实际排版／颜色／耗时仍待用户测试，未提交／推送／发布；PS 插件 0.1.0 不变。

## 2026-12-04 / 原位优化后模型动作自动刷新（待重建）

- animation_workspace/revisions.rs 提供进程内多观察者通知；批量仅成功原位有变化时发布，单独 FBX 原位保存同样发布。另存／无变化／失败不触发。
- 模型当前动作和时间轴按版本失效并重新读取，保留当前选择、时间和播放／暂停；未选动作下次选择读新文件。丢弃旧渲染结果，旧单独草稿／比较／覆盖确认失效并提示。当前模型本体变动时重建资源缓存。
- 新增多观察者、旧草稿失效与状态保留测试代码，cargo check --offline --tests 通过（target/v1.4.3-action-auto-reload-check.log）；尚未运行新测试或生成 EXE。GUI 外 CLI 改动不作为文件监控处理。

## 2026-12-04 / 1.4.3 自动重载增量已构建

- 用户授权后占用复查通过。animation_ 定向 25 项通过、2 项默认忽略；自动重载专项 1 项通过。日志 target/v1.4.3-auto-reload-animation-tests.log／v1.4.3-auto-reload-model-test.log。未跑完整 802 项集。
- Release 1 分 21 秒成功（target/v1.4.3-auto-reload-release-build.log）。当前 target/release/unity_yaml_viewer.exe：版本 1.4.3，40,037,888 字节，SHA-256 94D2ECFF2881CE57314E1F7F88923704CF0EC68C666B1BE393187D9BE100AD31；.sha256 和 target/v1.4.3-build-verification.json 已更新，旧固定 EXE 哈希过期。
- 已包含 GUI 原位保存后相关动作／时间轴自动刷新，保持当前播放状态／时间，旧草稿／对比与过期任务失效。另存不改变源引用。CLI help 成品检查通过，GUI 未启动，实机待验证；未提交／推送／发布。
- 此前目录删除问题已由用户确认资源管理器 F5 刷新后恢复，未归因软件引用泄漏，也未做相关代码修改。

## 2026-12-04 / 输入列表关键帧总量与大小预读（待重建）

- 新增 batch/info.rs：单个后台读任务与缓存队列，文件名后显示关键帧数／文件大小，读取及失败状态不冒充零。FBX 按唯一 AnimationCurve，.anim 按实际键块，与文件级报告一致。
- 原位用报告 after 值更新，另存仍显示源 before 值；版本校验防止旧读取结果覆盖。共用源替换通知使单独原位保存也刷新列表统计及批量时间轴，批次期间暂停启动新预读，清空列表清缓存。
- cargo check --offline --tests 通过（target/v1.4.3-batch-input-info-check.log），新增测试未执行，原生界面／大目录性能待重建确认。保持 1.4.3，报告 schema 不变，未生成 EXE。

## 2026-12-04 / 用户确认原位与重载通过

- 用户确认此前“原位替换和重载”实机无问题；列表预读计数／大小仍属本轮新增待验证范围。不据此宣称其他流程全部通过或发布。

## 2026-12-04 / 1.4.3 输入统计预读已构建

- 用户授权及占用复查通过。animation_ 定向 26 项通过、2 项默认忽略（target/v1.4.3-input-info-animation-tests.log）；Release 1 分 28 秒成功（target/v1.4.3-input-info-release-build.log），未跑完整 803 项集。
- 当前 target/release/unity_yaml_viewer.exe：版本 1.4.3，40,051,200 字节，SHA-256 4F0BDD8D46327CAD9F59CA6A871224EEFB60DC5003C780F5635CAF862685BF28；.sha256 与 target/v1.4.3-build-verification.json 已更新，旧固定路径哈希过期。成品 CLI help 通过。
- 文件名后预读键数／大小、优化后更新、过期结果保护已包含。用户确认此前原位保存／重载通过，新列表预读待实机确认；GUI 未启动，未提交／推送／发布。

## 2026-12-04 / 输入统计后缀精简（待重建）

- 文件名后从“数量 关键帧 · 大小”改为“数量 · 大小”，不改计数或报告。cargo check --offline --tests 通过（target/v1.4.3-input-info-label-check.log），未重建 EXE。

## 2026-12-04 / 输入统计分色（待重建）

- 数量蓝色、大小绿色、分隔符弱色；文件名维持处理状态色与选中高亮。与去掉“关键帧”文字的增量一起待重建。
- cargo check --offline --tests 通过（target/v1.4.3-input-info-colors-check.log），未生成新 EXE，报告不变。

## 2026-12-04 .utvbox 影视工程

新增 src/tvbox.rs、src/tvbox/runtime.rs、src/tvbox/bootstrap.cjs 与 Node 协议测试。文件菜单“新建影视项目…”创建独立页签，关联组新增 .utvbox；项目接入 main/Assets，网络页签保留 JS 服务生命周期。仅 CatPaw Node 服务，打开时刷新并回退校验缓存；导航页走 Chrome UA 自动发现 JS 订阅，未内置源。新建拒绝覆盖、自动保存校对磁盘快照。Node 组件下载入口在工程“订阅设置”，也可手选 22+。

已完成 cargo check、cargo check --tests（仅检查）、Node 两项测试和真实 JS 服务的 96 站点 /config、初始化及首页响应验证；界面、实际媒体播放、文件关联和组件下载端到端仍待测试。随后用户明确授权编译，已构建新版 EXE；未提交或发布，保留工作区其他已有修改，版本保持 1.4.3。版本记录和七语言关于摘要已更新，默认两版展示索引未改。

### .utvbox 授权后构建结果

- 编译前 Get-Process 与固定 EXE 独占读写检查通过；Release 定向 Rust 测试 3 项通过，Node 测试 2 项通过，Release 构建 1 分 24 秒成功。
- target/release/unity_yaml_viewer.exe：1.4.3，40,615,424 字节，SHA-256 C627C64E201D823570C49A68A3F378F6C6181F7F4FF6634FF7365823E4800BC7。.sha256 回读通过，target/v1.4.3-build-verification.json 和 target/utvbox-build-verification.json 已更新，旧固定路径哈希过期。
- 本轮未启动桌面程序；界面、默认关联、Node 下载按钮与真实影片播放待实机测试。日志位于 target/utvbox-{check-tests,tests,release-build}.log。

### TvBox 测试反馈：后台刷新与紧凑卡片

本轮源代码已包含“新建TvBox”、顶部状态与右侧搜索、去加载转圈、成功后原子切换订阅服务与列表、失败保留既有内容／浏览状态，以及 2:3 等比居中裁切的圆角海报、内嵌片名和评分。用户 HTTP 原地址加载截图已证明站点／分类／海报可取。cargo check --tests --offline 通过，新增裁切及失败保留测试仅检查编译；当前固定 EXE 尚不包含这些后续调整，用户尚未再次授权本轮生成 EXE。版本仍为 1.4.3，未发布。

- 后续同轮调整：左侧站点栏改为分类前“站点：当前名称 ▾”多列弹层，默认 4 列／窄窗口 3 列，上方即时模糊筛选名称或标识，失败保留当前站点；海报区扩展到完整宽度。七语言与指南／版本记录同步，check --tests 通过，仍未重新构建 EXE。

### TvBox 剧集及搜索建议待构建

新增 src/tvbox/episodes.rs、search.rs；稳定剧集播放页签复用原网络播放器，数字选集、自动下一集及按站点＋剧集 ID 独立持久化跳过设置。实际开始播放才更新最近历史，卡片显示站点、上次集数及删除按钮，长片名最多三行。搜索聚焦展开建议面板，历史／源热词／热门分类推荐均为自适应宽度文字按钮。采用用户确认的蓝紫电视机图标，资源 3 与专用 ProgID，图标源生成脚本及多分辨率 PNG 已加入。当前 EXE 尚未包含这些调整；用户已授权构建，但检测到占用后仍须关闭程序并再次确认。新版本号不变，未发布。

### 本轮功能收尾与重新授权构建

TvBox 新增跨站并发搜索、当前来源优先、左侧来源筛选、带来源海报；所有海报列表虚拟行渲染并滚动追加分页、去重及空页停止、失败重试、4 图片并发／200 纹理 LRU。详情改为海报＋元数据／限高简介、快速聚合搜索、线路按钮／每 40 集分段和真实集号识别。韩小圈播放 500 已复现为源端 message，界面已能显示该原因，未声称源端修复。图标采用用户确认版本，注册能力映射及资源 3 已接入。

悬浮视频 Ctrl+Q 改为可配置“老板键”，双向最小化暂停／还原位置与状态，保留 × 关闭；旧 close_hotkey 配置迁移 boss_hotkey。用户最后确认已关闭程序并授权直接构建，重新检查无目标进程，固定 EXE 独占访问通过。当前进入定向测试／Release 构建阶段，结果待后续核验记录。版本不变 1.4.3，尚未发布。

### 本轮测试包已生成（2026-12-04）

- Release 构建通过，版本保持 1.4.3；TvBox 16 项、老板键 11 项、文件关联 2 项 Rust 定向测试通过，Node 订阅协议 2 项通过。新增站点缓存合并及海报等比居中裁剪测试通过。
- 产物：target/release/unity_yaml_viewer.exe，41094656 字节；SHA-256：DC6EC24AC180CE89852120EACF39CCB974383AF6830D7B6E99E50471E3D949C3。校验记录已更新；无发布、无上传。
- 测试包包含以上 TvBox、老板键与站点保留调整；真实影片播放、Windows 默认图标、窗口恢复及界面交互仍待用户实测。


### 详情与播放栏固定布局、收藏同步

- 详情页“返回列表／收藏”固定顶部，显示方式与跳过片头片尾设置横向换行并固定底部；影片信息及选集中间区域独立滚动。播放页选集栏可用矢量箭头收起／展开，收起释放视频宽度；原全屏／窄窗口选集菜单保留。
- 播放选集区域占满栏宽，名称及编号模式的滚动条均固定右侧。右侧设置固定底部，窄栏按组换行；每部剧独立设置及即时保存保持原逻辑。
- 详情与播放页均提供绿色收藏／红色取消收藏文字，播放页在站点旁操作，写入同一工程；收藏卡片顶部显示站点来源。收藏与历史右上角统一使用 23×23 红底白色矢量叉，与来源标签等高，分别取消收藏或删除历史，不触发播放或影响另一种记录。
- TVBox 播放入口继续不记录最近打开，并在 URL／文件记录入口追加来源检查，防止活动 TVBox 播放地址进入最近列表；工程文件仍记录，工程内观看历史不变。此前已经写入且无法确认来源的 URL 不自动清理。
- cargo check --tests --offline 通过（最终红色背景仅为常量调整）；当前版本保持 1.4.3，尚未重新生成 EXE，实际界面、缩放布局和收藏联动待验证。

### 网络播放缓冲等待、慢源提示及播放列表布局统一

- 旧播放管线音频队列约 0.3 秒、视频按播放时钟读取，容易在网络抖动时反复欠载。新增独立的有界预读，等待期间仍读取数据；音频恢复储备约 1.5 秒、播放队列最多约 2 秒，另有最多 24 个 0.1 秒 PCM 预读块；视频预读目标约 2 秒／最多 120 帧，按解码帧大小限制队列约 64 MiB（单帧超过预算时至少容纳 1 帧，另有少量在途／显示帧）。实际时长受分辨率与格式影响，并非一分钟缓存。
- 网络预读不足时保留最后画面、中央显示转圈，同时暂停音频输出、视频呈现及无音频播放时钟；音画都满足恢复储备后共同继续。手动暂停与缓冲分别记录，补齐缓冲不会取消用户暂停。结束的短尾段允许正常排空，防止因不足目标长度永远等待；等待期间不触发原 8 秒画面停滞重启，避免反复丢弃已积累的数据。
- 播放请求有效时，持续缓冲约 8 秒或 30 秒内 3 次缓冲，提示“当前视频源加载较慢，建议更换其他视频源。”，约 5 秒消退，提示间隔至少 30 秒。只根据缓冲行为判断，不因单独的 0 KB/s 报警；用户暂停清除当前等待统计和提示。
- TvBox 普通窗口改用播放器内部侧栏预留，底部播放控制栏／时间轴占满可用窗口宽度；全屏改为与播放列表一致的右侧半透明圆角选集面板、矢量收起箭头和控制栏显隐，支持面板宽度与全屏高度拖拽，不再使用右上角选集菜单。编号／名称切换置于列表上方，名称按钮铺满栏宽；播放侧栏去掉站点名称，收藏按钮接在影片名之后，底部跳过设置保持固定。
- 播放列表和 TvBox 在窄窗口／悬浮窗中提高面板可用宽度，避免沿用三分之一宽度导致控件截断。返回页签／退出全屏统一使用用户参考的实心回弯矢量箭头。
- 一分钟压缩数据预读／分片缓存尚未实现，不能通过扩大解码帧队列宣称已支持；源持续带宽低于影片码率时仍需换线路。暂无真实网络、声画同步或悬浮界面运行验证。
- 新增有界队列、短尾段排空、恢复储备、用户暂停不被自动续播覆盖、音视频联合恢复及暂停不报警等测试；cargo check --tests --offline 通过，测试源码已编译检查，未执行新增测试或生成 EXE。当前仍为 1.4.3，待用户授权新测试包构建后运行验证。

### 缓冲与布局测试包构建完成（2026-12-04）

- 用户明确授权编译后检查无运行主程序，固定 EXE 独占访问通过；Release 构建成功，文件／产品版本均为 1.4.3。
- Rust 定向测试共 60 项通过：缓冲 6、播放器回归 23、TvBox 16、悬浮／老板键 11、网络视频 2、文件关联 2；Node 订阅协议 2 项通过。
- 产物 target/release/unity_yaml_viewer.exe，41136640 字节，SHA-256：A78F843504BA165FEF3D5E69275169F2539A6299F0EB04ACBA99C160D845BEAC。校验及产物记录已更新，未上传／发布。
- 本测试包已包含本轮布局、收藏、来源标签、浏览恢复、HLS 扩展名、缓冲／慢源提示及返回图标调整。真实网络播放、音画同步、窗口缩放和悬浮界面仍待用户验证，不以单元测试代替实机验证。


### TvBox 主页推荐、搜索返回与加载反馈

- 搜索侧栏“全部显示”右侧新增“返回影视”，取消未完成搜索／详情请求并恢复搜索前的站点、分类、页码及已有列表，保留相同列表滚动标识；工程的可选 last_browse 字段保存上次浏览状态，重开工程后无内存列表时重新加载对应分类。连续搜索不覆盖原返回目标。
- 来源标签改为直接绘制左对齐文字，底框跟随实际文字宽度收缩；超出卡片可用宽度时单行省略，悬停显示全称，收藏／历史仍给红色删除按钮留位置。
- “首页”改为“主页”，优先复用当前 JS 订阅中 /spider/baseset/ 提供的豆瓣推荐，保留所选播放站点及其分类；推荐用“豆瓣推荐”标签标识，点击按片名跨站搜索，不再对豆瓣条目请求播放详情。普通播放站点影片保持详情入口。订阅缺少该推荐站点或请求失败时使用本来站点首页，不内置另一个豆瓣接口；不能据此断言影视仓采用相同数据接口。
- 第一排状态区域显示订阅地址解析、校验更新、下载、缓存恢复、服务启动／验证、读取站点和内容／详情等阶段，并显示当前阶段用时；海报、翻页和跨站搜索也有各自后台状态。源码状态通道与最终 ready 通道分开，避免影响服务就绪判断；更新失败保留原服务和列表。
- 站点内容的初始化＋列表＋首页补充共享约 14 秒请求预算，普通前台任务／翻页整体约 15 秒后停止等待，迟到结果不覆盖界面；订阅启动整体前台等待上限 60 秒。Node 安装不套用站点任务限时。站点请求错误显示“加载失败”，订阅任务显示“更新失败”，原因可悬停查看。原单次请求 25 秒串联的等待不再直接累加在普通站点加载中。
- Emoji／彩色 Emoji 留待后续版本，当前未修改字体配置。已确认界面使用系统 Segoe UI／微软雅黑等回退及 egui 自带部分 Emoji，不能宣称完整彩色 Emoji 支持。
- cargo check --tests --offline 通过，Node 订阅协议 2 项测试通过；新增推荐点击转搜索及返回状态恢复测试已编译检查，尚未执行。本轮尚未重新生成 EXE，当前测试版本保持 1.4.3；状态栏、主页推荐与超时表现待实机验证。

### 点击编辑工程标题

- 点击左上工程标题进入单行编辑并全选当前名称，输入即时保存到 .utvbox 的 title 字段；回车、失焦或 Escape 结束编辑，保留已即时保存的修改，不增加确认／应用步骤。空白标题回退为 TvBox，用户标题不翻译；文件名及页签名不随标题修改。
- 沿用工程原有外部修改检查，保存失败仍显示错误，不覆盖外部修改。七语言提示与关于摘要同步，cargo check --tests --offline 通过；尚未重新生成 EXE，实际焦点／输入法及标题编辑交互待验证，版本保持 1.4.3。

### 主页与标题编辑测试包构建完成（2026-12-04）

- 用户明确授权编译后重新检查无运行主程序，固定 EXE 独占访问通过。TvBox 17 项 Rust 测试和 Node 订阅协议 2 项测试通过，Release 构建成功，版本保持 1.4.3。
- 产物 target/release/unity_yaml_viewer.exe，41342464 字节；SHA-256：C10974E64196D5764BF8E60FAFD7C196FC43FDAADA0643041AD43EC144E0448B。校验记录已写入并重新读取核对；未上传／发布。
- 测试包包含主页推荐转搜索、返回影视、标签自适应宽度、启动阶段及用时、站点加载约 15 秒限时、默认 TvBox 与点击即时编辑标题。Emoji 字体未修改。真实订阅、标题焦点／输入法、布局及状态反馈仍待用户实测。


### TvBox 分类缓存、手动停止与本轮界面修正

- 分类列表按工程、订阅地址、站点、分类区分，成功页面按页保存轻量元数据；再次进入先恢复已加载列表及滚动位置，后台刷新对应首个已加载页，后续已加载页保留并去重。刷新失败或异常空结果继续使用缓存；页面缓存不写入 .utvbox，不包含影片文件或完整播放地址。内存最多 16 个分类／24 MiB，磁盘最多 32 个分类／64 MiB，单条缓存最多 8 MiB、4000 条；超过限制淘汰旧项，源仍需可用服务才能重新取得影片详情／播放地址。
- 取消普通站点前台 15 秒硬失败，单次接口保留最多 25 秒、内容链共约 60 秒的自然请求限时；从整次请求开始超过 10 秒后，在状态旁显示“停止加载”。手动停止恢复切换前列表、站点、分类与滚动位置，取消当前结果通道，迟到结果不覆盖界面；请求完成／失败后按钮消失。订阅启动前台最长 60 秒保持不变。
- 实际读取已运行订阅服务确认：/spider/baseset/3/home 是 config-center／扫码配置，/spider/douban/3/home 才返回真实豆瓣推荐和 msearch: ID。修正此前推荐源识别错误，过滤扫码配置功能入口；推荐及 msearch: 条目按片名跨站搜索，所选播放站点优先。
- 详情页剧集默认全部展开，与海报和简介共用中间唯一滚动区域，去掉内层剧集及简介滚动；顶部操作和底部设置固定，底部按实际内容高度测量，避免空白或重叠滚动条。播放页的窄侧栏使用独立纵向片头／片尾设置，随窗口尺寸贴底，普通播放列表底栏同步测量高度，减少与进度条空隙。
- 订阅设置成为与影视／收藏／历史同级的第四个独立页签，不再同时显示原列表。片名在卡片底部居中；顶部来源保持左对齐、随文字宽度收缩，收藏／历史删除按钮改为无边框红色圆底白色矢量叉。
- 媒体信息读取失败时仍预留可展开的选集侧栏，避免箭头有效但无面板。返回图标改为原生曲线网格绘制，避免 SVG 栅格缩放发糊。
- 悬浮窗选集采用独立展开状态，默认收起；展开覆盖窗口中间的视频区域，保留标题栏和播放控制栏，仅显示分段与编号选集，固定编号且不提供切换，不显示标题、线路、收藏、跳过设置。普通页签／全屏保留完整设置与原显示偏好。选择层展开时保持控制栏可见；普通播放列表悬浮选集也简化为编号。
- 补充扩展名缺失的 /m3u8 代理路由及查询参数末尾 .m3u8 播放地址识别，使 HLS 扩展名兼容参数实际应用。本地 FFprobe 夹具验证：.png 媒体分片、无扩展名代理分片默认均被拒绝，使用兼容参数后均成功读取 MPEG-2 视频；记录 target/hls-compat-fixture-verification.json。真实用户线路仍待新包实测。
- 用户截图确认《魔兽世界》的“全屏（窗口化）”模式可正常置顶悬浮播放，仅记录此场景通过，不宣称独占全屏或所有游戏均已验证。
- 新增分类缓存隔离／持久化／容量、分页保留、停止加载与迟到结果丢弃、HLS 地址识别测试，cargo check --tests --offline 已通过。用户已关闭程序并明确授权收尾后直接编译；定向测试和新 EXE 结果在完成后补记。版本保持 1.4.3，未发布；Emoji 留后续版本。

### 分类缓存与悬浮布局测试包已生成（2026-12-04）

- 用户明确授权收尾后直接编译，并确认已关闭程序。构建前重新检查无主程序进程，固定 EXE 独占访问通过；Release 构建通过，文件／产品版本均为 1.4.3。未关闭用户程序或改输出路径。
- Rust 76 项通过：TvBox／缓存 21、HLS／网络输入 3、缓冲 6、媒体预览 23、悬浮／老板键 11、播放列表 12；Node 订阅协议 2 项通过。原生 FFprobe 的 .png 和无扩展名 HLS 分片兼容夹具均通过。
- 产物 target/release/unity_yaml_viewer.exe，41527296 字节；SHA-256：5C14B4A7199791078BE4F73BAD8C8627B0B81CB11A8E4BF0DB367B1E3BA22C50。校验文件已写入并重新读取核对，产物元数据已更新；未上传／发布。
- 本包包含缓存优先与后台刷新、超过 10 秒手动停止、独立订阅设置、正确豆瓣主页、详情统一滚动、贴底设置、圆形删除按钮、居中片名、错误状态可展开选集、简化的悬浮编号选集与清晰返回图标。真实源播放、缓存切换和不同窗口尺寸仍待用户验证；Emoji 未改。

### 修复普通播放列表与 TvBox 悬浮展开卡死

- 用户实测普通播放列表及 TvBox 悬浮选集展开后均卡死，定位为共用 keep_controls_visible：在 Context::data_mut 持有上下文写锁时调用 Context::viewport_id，再次读取同一上下文而死锁；与视频解码／缓存数据无关。
- 提前读取 viewport ID 并构造状态键，进入 data_mut 后只写入已构造数据；两种播放入口共用该修正，保留悬浮选集展开时控制栏可见行为。
- 新增无原生窗口的 egui 回归测试，连续执行展开所用的控制栏状态更新并检查时间记录，使用独立线程＋3 秒接收限时，避免旧死锁导致整个测试进程无限等待。
- cargo check --tests --offline 通过；新增测试已编译检查但尚未执行，也尚未生成新 EXE。检测到固定 EXE 仍在运行（进程 35172），按工程约定未关闭用户程序、未构建或绕过输出路径，需用户关闭后再次确认编译。版本保持 1.4.3，七语言关于摘要已同步；界面实测待验证。

### 页签延迟释放与缓冲测试包核验

- 用户询问并要求编译测试；构建前无主程序进程，固定 target/release/unity_yaml_viewer.exe 独占读写检查通过。Release 构建成功，文件／产品版本均为 1.4.3；未关闭用户程序或改输出路径。
- 产物 41327104 字节，SHA-256：8FF119ED3A25E22BD2700DF625D075303AD396F40F30D21FA05267B033C1FCB8。元数据与本地校验文件已更新；未发布。92 项相关 Rust 测试通过，本机 FFmpeg 压缩输入队列探测通过；真实源播放、五分钟超时、页签组及不同悬浮尺寸仍待用户验证。


## 2026-12-05 v1.4.3 本地最终包

- 用户确认此前问题测试通过并授权最终包。保持主程序 1.4.3、PS 插件独立 0.1.0；未提交／推送／发布。
- 完整常规 Rust 806 通过、31 本地素材／环境依赖默认忽略；Python 32、Node 2、字幕集成检查通过。成品 CLI 3 项通过。日志 target/v1.4.3-final-*。
- 构建前无主程序进程且固定 EXE 独占检查通过，Release 构建 1 分 30 秒。交付文件 target/release/UnityYAMLViewer-v1.4.3-windows-x64.exe；固定构建仍为 target/release/unity_yaml_viewer.exe，二者一致。
- 文件／产品版本 1.4.3，41,446,400 字节；SHA-256 8CE4735A5B504B47A49C598B0B9DB564F52CD46E3DCDB6CDD4A19E0F3359ED13。本地校验文件和最终元数据已核验；公开发布正文已备于 docs/releases/1.4.3.md，仅功能与修复段用于 GitHub 正文。
- 播放缓冲、悬浮选集与页签恢复已有用户确认；最新搜索历史清空／紧凑面板未单独 GUI 实测，外部复杂素材及 Unity 重导入仍保留原限制。正式线上发布需要后续明确指示，不能将本地产物称为已发布。


## 2026-12-05 v1.4.3 已正式发布

- 用户提交并授权发布，工作区起始干净；HEAD、远端 master 与标签同为 1e2bcd789dcc668033f1a3e269c14f49d135129c。复用最终 EXE，不重复编译。
- Release ID 469418019，标题／标签 v1.4.3，draft=false、prerelease=false，Latest=v1.4.3；北京时间 2026-12-05 00:26:45 发布。地址 https://github.com/EkyoZZ/UnityYAMLViewer/releases/tag/v1.4.3。
- 唯一附件 UnityYAMLViewer-v1.4.3-windows-x64.exe，ID 832968496，41,446,400 字节，GitHub sha256:8ce4735a5b504b47a49c598b0b9db564f52cd46e3dcdb6cdd4a19e0f3359ed13；与本地大小、SHA-256 一致。仅上传 EXE，不上传重复校验附件。
- 公开正文只含五条用户功能／修复，PS 插件原发布状态未变。首次回读网络超时后复用已有 Release 和附件重试，最终发布核验通过。元数据 target/v1.4.3-release-published.json。
- 发布后仅回填本地文档，未自动暂存／提交／推送；其他早期“未发布”内容属于历史过程，不代表当前状态。


## 2026-12-07 / 1.4.4 版本准备

- 用户明确要求升级主程序至 1.4.4，主要解决视频播放音画不同步。已同步 Cargo.toml／Cargo.lock、版本记录及索引、CHANGELOG 和七语言关于摘要。
- 本轮未修改播放逻辑，音画同步修复与实机验证待完成；未构建 EXE、提交、推送或发布。PS 插件保持 0.1.0。关于默认展示 1.4.4／1.4.3，旧版默认折叠，重开窗口的实际行为待运行验证。


## 2026-12-07 / 1.4.4 播放问题调查

- 已对照 TVBox-for-Windows PlayerCore：Flyleaf 持续会话、关键帧跳转、最新请求优先。当前程序每次 seek 重开音视频 FFmpeg，重走 1.5 秒启动等待及约 3 秒音频储备；网络帧时间仍依赖帧率推算，不能直接关闭精确 seek 而忽略实际 PTS。
- 已用系统现有 FFmpeg 执行 3 个合成色块转换核对，BT.601／709 及全／有限范围与 GPU 公式最大差 1／255；不是实际 GPU 或用户素材验证。HDR 色调映射缺失、未知色彩矩阵猜测为风险项，偏黄根因尚未确认。已请求用户提供样本路径／地址及对照播放器。
- 详细调查见 docs/versions/1.4.4.md。本轮未修改源码、未编译或发布；版本保持 1.4.4，现有暂存修改保留。


## 2026-12-07 / 1.4.4 本地视频样本分析

- 已读取用户提供《吞噬星空 第241集.mp4》：1080p25、BT.709 tv SDR，本地 1080p 不触发预解码降分辨率，HDR 假设不适用。视频比音频晚起 86ms，需在后续同步修复核对真实 PTS。
- 实际样本当前 YUV scale 输出与原始 YUV 整帧 3,110,400 字节一致。截图左右近似匹配到零起始帧 47／25～29，相差约 0.8 秒，不能当严格同帧；云雾均值差未确认明显暖色偏移。保留用户偏色／模糊反馈，不以单一区域均值否定。
- 披风分析图和数值：target/video-cloak-comparison.png、target/video-sample-analysis.json。详细范围见当前版本记录。本轮仅素材分析，未修改播放逻辑或生成可执行程序。


## 2026-12-07 / 1.4.4 音画同步与跳转缓冲修复源码

- 参考 TVBox 与 Flyleaf v3.10.4 的真实 PTS 调度、缓冲音画对齐、最新 seek 及队列内定位机制，已在现有 FFmpeg 外部解码架构内修复：逐帧真实 PTS 调度、普通播放音频时间戳补齐、两种字幕滤镜保留起始偏移及 seek 余量。
- 首播／重建跳转改为约 0.25 秒联合储备；断流按 0.5／1／2 秒储备逐级恢复，不额外空等 1.5／3／5／8 秒。手动暂停与缓冲分开，有界队列及短尾段排空保留。
- FFmpeg 素材测试 7 项通过，执行 3.288 秒，含用户样本起始 86ms／跳转余量、VFR、延迟音频补静音、HTTP Range、字幕及 YUV／RGBA。最终 cargo check --locked --offline --tests 通过，7.16 秒，仅编译检查；Rust 定向用例尚未执行，未生成测试或 Release EXE。日志 target/v1.4.4-ffmpeg-timing-tests.log、target/v1.4.4-playback-timing-check.log。
- 双语指南及七语言关于摘要同步，默认 1.4.4／1.4.3，实际界面／重开折叠状态待验证。旧暂存修改保留，未提交、推送或发布；版本保持 1.4.4，PS 0.1.0。
- 限制：跳转仍重开两个输入，未移植持续解复用和队列内 seek，不宣称达到 Flyleaf 响应速度；尚无音频设备实际延迟测量。真实 HLS／直播、长时间同步、暂停恢复及听感需要用户授权构建后实测。颜色／缩放问题本轮未改。


## 2026-12-07 / 1.4.4 分片停滞防护；插值保持原样

- 用户反馈参考 TVBox 在家中电脑疑似分片处卡住、后退可恢复，正在重新安装找样本；地址／报错待提供，不能当作本程序已复现。
- 已修复本程序普通播放未接停滞恢复、缓冲状态不检测停滞的问题；共用入口覆盖普通／TvBox／悬浮及编辑。新增缺失轨道 20 秒无数据检测、非正常结束与读取错误恢复；同位置附近自动重连最多 3 次，暂停不自启，首播未解码的格式／组件错误保留原提示。七语言重连上限提示及关于摘要、双语指南同步。
- HLS 支持检测后设置 seg_max_retry=2，旧组件跳过；不设置 reconnect_at_eof。3 项 FFmpeg 本地 HLS 模拟通过，3.648 秒，覆盖一次 503、慢分片、永久失败与有限结束。永久坏分片仍可能被 FFmpeg 跳过，不宣称已修复真实源问题。cargo check --locked --offline --tests 通过，7.30 秒，Rust 用例只检查未执行，无 EXE／发布。日志 target/v1.4.4-hls-segment-tests.log、target/v1.4.4-hls-recovery-check.log。
- 用户明确取消插值统一，原视频／图片采样和预解码尺寸策略均不改；渲染相关文件无差异。后续等具体地址继续复现，原编译需用户明确授权及占用复查的约定仍有效。


## 2026-12-07 / 1.4.4 影视工程默认后缀 .utv

- 用户要求缩短 .utvbox 为 .utv 并兼容旧文件。新建默认 TvBox.utv；统一识别与打开筛选支持两种大小写扩展，旧工程继续原路径保存、格式字段不变、不自动改名。关联列表和 Windows TvBox ProgID／电视图标同时覆盖两种后缀；本轮未修改实际注册表或用户文件。
- README／指南双语、关于摘要七语言、图标预览脚本文字同步。识别／关联与两种后缀保存保护的 Rust 用例仅编译检查，cargo check --locked --offline --tests 通过（5.90 秒），日志 target/v1.4.4-utv-extension-check.log。后续仅调整测试代码缩进，不重复检查。实际文件关联、新建／保存与原生双击待测试包验证。
- 版本保持 1.4.4，PS 0.1.0；未生成 EXE、执行 Rust 用例、提交或发布；原有暂存内容保留。


## 2026-12-07 / 1.4.4 原生影视来源、CMS、过刻及海报收尾

- 用户确认多条启用订阅合并站点统一浏览／搜索；现设置采用 CatPaw JS、CMS / JSON、站点管理、Node.js 卡片，名称／地址／开关自动保存，刷新及网页配置入口移入卡片。支持本地 CatPaw 入口＋伴随配置；纯 CMS 不要求 Node。
- CMS 已接入单 API 和 sites 多站点 JSON（HTTP/HTTPS 或本地 JSON），支持分类／分页／搜索／详情／现有多播放线路和直链；不支持 XML、加密配置、JAR/DEX、普通 JS Spider、网页规则或解析器。参考 tvbox-desktop 的实际支持是 CMS／部分网页规则，并非所有 JSON；本轮未执行其代码或移植网页规则。
- 多来源最多 16 条、每批 3 个准备；保留 legacy ID 迁移，按来源隔离站点身份、后台数据、缓存与播放服务。启用站点在本程序内即时生效；源侧账号／高级配置仍保留网页入口。刷新失败保留已有服务／有效缓存，不丢失旧收藏历史。
- 收藏／观看历史合并为“过刻”，内部页签带数量，保留最近子页签；海报改为 8 并发连接池、可见行＋下一行优先、按行最多 600ms 等待、内存 200 张及磁盘 256 PNG／64MiB／7 天。视频插值保持原样，渲染文件无改动。
- Node 协议测试 4 项通过，1.093 秒（target/v1.4.4-multi-subscription-node-tests.log）。最终 cargo check --locked --offline --tests 通过，5.29 秒（target/v1.4.4-tvbox-final-check.log）；新增 Rust 回归仅编译检查，未生成或执行测试程序。源码完成后只补文档，不重复编译。
- 用户 CMS 样本分类 63／首页详情 20／单详情及剧集 URL 读取成功，t=1 空、t=6 有 20 条；搜索 HTTP 403 验证页，未绕过或验证媒体播放。报告 target/v1.4.4-cms-sample-verification.json。真实布局、海报批次、合并搜索、跨来源保活和播放需要后续授权测试包验证。
- 七语言摘要／新增设置文案与双语用户文档同步，默认关于历史两版及旧版收起不变。版本 1.4.4，PS 0.1.0；未生成 EXE、提交、推送或发布，未改用户工程与注册表。TVBoxForWindows 分片故障暂无复现信息，保留现象记录及通用恢复防护。


## 2026-12-07 / 1.4.4 已授权构建测试包

- 用户明确“可以编译”。编译前及 Release 前无主程序／测试进程，固定 EXE／交付路径独占检查通过；未关闭用户程序或绕过固定输出。
- 初次测试程序编译 58.110 秒；初次影视执行发现 .m3u8 无 flag 误判及小海报放大两处失败，均已修正。增量测试程序编译 21.626 秒。最终 Rust 定向 127 项通过（影视34、媒体64、字幕21、网络3、关联3、本地化2），用例执行合计 6.99 秒／进程墙钟 11.046 秒，未跑全量。Node／FFmpeg 既有相关结果沿用，不重复执行。
- Release 成功，84.165 秒，日志 target/v1.4.4-release-build.log。固定 EXE target/release/unity_yaml_viewer.exe，交付 target/release/UnityYAMLViewer-v1.4.4-windows-x64.exe，文件／产品版本 1.4.4，41,682,944 字节，SHA-256 6E779CB474A0D333E8F199C3A77BAAB165E18587FCCCC4240825A4C76632B658。两份一致，.sha256 回读通过；元数据 target/v1.4.4-build-verification.json，CLI 帮助冒烟 2 项通过。
- 当前测试包包含音画 PTS／缓冲／有限重连、原生多来源设置、CMS 单 API／sites JSON、过刻、海报池缓存及 .utv 兼容旧 .utvbox。视频插值未变。原生界面、真实听感／拖动、长时间 HLS、UTV 双击及真实 CMS 线路待用户测试；样本站关键词搜索403限制保留。
- 未启动 GUI、修改系统关联、提交／推送／发布，PS 0.1.0 未构建。产物核验后仅补文档，不重复编译。


## 2026-12-07 测试产物命名调整

- 用户明确测试仅保留固定 `target/release/unity_yaml_viewer.exe`，只有要求发布 GitHub 时才生成带版本号的 EXE。已写入 AGENTS.md。
- 已移除本轮额外复制的 UnityYAMLViewer-v1.4.4-windows-x64.exe 及其 .sha256；固定 EXE、相邻校验文件、核验记录和历史 1.4.3 发布包均保留。核验记录的当前交付路径已改为固定文件，前文版本副本记录仅表示清理前的构建过程。
- 本轮只调整产物及文档，程序内容与 SHA-256 不变，不重新编译或重复测试。

影视搜索调整：重新打开工程默认主页，搜索旁 × 清空当前搜索但保留历史；源码与文档已更新。此轮尚未重新编译 EXE，现有测试包不包含该修改。

搜索历史支持逐条 × 删除并自动保存，保留清空历史。

网络跳转：缩短重复探测预算，HLS 4 项通过（4.896 秒）；仍重开双 FFmpeg，无持久解封装／队列复用，真实提速待验证。播放地址入口已加悬浮及复制。尚未重新生成 EXE。

本轮新增：名称剧集多列截断、独立站点管理、订阅一行短名称＋伸缩地址并隐藏成功状态、有限重新解析同集并保留进度／暂停、重试刷新地址、1–4 倍变速保调及媒体时钟映射。源码检查和 FFmpeg 素材验证见 docs/versions/1.4.4.md。用户已授权编译，进程与固定 EXE 占用检查通过；待实际构建记录。

### 本轮固定测试包

- Release 编译成功，85.072 秒；构建前再次确认无主程序／测试进程、固定 EXE 独占通过。保留现有警告，共 15 条。
- 当前固定产物 target/release/unity_yaml_viewer.exe，文件／产品版本 1.4.4，41,735,680 字节；SHA-256：050AD020BEB7F5433E801476042B97D5937979ED2965396FE9AEBBCD5F709861。相邻 .sha256 已更新，记录 target/v1.4.4-round2-build-verification.json。未生成版本号 EXE。
- 成品 clipopt --help、pngopt --help 两项 CLI 冒烟通过，不打开 GUI。此前构建记录仅描述旧测试包，当前以本节及 round2 核验记录为准。
- 本地用户测试包，未正式发布；未提交、推送或修改注册表。原生布局、真实源过期恢复、拖动响应与设备端倍速音画同步仍待实测。

站点管理新增铺满宽度与右侧滚动条、自适应最多四列；标题和搜索同排居中，长名称／来源截断加悬浮全文。本轮源码尚未重新生成 EXE，原生布局待用户测试。

## 网络波动与参考播放器缓冲核对（仅调查，未调整）

- 用户反馈：当前测试暂未再发现音画不同步，但网速波动时有播放一会儿卡一下。该反馈不等于完整同步验证通过，当前版本保持 1.4.4。
- TVBoxForWindows 当前 csproj 指定 FlyleafLib 3.10.4；PlayerCore 未覆盖 BufferDuration / MinBufferDuration，核对该标签 Engine/Config.cs：压缩包预读默认 30 秒（30*1000*10000 ticks），起播／恢复最低储备 0.5 秒（500*10000 ticks）。这是上限和门槛，不表示每次起播都等 30 秒，也不保证实际已取得足量数据。
- 我们当前应用层已解码视频预读：最多 2 秒／120 帧／64 MiB 取最小；起播 0.25 秒，连续断流后的目标 0.5→1→2 秒。完整 1920×1080 YUV420、25fps 时 64 MiB 约容纳 21 帧／0.84 秒；完整 4K 同条件约 5 帧／0.2 秒。实际输出会随缩放和格式改变，不能将源分辨率直接当成帧队列分辨率。门槛还受实际容量限制。
- 另有兼容 FFmpeg 下 512 包输入预读，以及独立 PCM 队列；512 包没有稳定的秒数含义，不能把上述解码帧时长声称为整个播放器全部缓冲。当前没有参考播放器式按媒体时长管理的 30 秒压缩包缓存。
- 差异支持“抗波动余量不足”的可能性，尚未实测用户具体源，持续平均带宽不足或源服务器慢仍可能导致卡顿。合理后续方向是保留短起播门槛、扩大后台压缩包／HLS 分片预取至约 20–30 秒并设置字节上限，而非将原始图像帧简单增至 30 秒（1080p25 YUV420 约 2.17 GiB，4K 约 8.69 GiB）。该方案未实现，不宣称已改善卡顿。
- 来源：https://github.com/blueberry2568/TVBox-for-Windows/blob/main/windows/TVBox.Windows/TVBox.Windows.csproj ；同项目 Player/PlayerCore.cs ；https://github.com/SuRGeoNix/Flyleaf/blob/v3.10.4/FlyleafLib/Engine/Config.cs 。本轮仅源码核对、计算与记录，未修改播放行为、未构建、未重复测试。

本轮新增约30秒时间优先 HLS 分片磁盘预取、缓存窗口随进度清理及6项回归源码；另有搜索SVG清除、倍速上展／开关、返回后移、悬浮剧集面板限宽高贴右。特殊HLS与其他协议不保证30秒。用户已关闭占用并再次授权编译，等待本轮定向执行及固定EXE构建记录。

### 当前固定测试包（时间优先缓存）

- Release 构建成功，97.287 秒；构建前再次确认主程序／测试进程均未运行，固定 EXE 独占通过。保留既有警告，共 15 条。
- 固定程序 target/release/unity_yaml_viewer.exe，文件／产品版本 1.4.4，41,843,200 字节；SHA-256 2EEACC3AFF96DBCAC583EF147AF52E00FE61C7419AEA3B19977FC56D1B3A3C9C。相邻 .sha256 回读通过。未生成带版本号 EXE。
- 成品 clipopt --help、pngopt --help 两项 CLI 冒烟通过；未打开 GUI。元数据 target/v1.4.4-stream-build-verification.json，当前通用核验记录也已更新；此前 round2 构建信息仅描述旧测试包。
- 包含站点管理 1–4 列和标题搜索居中，以及本轮 30 秒后台分片预取、返回顺序、清除矢量图标、倍速菜单上展与悬浮剧集面板限制。原生 UI、真实弱网／高码率／长暂停及设备端持续音画仍待用户实测。未提交、推送、发布或修改注册表；PS 插件不变。

新增多视频独立悬浮、唯一视频全屏与旧窗口几何恢复、共享老板键全体隐藏／恢复，以及框内无边框矢量清除、历史矢量删除与选词收起、错误空行清理。用户样本已确认空 UA 与 Lavf 返回 19.57 秒／1469.2 秒的不同清单，已对齐 FFmpeg 默认身份并补缓存故障原址回退和时长异常保护。测试源码／编译检查通过，等待定向执行和实际样本对比。


## 1.4.4 多悬浮窗测试包收尾
- 固定 EXE 已更新，Release 95.012 秒，版本 1.4.4；SHA-256 B45175F345D4B4D11B835558985B6B61F842C3F5A7391953A689862CEE0EF419。136 项串行定向回归及单独真实 HLS 600 帧对比通过，两项 CLI 冒烟通过；原生多窗口／共享老板键与长暂停弱网仍待用户测试。详细范围及失败记录见 docs/versions/1.4.4.md，核验元数据 target/v1.4.4-multi-build-verification.json。未发布。

## 1.4.4 JSON 解析、WebView2 与续播入口

- 按用户要求接入 JSON 解析与 WebView2 隐藏嗅探，共用首次播放／切集／重试；配置与站点快照保留解析器上下文。新增依赖 webview2-com 0.39.1 与独立 windows 0.62 绑定，Cargo.lock 已同步。后台 STA 单会话、限时、可取消，实际系统 WebView2 本机测试已通过；并非所有外站均验证。
- 修正新取址被旧探测变体覆盖；错误后重试／中央播放／当前剧集、长暂停及长时间切页恢复统一取新址并保留状态。多视频音量独立，悬浮继承原页签音量；列表四按钮最小宽度，悬浮显示线路；搜索框内右侧 SVG、过刻自动续播与站点数量对齐一并纳入。
- 142 常规独立用例及 1 原生 WebView2 独立用例通过，libtest 共 14.65 秒；测试程序编译分别 78.101 与 23.370 秒。日志 target/v1.4.4-parser-*。用户确认本次测试中音画同步无问题、重新点故障集数可保进度；长暂停与三个重试入口的新行为、侧栏和跨窗口音量仍待用户新包确认。
- 版本保持 1.4.4，仅固定测试 EXE；Release 构建与哈希另补，未发布 GitHub。旧 multi／stream 元数据对应此前测试包。
- 本轮固定 EXE 构建已完成：Release 101.776 秒；41,975,296 字节，版本 1.4.4，SHA-256 6CEB1A4195E2630D3ED8975C682C6A56280595EA82BFE37DD9351D29628170BF。两项 CLI 冒烟通过，旁置哈希回读通过。当前元数据 target/v1.4.4-parser-build-verification.json，已同步通用核验记录。未生成版本名副本，未发布。


## 同集缓冲显示修复（尚未更新 EXE）
- 同集重新取址时保留 Info 和显示帧，更新输入、清旧变体，探测期间保持画布与进度条并在中央转圈；解析请求等待也中央转圈。换集明确清空旧 Info／画面，沿用首次加载。新增挂起探测保持显示与换集清空用例源码，最终 cargo check --tests --locked --offline 6.37 秒通过，用例未执行。用户尚未授权本轮新 EXE 构建，当前固定 EXE 仍为 parser 构建。

- 同集缓冲显示修复包已更新：测试程序 35.316 秒，108 项定向回归通过，libtest 7.68 秒；Release 89.174 秒，41,928,192 字节，版本 1.4.4，SHA-256 2E3B30F2953AEC2455803C5E641FD2FFBDC7126FC574D5896937AA9DD19C7865。两项 CLI 冒烟与哈希回读通过，当前元数据 target/v1.4.4-seek-presentation-build-verification.json；此前尚未更新 EXE 的描述已被本条取代。用户确认独立音量验证无问题，画面／进度条保留待实测。未发布。


## 面板、错误折叠与自动恢复（源码待编译 EXE）

- 普通侧栏最小 212 内容宽；悬浮仅线路／分组／数字剧集。动画固定完整内容宽高，只横移裁剪，边框尺寸计入，右侧内收 2 物理像素。
- 用户实际地址 HTTP 200 返回链接失效文本而非 HLS。补齐保留 Info 的 probing 起播状态识别，不将等待视为暂停；同位置自动重新取址最多 3 次并退避，手动／新跳转重置。
- 错误默认红框红字按钮，在播放地址旁展开浮层详情与重试；全屏／悬浮使用覆盖层，恢复隐藏并关闭弹层，不再长错误文本挤压布局。
- cargo check --tests 通过；新预算退避用例及 probing 断言已编译检查但未执行，实际动画／像素边界／外站恢复待新包验证。本轮尚未授权新的 EXE 构建，当前固定包仍是 seek-presentation 构建。细节见 docs/versions/1.4.4.md。

- 面板／错误折叠／自动恢复测试包已完成（取代此前源码待编译状态）：固定 EXE 版本 1.4.4，41,997,312 字节，SHA-256 C3CDA489DBA12EFE508005F0B6AA7D9DE46E84B9DC72BBB1CFD09E66221427EA。Release 86.101 秒，两项 CLI 冒烟与哈希回读通过；112 个独立定向用例通过，包含修正首帧测量时序后的弹层测试。当前元数据 target/v1.4.4-panel-recovery-build-verification.json，未发布。实际外站自动恢复及面板动画／像素边界待用户测试。

- 过刻页签源码调整：观看历史在前且无旧选择时默认，手选页签自动写入工程并在重开时恢复。已更新七语言摘要、中英指南及默认／持久化用例；cargo check --tests 通过，用例尚未执行，固定 EXE 未更新。

- 用户确认悬浮收起动画通过；右边缘内收从 2 改为 1 物理像素，源码尚未更新 EXE。

- 用户进一步确认悬浮列表显示无问题；列表内容与收起动画均已用户验证通过，右边缘 1 物理像素微调仍待更新 EXE 后确认。

- 源码待编译项新增：页签／全屏下载速率占位 108→88，两侧间距收紧至 4，进度条预留同步调整；其他控件间距保留。

- 用户确认暂停恢复与拖动进度后的恢复通过。源码新增：鼠标穿透实际生效时禁止播放控件／剧集箭头唤出，设置和关闭仍可操作，解锁恢复；开关穿透后菜单立即收起。cargo check --tests 通过，新逻辑用例尚未执行，EXE 未更新。其他待编译项仍含过刻顺序／记忆、右缘 1 像素及速度两侧间距。

- 字幕开关源码改为独立透明 FFmpeg/libass 字幕层，普通播放不再重启音视频；编辑／导出保持烧录。按显示帧时间同步，队列 2 帧，最高1080p/30fps，关闭与后台释放异步回收。实际 FFmpeg 10 帧透明／预乘及 15 帧分数秒定位验证通过（发现并修正边界舍入），Rust 控制保留用例尚未执行。倍速选中后显式关闭 popup。尚未生成新 EXE，需用户授权后编译与相关回归；详情及限制见当前版本记录。

- 源码新增独立搜索页签：首页平铺持久历史／源站推荐和热门；顶部快捷搜索自动切页，双输入共用关键词，× 清结果但保留历史；切页及浏览分类保留搜索结果，后台回复不抢导航。去掉返回影视，搜索计数与全部显示同排。相关用例已更新但未执行，编译检查通过中间源码，EXE 尚未更新。

- 2026-12-07：按用户要求统一原尺寸视频解码输出，取消起播窗口尺寸降采样及显示模式切换引起的解码重启，原显示插值不变。cargo check --tests --locked --offline 通过（7.50 秒）；尚未获本轮生成 EXE 的新授权，现有 EXE 未更新，画质和多窗资源占用待验证。

## 2026-12-07 原尺寸解码最终测试包

- 用户授权后检查程序进程与固定 EXE 独占访问，仅更新 target/release/unity_yaml_viewer.exe，版本 1.4.4、AMD64，未生成版本号副本、未发布。
- 最终 Release 编译 91.26 秒；最终测试程序编译 13.95 秒；6 项针对性回归执行 6.52 秒全部通过。覆盖字幕开关保持音视频控制与进度、字幕层尺寸、源站推荐词、搜索切页及清除、过刻页签记忆、穿透角落不唤醒控制。本轮穿透测试发现并修复界面数据锁内重复读取视口导致的重入阻塞，用户授权终止卡住的测试进程后重新验证通过。首次 Release 89.44 秒、首次测试程序编译 37.13 秒；这些产物已被最终构建替换。
- EXE 42092544 字节，SHA-256 4FBEF74EF7648A39110F594850BA71EDCFE74F5005E60C631FE5D5BC533DE312，本地校验文件已更新并核对。核验记录 target/v1.4.4-native-resolution-build-verification.json。
- 视频保留源尺寸输出，原显示插值不变；实际 4K 清晰度、全屏缩放、多窗资源占用及字幕视觉同步待实机验证。未运行全量测试。

## 2026-12-07 过刻删除持久化排查

- 用户反馈历史删除后重开再次出现；现场工程已为 4 条，但用户确认截图后又删过一次，故不能据此断定首次删除成功或已复现根因。代码未发现启动按观看偏好重建历史的逻辑。
- 修正删除先从内存移除、保存失败仍隐藏卡片的行为：历史与收藏删除先构造新文档并保存，成功后替换界面状态；失败保留原卡片、显示错误并写入 tvbox/library/delete 日志。保留外部修改冲突保护，不覆盖其他程序改动。
- 新增删除历史后保存续播偏好、重开保持删除、不同站点相同 ID 隔离、收藏不受影响，以及外部修改导致保存失败仍保留卡片的回归用例。cargo check --tests --locked --offline 通过（7.44 秒）；用例尚未执行，未构建 EXE，真实重启场景待验证，不能宣称原反馈根因已确认。

## 2026-12-07 低于 50% 的视频缩小抗锯齿

- 保留源尺寸解码；GPU 视频显示仅在源像素到目标物理像素缩放低于 50%（任一轴）时启用像素覆盖区域多点采样，50%及以上继续使用原双线性／预乘 Alpha 采样。按完整图像 UV 导数计算，裁剪不改变缩放判定；YUV 色度平面按自身尺寸采样，直通 Alpha 在过滤前逐像素预乘。
- 不增加锐化、降噪或超分辨率；不生成 mipmap、不改变缓存或播放时钟。每轴最多 16 个采样点，极小窗口受此上限约束；CPU 兼容回退路径本轮未调整，实际性能及跨显卡观感待实机验证。
- 对照 TVBox-for-Windows c7d0c43b9916ef6a62439be1e0649a212622739c 的 PlayerCore 及 Flyleaf v3.10.4：应用未显式设置缩小算法，Flyleaf 根据能力选择 D3D11 视频处理器或其他路径；并非复制驱动相关算法。
- cargo check --tests --locked --offline 通过（6.13 秒）。python tests/verify_video_reduction_gpu.py 使用真实 Windows OpenGL 编译／链接着色器及 FBO 回读，通过 200%、100%、50%与旧路径逐像素一致、约33%棋盘细纹亮度跨度从255降至29、25%采样、透明边缘、BT709颜色／范围、裁剪、翻转及静态抖动检查（约1.50秒）。33%棋盘每个目标像素覆盖奇数格，残余明暗为覆盖面积不同，非全灰预期。未构建 EXE，未运行应用 GUI 或全量测试。

## 2026-12-07 过刻直接续播与复用播放页签

- 观看历史／收藏点击后保持过刻列表，后台获取最新影片详情并根据已有续播偏好解析播放地址，不再在项目页显示详情／选集界面。普通影视／搜索的详情流程不变。
- 点击前按工程路径、站点与影片 ID 生成现有稳定播放页签键，匹配已打开且持有网络播放源的页签时仅发送激活请求，不请求详情／播放地址、不重建播放器、不自动开始或重置播放。专用激活路径暂停其他非悬浮媒体时排除目标播放器，保留目标原播放／暂停状态；同片当前选集不被旧历史覆盖。不同站点／不同工程仍区分。
- 新增已开影片页签仅激活且不发送播放请求、不同站点／工程不误匹配用例；沿用现有续播选择逻辑。cargo check --tests --locked --offline 通过（5.84 秒），git diff --check 通过；用例未执行，EXE 未构建；GUI点击跳转、暂停状态和多悬窗实际联动待验证。

## 2026-12-07 独立影片详情页签

- 影视／搜索卡片获取详情后进入同一个独立详情页签，页签以片名显示，宽度限制 150 逻辑像素并截断长标题，悬浮查看全名。首次未打开影片时不显示，重开工程不恢复详情；新选影片替换其内容。
- 影视、搜索的分类、列表、结果筛选、关键词及滚动状态保留，切回无需为退出详情重新请求列表。详情不再替换影视列表或搜索结果主区域；移除返回列表按钮，收藏入口位于详情片名后。
- 详情保存独立站点身份，播放解析、收藏与选集偏好使用该身份，不因当前浏览站点变化串源。过刻仅续播／激活播放页，保持独立详情内容；仍沿用前轮已有播放页签不重建播放器逻辑。
- 新增独立详情切换保留影视分类／分页／滚动、搜索结果／关键词、替换同一详情、过刻不更新详情以及新工程重开隐藏详情的回归用例。cargo check --tests --locked --offline 通过（5.45 秒），git diff --check 通过；未执行新增用例、未更新 EXE，实际页签布局及点击交互待验证。

## 2026-12-07 独立首页／搜索推荐来源

- 设置新增首页／推荐页数据来源，当前工程自动保存；支持自动优先启用的豆瓣站点、跟随当前站点或手选已启用站点。首页推荐海报和搜索首页推荐／热门使用同一选择，播放站点及其分类不改变；首页仍显示播放站点的分类，指定来源控制推荐内容。无豆瓣来源时回退当前站点，不新增第三方豆瓣接口。
- 首页跨站推荐保留真实站点 ID，普通站点影片点击访问其自身详情，豆瓣元数据仍按片名搜索。搜索推荐主动请求所选来源首页及其最多四类热门／榜单，不依赖用户先浏览该来源；无热门数据仍明确为空，失败显示原因，不编造词条。禁用／删除选定来源时设置提示并回退当前站点，保留原选择以便恢复。网络加载失败的首页沿用当前站点推荐，搜索页显示失败原因，可更改来源重试。
- 设置变更重置搜索推荐；下次进入影视主页时按新来源刷新，分类列表不受影响。源站响应和授权／网络状态仍影响实际可用性。
- 新增来源独立选择、自动／跟随／指定／失效回退及序列化往返用例。cargo check --tests --locked --offline 通过（最终 6.79 秒），git diff --check 通过；新增用例与真实订阅尚未运行验证，未生成更新 EXE。

## 2026-12-07 换集等待控制栏与直播下载入口

- 网络初次探测／换集／失败无媒体信息时，底部显示完整的禁用播放控件、进度占位和速率占位，保留模式切换与已有源菜单；同集保留旧画面重新探测时暂时禁用现有控制条。暂停恢复和正常播放沿用原路径。全屏／悬浮仍遵守控制隐藏与穿透锁定。
- 缓存到本地仅在探测到有限正时长时显示；直播（时长为零）和未知时长不提供该入口。该功能为点播下载，不是直播录制；已有下载任务与本地文件入口保留。
- cargo check --tests --locked --offline 通过（最终 6.79 秒），git diff --check 通过；布局、禁用交互及直播识别仍待应用实机验证，未更新 EXE。

## 2026-12-07 影视详情与推荐来源测试包

- 用户明确授权后，构建前复查主程序／测试进程及固定 EXE 独占访问，无占用。仅更新 target/release/unity_yaml_viewer.exe，版本与产品版本 1.4.4、AMD64，未生成带版本号副本、未发布。
- 测试程序编译 45.24 秒；20 项针对性用例通过，总执行 19.09 秒（包括两次过滤无匹配的进程启动开销，不将零用例计为通过项）。覆盖 tvbox 文档／历史删除／独立详情页／过刻复用／推荐来源选择／搜索返回、推荐词解析、同集重探测保留帧及控制栏、错误详情折叠、独立浮窗全屏切换。缩小抗锯齿沿用本轮先前真实 OpenGL 离屏验证，无相关后续源码变更，未重复执行。
- Release 编译 89.20 秒。EXE 42148864 字节，SHA-256 86378C1D582627570E3CAB5F3B1A029368898BCCBB36C75317625D2BCA99D677；本地哈希文件已回读核对。核验记录 target/v1.4.4-film-tabs-build-verification.json。
- 未运行全量回归或应用 GUI；独立详情页视觉布局、推荐源真实接口、直播隐藏下载、禁用控制栏切换观感、真实小窗抗锯齿和资源占用待实机确认。历史重启重现根因仍未完全确认，本包包含保存失败保留卡片和错误报告修正及文件级回归。

## 2026-12-07 跟随站点的空主页自动回退

- 保留用户“跟随当前站点”设置：本站主页有真实内容时不替换，首页为空、仅配置入口或请求失败时临时按自动规则尝试已启用豆瓣推荐来源。站点和分类保持原值，回退卡片保留推荐来源身份；同一来源一次请求内不重复尝试。
- 未提供可用自动推荐源时仍保留空态或原始错误，不生成虚假推荐。回退成功不会持久化改成自动，后续主页请求继续优先本站；本轮只调整影视主页，搜索推荐规则未改变。
- 将请求与合并拆分以便注入素材，新增空首页／配置项过滤、正常首页不回退、失败首页回退以及无备用来源保留错误用例。cargo check --tests --locked --offline 通过（5.76 秒），git diff --check 通过；新增用例未执行、EXE 未更新，实际订阅场景待验证。

## 2026-12-07 详情介绍折叠与页签描边

- 长介绍默认三行并以省略号截断，在最后一行尾部显示展开；展开全文后最后一行尾部显示收起。短介绍不显示按钮，长文预留按钮位置避免覆盖正文。当前详情切换页签保持展开状态，打开另一影片时重置折叠；状态不持久化。
- 未选中的独立详情页签显示 1 逻辑像素白色细线框，选中保持现有高亮。短标题自适应、最大宽度和全名悬浮不变。
- cargo check --tests --locked --offline 通过（5.64 秒），随后明确描边浮点类型以消除新警告，最终检查通过（5.89 秒），git diff --check 通过。未生成 EXE，长文实际排版／展开收起／七语言按钮待界面验证，不因编译通过视为运行验证。

## 2026-12-07 顶部历史下拉与热门回退、搜索栏宽度

- 顶部搜索框获取焦点／继续输入时显示历史下拉；与搜索首页共用历史组件，支持选择、清空及矢量图标逐条删除。选择后收起并进入搜索页，清除当前搜索和提交也关闭下拉。下拉只显示历史，页内框下方已有历史不再重复弹出。
- 搜索首页首选来源仅有推荐片名、没有显式热门词及非空热门／榜单分组时，尝试自动来源（优先启用豆瓣）；不同来源最多追加一次，不重复请求同源。保留原推荐片名，补足真实热门词／分组，不更改来源设置、播放站点或历史。两处均无数据仍显示明确空态；接口故障依旧可能失败。
- 页内搜索输入框宽窗口最长 320 逻辑像素；可用宽度不超过 400 时按真实搜索按钮文字、内边距及间距分配余宽，使按钮对齐内容右缘。顶部搜索框尺寸不变，关键词仍同步。
- 新增热门回退判断覆盖仅有推荐不算热门、空数组不算热门、显式热门词和真实榜单等情形。cargo check --tests --locked --offline 通过（最终 5.53 秒），git diff --check 通过。未生成 EXE、未运行新增用例；下拉焦点／点击收起、窄窗口对齐及真实豆瓣接口待实机验证。

## 2026-12-07 主窗口最小尺寸与窄工具栏

- 经用户确认主窗口最小宽高均设为 280 逻辑像素，使用原生窗口最小客户区限制；悬浮视频和其他独立窗口规则不变。
- 顶部文件／搜索及右侧主题、任务和设置入口保留，剩余可用空间不足 240 逻辑像素时同时隐藏拖入提示、格式支持与指令查看，变宽自动恢复，避免提示挤占或按钮竖排／换行。
- cargo check --locked --offline 通过（5.85 秒），git diff --check 通过；本轮仅窗口约束和布局修改，不新增功能用例，实际 DPI、多语言及窗口缩放待实机验证，未更新 EXE。

## 2026-12-07 用户确认视频缩小抗锯齿通过

- 用户明确反馈“抗锯齿验证通过”。当前视频低于 50% 显示时的抗锯齿方案保留，50%及以上采样和原尺寸解码不变。该确认仅覆盖本项实机观感，不代表本轮其他待验证界面／来源功能、全量回归或正式发布通过。
- 本轮仅补充验证记录，不修改源码、不重复编译或运行测试，版本保持 1.4.4。

## 2026-12-07 悬浮关闭按钮鼠标可见性

- 仅关闭按钮响应悬停时明确恢复默认箭头指针，覆盖播放画面隐藏控制时设置的隐藏指针；穿透锁定时不因此唤出播放控制。按用户要求保留三横线菜单原有拖动指针与行为。
- 扩展已有穿透关闭按钮回归：先设置隐藏指针，再悬停 X 检查输出指针恢复，同时保留关闭点击和不触发拖动的检查。cargo check --tests --locked --offline 通过（7.48 秒），git diff --check 通过；用例未执行、实际悬浮和穿透状态待验证，未更新 EXE。

## 2026-12-07 悬窗剧集空间与宽度拖动

- 特殊多线路悬窗在打开或窗口尺寸变化时估算线路排版，需要时自动加宽，上限为窗口可用宽度约 65%、不超过 480 逻辑像素且保留窗口边界；不持续覆盖用户手动选择。浮层高度上限由窗口高减 136 调为紧凑模式减 96，其他模式保留。
- 为分页和约两排剧集（每排44高、行距4）预留空间，线路太多时线路区域独立纵向滚动，分页保持一排且可横向滚动，剧集区域纵向滚动。极小窗口受实际可用高度限制，不承诺任何高度均完整两排。
- 面板拖动热区移入可见裁剪区域内；放宽紧凑模式宽度上限，修复小窗上下限相等导致只能显示拉伸光标却无法调整。

## 2026-12-07 错误恢复允许手动选集与错误排版

- 播放页线路／分页／剧集在自动取址恢复时保持可用；手动选择先验证目标，再取消旧解析标志并丢弃旧接收器，新选择优先，过期返回不能覆盖当前选择。底部媒体控制仍可在等待时禁用，两者分离。
- 错误详情使用明确左对齐、关闭两端对齐的普通正文排版，保留换行并允许长地址折行；不改变错误内容与折叠／重试入口。新增手动选集取消旧恢复、旧结果接收器失效用例。

## 2026-12-07 所有选集入口先开播放页再取址

- 详情及过刻取得完整剧集信息后，选择集数先创建播放页签和播放器，再在播放页内请求／解析地址；取址失败仍保留页签、错误及可操作线路／分页／剧集。过刻不更新独立详情页，已有播放页签仍优先仅激活。
- 未取址状态使用明确占位预览，不把空地址交给 FFmpeg 探测，保留禁用底部控制和解析等待指示；成功后切换真实媒体，失败可重试或手动换线。占位继承原音量与倍速，保存的初始续播位置不在失败时清除。
- 仍需影片详情接口提供可用线路和剧集；本轮未新增详情请求失败时重建未知剧集数据的能力。新增无地址时不启动探测、保留错误和控制栏的用例。
- cargo check --tests --locked --offline 通过（最终6.61秒），git diff --check 通过；新增用例尚未执行，未构建 EXE。多线路极小浮窗排版、滚动／拖动、错误恢复手动切换以及首开取址失败实际交互待实机验证。

## 2026-12-07 同集切换线路续播

- 播放页选择线路后自动在新线路按现有集数识别规则匹配当前集数并定位对应分页；无同号集时回退到可用索引。手动点击其他集数仍按实际选择处理。
- 取址完成的恢复条件从“线路和索引完全相同”改为“识别出的集数相同”，跨线路同集沿用当前进度；初始取址失败仍保留保存的续播时间。不同集数不套用旧进度。跨线路成功后重新记录观看线路与进度，避免历史留在旧线路。
- cargo check --tests --locked --offline 通过（5.97 秒），git diff --check 通过。未生成更新 EXE，跨站命名差异、同集换线续播及分页实际交互待实机验证。沿用原有集数识别规则，无法准确识别的特殊片名仍可能按索引匹配。

## 2026-12-07 窗口布局与播放恢复测试包构建

- 用户明确授权后，编译前检查主程序／测试程序进程与目标 EXE 独占访问通过；仅更新固定 target/release/unity_yaml_viewer.exe，版本 1.4.4、AMD64，未生成带版本号副本、未发布。
- 测试程序编译 34.16 秒，32 项针对性用例执行 13.30 秒全部通过。覆盖影视工程、首页空态自动回退、搜索热门判断、详情列表独立、过刻复用、剧集／解析恢复、手动选集取消旧请求、未取址占位不探测、同集重新探测保留画面和控制、错误折叠、穿透关闭按钮可见指针及不唤醒控制等。未运行全量回归。
- Release 编译 90.57 秒；EXE 42285568 字节，SHA-256 42172D65A77A8A9B3855ED15297990DDA6F8CA7206921212E69137FB660E68DA，本地校验文件已回读。核验记录 target/v1.4.4-window-recovery-build-verification.json。
- 本包包含此前待构建的 280×280 主窗口约束、窄工具栏隐藏、详情页签位置／宽度／描边、介绍展开收起、快速搜索蓝字、顶部历史下拉、搜索宽度及自动回退、悬窗剧集空间／滚动／拉伸、错误左对齐、选集不被恢复阻断、先开页签后取址、同集换线续播。GPU 抗锯齿按用户已确认方案保持不变。
- 未运行应用 GUI；实际小窗面板拖动／分页／双排空间、详情折叠按钮位置、窄窗口多语言布局、真实接口失败选集与跨线路时间恢复仍待用户试用。单元／素材级检查不等同完整运行验证。

## 2026-12-07 分页高度布局回归修复

- 用户实机反馈普通侧栏与悬窗分页上下出现大块空白、剧集挤到底部并覆盖片头片尾设置。根因为新分页行直接使用 with_layout 横向居中，沿用了剩余区域高度；此前单元测试未覆盖这一布局。
- 普通分页改为 horizontal_wrapped 内容高度布局，悬窗在横向滚动区内使用 horizontal 内容高度布局，不再以剩余高度居中。保留多线路预留、分页滚动、剧集纵向滚动及拉伸修正。
- 新增普通／紧凑两种布局的头部、分页和第41集文字坐标间距回归，防止分页侵占剩余高度。cargo check --tests --locked --offline 通过（6.67 秒），git diff --check 通过；新增布局用例未执行，未更新 EXE，实际两种窗口布局待验证。

## 2026-12-07 线路选择与播放操作分离

- 按用户要求移除切换线路标签时自动返回剧集选择事件的行为；详情页、播放侧栏和悬窗共用 picker，线路点击仅更新列表与分页，不请求地址、不改变当前播放、不打开或激活播放页签。点击具体剧集后才进入原播放流程。
- 保留显式点击其他线路同一集时的进度恢复，以及不同集不套用旧进度。只取消自动播放，不撤销同集进度修正。随后按用户补充要求，在待选线路默认高亮同号剧集并定位分页；无同号剧集但两线路数量相同则使用相同索引，数量不同且无匹配时不选中。高亮仅是待选状态，不写入当前播放偏好、不发起播放。
- 新增不同顺序、不同数量同号匹配和缺失目标集数的回归用例。cargo check --tests --locked --offline 通过（最终5.44秒），git diff --check 通过；用例未执行，实际切换／高亮／分页待验证，未更新 EXE。

## 2026-12-07 分页回归与线路待选测试包

- 用户明确授权后，构建前检查程序进程与固定 EXE 独占访问通过；仅更新 target/release/unity_yaml_viewer.exe，版本与产品版本 1.4.4、AMD64，无版本号副本，未发布。
- 测试程序编译 26.56 秒；剧集相关10项回归执行 1.87 秒全部通过，包括普通／紧凑分页相对位置、跨线路同号及缺失集数匹配、取消过期恢复、保存续播、剧集解析等。未重复运行未受影响的其他模块或全量测试。
- Release 编译 84.92 秒，EXE 42273280 字节，SHA-256 CEE3D7836DDDD6A789273973F15C7BFD533C2885FE09375EDBC2B09F06F6A9A5；校验文件已更新并回读。核验记录 target/v1.4.4-picker-layout-build-verification.json。
- 本包修复分页撑满剩余高度的回归，并取消线路点击自动播放：仅更新列表及相同集高亮／分页，具体剧集点击才切换播放，同集保留进度。真实窗口排版、点击不跳转及续播手感待实机确认；通过坐标用例不等同完成GUI验证。

## 2026-12-07 跨线路取消同索引兜底

- 跨线路高亮仅匹配现有集数识别结果，取消相同数量时的同索引兜底；没有对应集数时不选中，不改变播放。扩展同数量但无同号集的回归预期。cargo check --tests --locked --offline 通过（6.18 秒），git diff --check 通过；用例未执行，未更新 EXE。关于摘要现有七语言已说明无对应集不选中，与本轮行为一致。

## 2026-12-07 用户确认悬窗剧集面板验证通过

- 用户提供悬窗线路、分页及剧集网格截图并明确反馈“验证通过”，记录本次悬窗剧集面板显示／分页布局验证通过；保持当前已交付实现。未单独确认的拖动手感、极小尺寸及其他功能不据此扩大验证结论。
- 随后源码修改“跨线路无同号集时取消同索引兜底”尚未更新 EXE，不纳入这次已交付包的通过范围，继续待验证。仅更新记录，不重复编译或运行测试，版本保持1.4.4。

## 2026-12-07 用户确认剧集与线路切换通过

- 用户提供详情页切换线路及剧集高亮截图，明确反馈“剧集 线路切换 验证通过”，记录已交付测试包的剧集与线路切换实机验证通过。保留线路标签只切待选列表、显式点击剧集后播放的交互。
- 尚未编入 EXE 的“无同号集取消同索引兜底”仍单独待验证；不将本次反馈扩大为全部功能／全部线路／正式发布通过。仅更新记录，不重复构建或执行测试，版本保持1.4.4。

## 2026-12-07 最终成品与发布前验证完成

- 已获用户授权构建最终版并在完成后发布GitHub。用户将先自行提交Git，当前尚未发布。最终完整验证与未覆盖范围见 docs/releases/1.4.4.md。
- 测试程序编译24.59秒；最终Rust完整默认用例868通过／33忽略，串行执行40.41秒；Python43通过／1跳过，Node4通过，字幕集成脚本通过。首次并行Rust一条缓冲用例连接重置，单项及完整串行复测通过，保留失败记录。
- Release编译95.37秒，文件／产品版本1.4.4，AMD64，42231808字节，SHA-256 2C4F99F9F2CEE4771E5E62F48AF8708FFEE40BBEE00C1C039F4E30D146944CC3。固定EXE与 UnityYAMLViewer-v1.4.4-windows-x64.exe 副本哈希一致，本地校验文件已更新。
- 主程序／测试程序和固定EXE占用均在对应构建前检查。最终成品包含最后无对应集数不选中及精简七语言摘要；此后仅修改不内嵌的核验记录，无需重构建。
## 2026-12-08 分类筛选仍为空的覆盖修复

- 用户实测仍为空后继续追查，发现启动时加载所选分类后，代码无条件用首页 `filters` 覆盖分类响应；首页未提供定义时会把分类接口返回的筛选项写成空。现改为按当前分类合并首页与分类响应的筛选定义，保留两边各自提供的分类元数据。
- `cargo check --locked` 通过，`git diff --check` 通过；未执行测试用例。构建前确认无 `unity_yaml_viewer` 同名进程，固定目标 EXE 独占访问通过。Release 编译 55.58 秒成功，仅更新 `target/release/unity_yaml_viewer.exe`；版本 1.4.4、AMD64、42,235,392 字节，SHA-256 `AB4082D0266BF7FB125B0FF5C657A59BD3E79F630AB3F1A4802B2C0293FF8025`。旁置校验文件及两份构建核验 JSON 已更新并核对。
- 未运行 EXE／GUI／真实苹果秒播筛选验证；请用新包重新打开项目并展开筛选面板确认。未生成版本号副本、未发布，版本沿用 1.4.4。

## 2026-12-08 苹果秒播与 TVBoxForWindows 筛选专项核对

- 对当前运行的本机 CatPaw 服务 `/spider/pingguo/3/home` 实际 POST `filter:true`，返回11个分类、`filters:{}`；电视剧分类响应只有 page/pagecount/list/limit/total，没有 filters 或 type_extend。原始首页证据保留在 target/pingguo-home-probe.json。
- 阅读本机订阅脚本：苹果适配器 home 将 getCategory 的条目映射为 type_id/type_name，并仅传分类给结果构造器，没有生成筛选定义；另一个应用型适配器有 type_extend 转 filters 的逻辑，不能据此认定苹果也具备该实现。苹果 category 接收 area/lang/class/year/extend_sort，传给 vodArea/vodLang/vodClass/vodYear/vodOrderBy。
- 实际请求电视剧第一页，空参数与 year=2025 都返回 HTTP 200、21条，前四影片ID不同，证明参数影响列表；影片列表没有年份字段，本次不能逐条确认结果年份。证据 target/pingguo-category-filter-probe.json。尚未取得苹果原始选项定义，不虚构地区、类型或年份清单。
- TVBoxForWindows 确实支持按分类 filters 构建单选筛选项、init 默认值、选择后重载；filters 为空时隐藏入口。对照本地参考提交 c7d0c43b9916ef6a62439be1e0649a212622739c 及线上 SiteService.cs、VodPage.xaml.cs、NodeSpider.cs。用户本机 TVBox for Windows 缓存脚本 SHA-256 d3b0f9fbe0f47b69d4ab5a80c0f99dc0ec9ca2050608999f76bf0a5983b550ec，与本应用一份缓存相同；各缓存苹果 home 均无筛选定义。未启动或实测 TVBoxForWindows 界面，不能将源码推断称为该应用界面实测。
- 另发现本应用 category 请求 filters 固定空对象而 extend 带选值，TVBoxForWindows 同时给两个字段赋相同值。苹果优先 extend，因此这不是该站没有选项的根因；优先 filters 的其他源可能受影响，留待实现修正。
- 本轮仅接口与源码调查，未修改筛选实现、未编译、未执行程序测试或发布。后续需在订阅适配层取得/输出苹果真实筛选定义；仅更改面板或请求 filter:true 不能解决空选项。
## 2026-12-08 苹果真实筛选获取与格式兼容修复

- 直接核对上游 getCategory，确认真实筛选定义存放在各分类的 converUrl JSON 字符串中。先前“适配器不输出筛选定义”的判断成立，但不能据此认定上游没有数据。现于校验通过后的订阅加载阶段在内存中保留该字段为 type_extend；下载脚本及缓存哈希不改，离线加载同样适用。不命中已知投影结构的未来脚本保留原行为，不尝试宽泛替换。
- 仅接入分类请求实际支持的 class/area/lang/year/extend_sort，选项全部取自上游、按分类隔离，去掉空值与重复值；未接入演员、导演、状态及版本字段，避免出现不生效入口。电视剧和电影各有五组，漫剧/短剧三组，4K专区只有排序等均按真实响应处理。
- 通用解析兼容顶层 filters/filter、分类内定义、数组及单组对象、JSON 字符串、type_extend 和 converUrl 回退；标准定义优先，空或不可用定义不覆盖分类回退，不因一个分类有标准定义而丢失其他分类。Node分类请求 filters 与 extend 同步传同一组选值，清空时同时为空；CMS 原有请求分派不改。
- 验证：对修复后的订阅投影进行真实网络调用，11个分类保留了各自的支持字段；证据 target/pingguo-adapted-home.json。新增真实响应节选 fixture 及2项JS回归，连同原有缓存、离线、校验失败、多订阅验证，共6项通过（测试程序执行约1.20秒，无编译）。补充2项Rust兼容回归源码，但按用户“先不要编译”未执行。rustfmt仅解析3个Rust改动文件语法，通过，不代表类型或功能验证。未运行cargo check/test/build，未生成EXE，版本沿用1.4.4。
- README中英文能力范围与七语言关于摘要同步；关于索引、默认两版及旧版收起配置未改。Rust兼容解析、请求完整链路、实际筛选结果与GUI、关于折叠均待后续编译/运行验证。未知站点格式不承诺全兼容。

## 2026-12-08 Node.js 下载进度位置

- 按截图要求，在设置页Node.js组件卡片内显示真实下载量与总量进度条；无Content-Length时使用不定进度。顶部下载期间只显示耗时，下载校验及安装结束后继续原有订阅初始化流程。
- 保留128MiB下载大小限制、SHA-256和许可文件核验。没有实际安装/重装Node.js，未进行GUI验证，未编译；该项仍待后续界面实测。
## 2026-12-08 目录栏支持窄宽度

- 按用户截图，将目录浏览侧栏最小宽度从140降为48逻辑像素，默认宽度230不变。标题与刷新文字按当前语言实测文本宽度决定是否切换为紧凑刷新图标，悬停保留提示。
- 目录树改为双向滚动，显式取消滚动视口默认64像素宽度下限，长文件名、根目录设置按钮及深层缩进不再撑大窄侧栏；完整路径悬停提示和根目录右键设置保留。
- 仅进行rustfmt语法解析及git diff --check，未编译、未生成EXE、未执行功能用例。48像素拖动下限、多语言标题、目录展开/横向滚动、滚动条与分隔线交互待GUI实测。版本沿用1.4.4；关于摘要七语言同步，默认两版与历史折叠配置未改。
## 2026-12-08 本轮修复测试版构建完成

- 用户明确授权编译。测试程序及Release构建前均检查无主程序/测试程序占用，固定EXE独占访问通过；测试程序构建前也检查现有测试EXE独占访问。没有关闭用户程序或更换输出目录绕过占用。
- cargo check --locked通过，耗时7.21秒；测试程序编译45.07秒。复用编译后的测试EXE串行执行filter名称匹配9项（含通用筛选及相关名称用例）、悬窗15项、CMS接口4项，共28项通过，含新增返回页签后重新打开恢复位置大小的回归，执行总耗时2.44秒。非全量测试。
- JavaScript本轮6项通过，执行约1.20秒；源码未再变化，构建测试包时未重复执行。苹果真实元数据的修复后接口核验沿用本轮前述结果。目录栏及Node.js进度显示未运行GUI验证，未实际安装Node.js。
- Release编译93.98秒成功，仅更新固定 target/release/unity_yaml_viewer.exe；文件/产品版本1.4.4，AMD64，42,187,776字节，SHA-256 2FC58DA5C13AC08C0DFB537AF0E7EB4E865DC4F3B7292679ED6B5B1FC948D2D3。旁置 unity_yaml_viewer.exe.sha256 已回读核对；构建核验记录 target/v1.4.4-current-development-build-verification.json 和 target/v1.4.4-build-verification.json 已更新。
- 包含悬窗位置大小记忆、苹果真实筛选及多格式兼容、filters/extend一致传参、Node.js组件区下载进度、目录栏48逻辑像素下限。窄栏拖动与多语言布局、实际筛选操作及结果、下载进度和关于窗口折叠仍待用户实测。版本沿用1.4.4，未生成版本号副本、未发布。
## 2026-12-08 在线音频提前结束与片尾误报排查修正

- 用户反馈发生在另一台电脑的TVBox在线播放：缓冲后画面继续但无声，拖动后同段声音恢复；另外片尾较稳定地报没有音频输出。本机日志不作为这两次现象的证据，未取得故障机器日志，不能确认偶发无声的唯一原因。
- 源码确认两处判定缺口：已有PCM后的音频EOF原先直接切换墙钟继续画面，不报告提前结束，无法触发已有网络恢复；零PCM的EOF则无条件报解码失败，无法区分片尾定位。现按实际输出长度与预期音轨终点区分，网络音频提前EOF走已有有限重试/缓冲回退路径，先消费已入队音频再重建以保留实际听到的位置，并记录起点、已解码终点、预期终点及倍速。
- 读取音轨duration或duration_ts/time_base并归一化start_time，尊重音轨比视频短的合法结尾；缺少音轨终点时回退已知片长。直播忽略快照音轨长度，未知终点的网络音频EOF交由恢复处理。本地已输出音频的EOF不增加网络重连。用户停止不触发此错误处理。
- 音视频片尾统一容忍最多2秒（且不超过总长5%）的元数据/最后包偏差，片尾零输出不直接报解码失败；起播失败、片中零输出仍保留错误。此容差是结束边界处理，不承诺能识别所有断声原因，音频设备异常等仍需故障机器证据。
- 增加2项Rust回归源码，覆盖片尾、片中提前EOF、未知长度网络流、合法短音轨、短片起播失败以及时间基换算。cargo check --locked与cargo check --locked --tests通过，仅类型检查，未执行新增测试、未生成测试EXE或Release；未复现原机器故障。现有固定EXE仍为上一轮构建，不含本次音频调整。GUI片尾/连续播放和故障恢复待实测。

## 2026-12-08 清除全部筛选按钮移至底部

- 按用户截图，将按钮移到筛选选项下方，放在滚动区外并为底部按钮预留高度，避免占用第一行选项位置；仍仅在有选中项时显示，点击即时清除并重载。cargo check --locked --tests通过，未运行GUI、未生成EXE。版本沿用1.4.4。
## 2026-12-08 分类筛选改为半透明悬浮

- 按用户追加要求，筛选面板改用Foreground Area显示在分类栏下方，只有背景半透明（Alpha 210），文字及选项保持不透明；悬浮层不占海报布局高度，面板区域参与命中测试，避免点击穿透至海报。选项区独立滚动，清除按钮固定于面板底部。内容高度受当前视口剩余高度约束。
- 点击“清除全部筛选”时先清空选择并关闭悬浮层，再回到第一页发送刷新请求；不等待接口完成才关闭。普通选项切换保持面板打开，切分类/站点保持原有关闭规则。
- cargo check --locked --tests已通过悬浮改动的类型检查；末次关闭状态变更经差异检查。未编译EXE或执行测试用例，未运行GUI核验悬浮位置、透明效果、点击遮挡及清除后关闭；固定EXE仍为之前的测试包。关于摘要七语言同步，版本仍1.4.4。
## 2026-12-08 咕噜/悦悦筛选与跨站残留修复

- 实际查询当前服务nodejs_gulu：home返回六个分类和filters:{}；动漫第一页空参数与area=日本/year=2020（filters/extend两份同步）返回的21个ID完全相同。订阅适配器category仅取分类ID与页码，不读取筛选参数。当前适配器无可用筛选，不应显示苹果选项；证据target/gulu-filter-probe.json。
- 根因是普通站点下拉切换未隔离筛选定义，空home未覆盖旧定义，此前只有订阅初始化结果切站时清理。现apply_state切站清空定义与面板，下拉切站清空选值；完整分类响应替换当前站点定义（含空定义），分类分页响应仍合并，避免缺省字段清除有效home定义。
- 快照新增带serde默认值的filter_definitions，缓存恢复自己的定义，兼容旧快照缺字段；跨站恢复无定义的旧缓存时不带入其他站点选项，无效选值清理。无当前分类选项时关闭面板并隐藏入口，不以filterable声明制造入口。不硬编码禁用站点名。
- 悦悦本次home请求HTTP500，上游15秒超时，无法实测当前选项与结果；源码从new_type/list_v2生成类型/地区/年份/排序，分类支持class/type、area、year、sort、cateId，不传lang或extend_sort。不能将悦悦所有筛选认定无效；只展示本站定义，禁止苹果残留。
- 新增切站、空home、快照恢复和旧快照隔离回归源码。cargo check --locked --tests最终通过（5.97秒），未执行新增测试或构建EXE。咕噜隐藏入口、苹果/悦悦隔离及缓存回退待GUI实测。版本保持1.4.4，七语言摘要同步。
## 2026-12-08 音频与筛选合并测试版构建完成

- 用户明确授权将音频修复、筛选悬浮与切站残留修改一起编译。测试程序和Release构建前均确认无主程序/测试进程占用、固定EXE独占访问通过；测试程序构建前现有测试EXE也独占访问通过。
- 测试程序编译34.97秒。直接执行已构建测试程序串行验证：音频EOF/时长/时钟/PCM相关4项、缓冲恢复10项、filter名称匹配10项（含切站隔离回归）、目录缓存3项，共27项通过，执行总耗时4.52秒。属于本轮针对性回归，未执行全量测试；未因构建重复运行未变化的JS或上一轮悬窗用例。
- Release编译93.15秒，仅更新固定target/release/unity_yaml_viewer.exe；文件/产品版本1.4.4，AMD64，42,075,648字节，SHA-256 F9808C619621CB62B34E2B6A35A44393B1FC7503C1326748CE13B7D795DE66EA。旁置.sha256已回读核对；target/v1.4.4-audio-filters-build-verification.json及target/v1.4.4-build-verification.json已更新。
- 包含网络音频提前EOF恢复、音轨真实终点与片尾零输出处理；筛选面板半透明悬浮且不占海报空间，清除按钮位于底部并立即关闭面板；站点切换/完整首页响应/缓存恢复隔离筛选定义，咕噜无定义时隐藏入口，悦悦只取本站定义。
- 未运行GUI验证悬浮位置、点击遮挡、透明效果、清除后关闭及站点切换；原偶发无声发生在另一台电脑，未取得该机日志或复现，不宣称其唯一根因已证实。真实片尾连续播放与悦悦筛选效果仍待用户试用。未生成版本号副本、未发布，版本保持1.4.4。
## 2026-12-08 记忆目录栏宽度与主窗口大小

- 新增独立window_layout.json，自动记录目录栏宽度、主窗口普通客户区尺寸和最大化状态，重启恢复；不记录窗口位置。目录收窄到48逻辑像素后也可恢复，原folder_browser.json目录列表及忽略配置格式不变。
- 拖动尺寸/宽度停止350ms后合并写入，正常退出补存，先写临时文件再替换；最小化/全屏不覆盖普通尺寸或目录宽度，最大化时保留先前普通尺寸。异常尺寸配置忽略，使用默认值；禁用eframe整体窗口持久化以避免附带恢复位置。未新增应用/保存按钮。
- 增加尺寸/宽度序列化与特殊窗口状态2项回归源码，cargo check --locked --tests通过，未执行用例、未生成测试或Release EXE。重启恢复、最大化还原、多显示器/DPI及实际保存失败重试待GUI验证。

## 2026-12-08 筛选悬浮层固定底部按钮

- 底部始终保留一行双按钮：左侧“收起过滤器”，右侧“清除全部筛选”。无选项时禁用清除而非隐藏，两按钮使用固定行高，避免选中/取消后悬浮层因增减按钮改变高度。窄宽度长文案截断并提供完整悬停提示；新增按钮七语言翻译。
- 底部收起仅关闭面板，保留选值且不发送请求；底部清除仍清空选择、关闭面板并刷新。顶部过滤器图标保持原有切换行为：关闭时展开、展开时再次点击收起。
- cargo check --locked --tests通过（最终5.44秒）；仅类型检查，未执行GUI或用例，未更新固定EXE。版本保持1.4.4，关于摘要七语言同步，默认两版/历史折叠设置不变。
## 2026-12-08 苹果短剧重复条目调查

- 实查短剧category=5前两页各21条，42个ID全部不同，无跨页ID交集；第一页18个片名，第二页11个片名。接口同页返回不同ID、同名同海报的条目，大祭司207838/207839的完整播放列表也完全一致。用户称向下加载后更明显，与第二页重复比例较高相符。程序按ID去重，本轮不改变不同ID条目的播放入口。证据target/pingguo-short-drama-duplicate-probe.json及对应details/playlist-comparison.json。

## 2026-12-08 缓存刷新后42部停止翻页修复

- 用户苹果综艺category=3缓存实际保留两页42条，但total_pages=2；实时page1/2/3/4各21条，pagecount依次2/3/4/5。该源报告下一页而非完整总页数，仍有后续数据，证据target/pingguo-variety-pagination-probe.json。
- 根因：多页缓存恢复后后台只刷新第一页，保留后续页却用第一页pagecount=2覆盖边界，当前页已恢复为2，导致load_more判断到末尾。现刷新页早于已保留末页且响应仍声明后续页时，保留缓存边界并至少允许探测末页的下一页；真实空页/无新增条目仍按原逻辑停止。
- 既有缓存刷新回归改为page1返回pagecount=2、page2已缓存的情况，要求仍可探测page3。cargo check --locked --tests通过（6.19秒），未执行修改后的测试、未生成EXE，实际滚动与分类回退待GUI验证。版本1.4.4，七语言摘要同步。
## 2026-12-08 下载速度半透明底色

- 按截图给播放器接收速率文字增加与控件一致的半透明圆角底（Alpha166），待解析占位与实际速率共用绘制，保持原88x28尺寸、文字布局及悬停说明。普通/全屏/悬窗共用，窄悬窗原有隐藏速率规则不变。
- 仅界面底色调整，不改变速率统计及播放逻辑；cargo check --locked通过（13.35秒），git diff --check通过；未执行功能用例。未生成EXE，未运行GUI验证。版本保持1.4.4，七语言关于摘要同步。
## 2026-12-08 区分Node.js就绪与部分订阅失败

- 用户截图Node.js已有路径但顶部显示更新失败。实查本机node.exe 87,077,704字节，与sha256.txt一致，--version返回v22.23.5，确认组件安装成功；截图具体错误位于无尽资源CMS订阅行，是订阅请求失败，不能据此认定安装失败，也未推断远端失败的唯一原因。
- 安装成功后原流程会继续加载订阅，部分来源失败时此前统一显示更新失败。现有可用订阅且带警告的结果显示“部分订阅更新失败”（警示色），Node.js区域独立显示“Node.js 已就绪”及原完整路径；全部来源失败仍保留原错误处理。文案同步七语言。
- cargo check --locked通过（5.22秒），git diff --check另行检查；纯界面状态区分未新增功能用例，未生成EXE、未重装Node.js或运行GUI。版本保持1.4.4。
## 2026-12-08 布局记忆、筛选底部与分页测试版构建完成

- 用户明确授权编译。测试程序及Release构建前均确认无主程序/测试进程占用且固定EXE独占访问通过；测试程序构建前也检查已有测试EXE独占访问。未关闭程序或更换输出路径。
- 测试程序编译33.25秒；执行布局记忆2项、缓存刷新继续分页1项、filter名称匹配10项、接收速率3项、本地化2项、目录缓存3项，共21项针对性回归全部通过，执行总耗时6.02秒。未例行运行全量；音频、JS及其他源码未变化的已通过范围未重复验证。
- Release编译84.63秒成功，仅更新固定target/release/unity_yaml_viewer.exe；文件/产品版本1.4.4，AMD64，42,202,112字节，SHA-256 91556F91AD5A31D7D8ECECB3CCFE2133A7EEDD4B15091E60D5792330784D142A。旁置.sha256已回读核对，target/v1.4.4-layout-pagination-build-verification.json及target/v1.4.4-build-verification.json已更新。
- 包含目录宽度和主窗口尺寸/最大化状态记忆（不记位置）、固定筛选底部收起/清除双按钮、顶部过滤器切换保持、缓存多页刷新后继续翻页、接收速率半透明底、Node.js就绪与部分订阅失败区分，并保留此前音频/筛选隔离等修复。
- 未运行GUI验证重启恢复、多DPI/最大化、悬浮底部布局和点击行为、真实滚动继续请求及底色效果；源接口不同ID同名条目没有按名称合并。版本保持1.4.4，未生成版本号副本、未发布。
## 2026-12-08 精确重复核验与目录末页提示

- 不同ID的目录条目仅在片名、海报URL、完整播放列表一致后合并显示；播放列表包含线路名、集名、顺序和完整地址。不按片名直接合并，不删源条目，保留首个原ID入口。不同/缺少播放列表、详情失败、详情身份变化均保留。
- duplicates模块仅对同名同海报候选后台核验详情，单批最多4个请求、单请求5秒，UI不等待。摘要只在会话内保存，刷新或换站/分类使旧结果失效；失败候选本轮不逐帧重试，重新加载可重试。缓存保留所有原条目，恢复后重新核验。跨站推荐、跨站搜索、收藏和历史本轮不做内容合并。
- 分页按原始ID判断是否有新数据，不按去重后可见数量终止，避免别名页导致提前停止。确认接口末页或空页且实际滚到底时显示居中文案“人家也是有底线的”，加载中/分页失败隐藏；只有旧ID但接口仍声明后续页不会据此显示末页。缓存新增serde默认兼容的end_confirmed字段，旧缓存不凭页数猜测结束。
- 新增精确比较、刷新失效和末页判定3项回归源码。cargo check --locked --tests通过（5.44秒），仅类型检查，未执行新增测试、未生成EXE；真实详情核验、分页去重后继续滚动和末页提示待功能/GUI验证。版本1.4.4，七语言文案与关于摘要同步。
## 2026-12-08 精确去重和到底提示测试版构建完成

- 用户明确授权将重复影片去重和到底提示一起编译。测试程序及Release构建前均确认无主程序/测试进程占用、固定EXE独占访问通过；测试程序构建前已有测试EXE也独占访问通过。
- 测试程序编译42.29秒。执行精确去重2项、TVBox目录/分页/项目状态24项（含末页判定）、目录缓存3项、本地化2项，共31项通过，执行总耗时16.04秒。仅本轮直接相关范围，未执行全量或重复未变化模块的既有检查。
- Release编译94.08秒成功，仅更新固定target/release/unity_yaml_viewer.exe；文件/产品版本1.4.4，AMD64，42,240,512字节，SHA-256 97B3F71A30B72B113B82507BF3DE3D4372D6E5A3752108D737E130E9D246AAAC。旁置.sha256已回读核对；target/v1.4.4-duplicates-build-verification.json及target/v1.4.4-build-verification.json已更新。
- 包含按片名/海报/完整播放列表精确核验合并、后台候选详情核验、按原始ID维护分页、末页确认状态缓存和底部文案“人家也是有底线的”，同时保留此前修复。未知/失败候选仍显示多份，跨站搜索/收藏/历史不做内容合并。
- 未运行GUI或真实源异步核验流程，候选详情核验后的海报合并、滚动继续翻页和末页文案实际显示待用户试用。版本保持1.4.4，未生成版本号副本、未发布。
## 2026-12-08 筛选底部按钮使用自然文字宽度

- 按用户截图，收起/清除按钮由平分整行改为按文字及常规内边距分配宽度，左对齐排列；按钮行仍固定高度，清除在无选项时禁用但不隐藏。长文案截断与悬停说明保留。cargo check --locked通过（12.69秒），不新增镜像布局用例；GUI待实测，未生成EXE。

## 2026-12-08 动态排序造成整页重复后继续翻页

- 用户动漫停在42部且无到底提示。当前缓存page1/page2各21条，page=2/total_pages=2/end_confirmed=false。实时动漫page3的21个ID与缓存旧page2完全一致，但page4有新数据，证明不是分类仅42部。证据target/pingguo-anime-pagination-probe.json。
- 漫剧缓存page1至page9共189个原始ID，去重后用户界面显示112部；实时page10的21条全部已在缓存，page11仍有16条缓存中没有的条目。大量显示去重与旧缓存/源排序变化并存，但数据未被判定损坏，不应删除用户缓存；证据target/pingguo-comic-pagination-probe.json。
- 原逻辑遇到整页没有新增ID就将pages设为当前页停止请求。现只按服务器声明的末页或空页结束；非末页重复页也推进页码、保留原始页并继续探测后续，单纯显示去重不结束分页。
- 为防止站点忽略页码或循环返回相同页，跟踪无新增ID期间的完整ID序列；同一内容重复返回三次才暂停并显示可重试错误，不显示到底文案。不同旧页可连续跳过，不因重复页数量较多就停止；取得新ID、确认末页、重载或点击重试时清除计数。
- 新增回归源码覆盖多页不同旧内容继续、同页循环三次暂停、新数据及真实末页重置。cargo check --locked --tests通过（最终5.74秒），只类型检查，未执行新增用例、未生成EXE。动漫/漫剧恢复后的自动追加和重试入口待GUI验证。版本仍1.4.4，七语言文案与关于摘要同步。
## 2026-12-08 苹果红果内部播放标识解析与错误位置

- 用户所示苹果剧84108“重回80这个黄脸婆谁爱当谁当”蓝光原画第一集，原始播放接口HTTP200/parse=0，但url实际是hongguo-7704243360042601496-1，并非HTTP视频或网页地址。原protobuf接口也只返回该内部标识及状态字段，不含直链；此前最终校验报“需要网页解析”不准确。证据target/pingguo-84108-play-probe.json、target/pingguo-hongguo-raw-play-fields.json。
- 同一运行订阅已有manjuhongguo接口。实际detail查到同剧series ID、41集；第一集play成功返回1080P/720P/540P/480P/360P等本地代理地址数组。仅核对元数据取址，未下载或播放影片，不等同实际播放验证。证据target/hongguo-series-7704243360042601496-probe.json、target/hongguo-first-episode-play-probe.json。
- parser新增苹果源hongguo-剧集ID-集数适配：仅匹配已知数字标识、已验证本地回环CatPaw苹果接口，派生同运行时manjuhongguo路由，校验返回剧集ID并按明确集数标签选集，再调用play取址。保留源推荐顺序选第一个有效HTTP地址，兼容清晰度名称/URL交替数组并保留请求头。两步共享30秒上限，各步最多15秒，支持阶段间取消；不猜测公共网页地址，不把私有标识发送到未知第三方解析服务，不承诺其他内部协议或失效上游可用。
- 未解析内部标识改报准确的内部ID未转为视频地址；保持RTP/RTSP直链及已有配置JSON/网页解析路径。右侧选集面板移除重复播放错误正文，原解析失败仍传入播放区“发生错误”按需展开。设置保存错误的独立反馈未改。
- 新增内部标识/直链兼容、本地模拟两步取址及精确集数、选集栏无重复正文3项回归源码。cargo check --locked --tests通过（最终5.40秒），尚未执行新增用例或生成EXE；真实播放、切集、缓存代理与失败恢复、错误显示GUI待验证。版本1.4.4，七语言错误文案和关于摘要同步。
## 2026-12-08 本轮测试包构建核验

- 已获用户明确编译授权，测试程序编译与 Release 编译前均检查主程序进程及固定 EXE 独占访问，无占用。
- 测试程序编译 30.14 秒；定向用例执行 14.61 秒，43 项通过（解析器 5、选集 11、TVBox 主逻辑 25、本地化 2），未执行全量测试。测试程序通过等待进程结束取得真实退出码，首次直接启动未取得结果，不计为用例失败。
- Release 编译 94.00 秒，固定产物 target/release/unity_yaml_viewer.exe，版本 1.4.4，大小 42366976 字节，SHA-256：3B3E78B9BDC6FAC574B81B4093B9FDF7EC718266163134692100B02B26382006。
- 本次包含红果内部标识取址、清晰度数组兼容、选集栏重复错误移除、重叠分页继续加载及筛选底部按钮自然宽度左对齐。真实播放、切集、滚动及界面展示仍待用户运行验证，未发布。
- 构建核验记录：target/v1.4.4-hongguo-build-verification.json；已更新通用核验记录与本地 SHA-256 文件。
## 2026-12-08 用户实测反馈：红果播放与分页

- 用户确认本轮测试包中《重回80这个黄脸婆谁爱当谁当》可正常播放和切集，验证了该剧的红果内部标识取址流程。
- 用户确认动漫、漫剧分类均可继续向下加载，验证了此前因重叠分页导致停止加载的问题修复。
- 本次确认范围仅限上述实际反馈，不扩展为所有红果剧集、全部分类或全量功能验证通过；不触发版本升级、重新编译或发布。
## 2026-12-08 固定影片底栏与回到顶部

- 影片列表底栏统一为固定交互行高度，主页、分类及到底提示不再切换不同预留高度；加载数量、重试、到底提示均放在同一行。
- 底栏右侧增加“回到顶部”，离开顶部后显示，到顶部隐藏；点击仅重置当前列表滚动位置，不清空已加载影片或筛选，并同步分类滚动记忆。
- 同一影片列表渲染入口覆盖分类、主页、搜索、收藏及观看历史。新增按钮文案包含七语言翻译。
- 未生成新 EXE；编译检查与界面验证结果见后续记录，固定底栏、按钮显隐及滚动需运行验证。
- 补充确认：到底提示居中，左侧“已加载 × 部”，与右侧“回到顶部”共用固定高度底栏，不再单独占行。cargo check --locked 通过（5.25 秒）；未生成 EXE，实际界面待运行验证。
- 最终布局按用户确认为左／中／右：加载数量／到底提示／回到顶部；提示居中绘制，不增加底栏高度。最终 cargo check --locked 通过（4.89 秒），EXE 尚未更新。

## 2026-12-08 播放错误详情长网址排版

- 根因：Label 接收 LayoutJob 时会按父布局重写对齐与两端对齐属性，导致此前设置的左对齐和 justify=false 被覆盖，长网址字符被拉开。
- 改为先生成左对齐、自然字符间距的 galley，再交给 Label 显示。保留完整错误文本、自动换行、240 高度滚动及原有操作，不改变播放错误内容。
- 新增针对两端对齐父布局和长网址的回归用例，检查最终绘制 galley 左对齐、不两端对齐、换行及宽度约束；本轮仅允许编译检查，用例尚未执行，EXE 未更新。
- cargo check --locked --tests 通过（6.61 秒），仅检查含回归用例的源码；未执行测试、未生成新 EXE，实际弹层显示待运行验证。

## 2026-12-08 咕噜短剧404与网页嗅探误选接口

- 用户报告咕噜秒播短剧《功夫女足》玫瑰4K第一集404与《风生水起》爱奇艺第一集无效输入。核对对应资源分别为444869、1442。
- 功夫女足：本地服务重新取址返回 parse=0，带来源 User-Agent 发出仅响应头请求仍为404、application/xml；证据指向上游地址失效或不可用，不将其称为缺少网页解析，也不保证更换解析可修复。
- 风生水起：本地服务返回 parse=1 和爱奇艺页面，已有流程进入网页嗅探。发现嗅探在请求阶段仅凭扩展名提前接收URL，可能将爱奇艺 data.video.iqiyi.com 的 .ts 调度接口误交播放器，与截图无效输入相符；未直接抓取该次历史响应正文。
- 修复：取消请求阶段按扩展名抢先选址，只在响应阶段接受2xx及明确媒体Content-Type；二进制通用类型还需媒体扩展名，拒绝JSON、HTML、XML及非成功响应，保留捕获请求头与原有超时取消。该判断不保证源站所有媒体可解码，也不新增绕过会员或受保护内容的能力。
- 新增回归源码覆盖.ts接口JSON等非媒体响应、404、重定向、扩展名缺失媒体及通用二进制媒体。尚未执行用例，EXE未更新；咕噜爱奇艺实际解析播放待运行验证。
- 本地证据：target/gulu-kungfu-play-probe.json、target/gulu-kungfu-head-probe.json、target/gulu-fengsheng-play-probe.json；未下载视频。
- cargo check --locked --tests 通过（6.50 秒）；仅源码与回归用例编译检查，未执行用例或重新生成 EXE，真实解析播放仍待验证。

## 2026-12-08 底栏、排版与嗅探测试包构建核验

- 用户明确授权本轮编译；测试程序及Release构建前检查主程序进程与固定EXE独占访问，均无占用。版本保持1.4.4，未发布。
- 本轮包含固定高度底栏（左侧加载数量／中间到底提示／右侧回到顶部）、顶部隐藏回顶按钮、自然字距左对齐错误详情与明确宽度上限、按成功媒体响应嗅探而非仅凭请求扩展名。
- 初次错误排版回归发现父布局可用宽度超过640上限，已修正LayoutJob显式宽度约束。测试程序初次编译24.95秒，修正后编译15.66秒，合计40.61秒。
- 最终定向测试36项通过，执行耗时17.07秒（解析器6、错误详情2、TVBox主逻辑25、本地化2、本地WebView2集成1）。WebView2集成先返回.ts调度JSON，再返回无扩展名video/mp4，确认跳过接口并保留User-Agent；这是本地嗅探验证，不是实际视频解码或源站播放验证。未运行全量测试。
- Release编译90.30秒；产物target/release/unity_yaml_viewer.exe，AMD64，文件/产品版本1.4.4，大小42234880字节；SHA-256：1C019F1D37BC9D4B12252C4695568C90C99D24BA41F20A3A022B1EC39D7CE911。
- 已保存target/v1.4.4-footer-parser-build-verification.json并更新通用核验记录、本地SHA-256文件。实际底栏布局、按钮点击以及咕噜爱奇艺线路解析播放仍待用户运行验证，上游玫瑰4K的404不在本次解析修复保证范围。

## 2026-12-08 用户实测：咕噜爱奇艺线路

- 用户确认此前《风生水起》的爱奇艺线路已能播放，验证本轮媒体响应嗅探修复在该线路有效；不扩展为全部爱奇艺资源通过。

## 2026-12-08 苹果漫剧失效红果ID兼容

- 苹果漫剧《荒年来袭，携幼子种田王爷寻来》（207985）返回hongguo-7712940042163618338-1；同订阅红果详情返回500“红果详情为空”。直接核对上游元数据为code=0/SUCCESS但video_detail_data=null，不能把这类适配器500直接解释为上游HTTP500。
- 同订阅搜索找到有效ID7704586051527920664；片名、完整简介与397集数量一致，详情集号按1至397连续，首集取址返回parse=0及5组清晰度地址。只取元数据，未下载视频或实际播放。
- 兼容：原详情失败时，在同一订阅红果接口搜索片名，仅核对至多3个同名候选；片名、非空完整简介、集数与连续集号均一致且候选唯一时回退，仍按明确集号取址，不按位置猜集。无上下文、不匹配、多解均不切换，保留原失败；共用30秒总时限与取消。
- 影片核对上下文只传本地解析器，不加入源站play请求。原ID可用时仍走原路径，不修改用户订阅或源文件。
- 新增回归源码覆盖错简介、错片名、错集数、乱序集号，以及原详情500→搜索→候选核对→指定第二集取址；未执行用例，实际播放待验证。

## 2026-12-08 详情页背景与矢量操作按钮

- 详情卡片以当前海报放大裁切作为底图，叠加深色遮罩；左侧清晰海报，右侧标题、来源、元信息与可展开简介，窄区域上下排列，底部选集及播放偏好保留。
- 简介下集中显示播放／续播、收藏、换源搜索三个自然宽度按钮，播放操作突出显示，保留观看历史对应集与进度。换源搜索沿用影片名搜索入口。
- 图标使用矢量绘制：播放与放大镜复用现有图形；收藏新增五角星矢量轮廓，收藏后即时实心、取消后恢复线框，同步原有自动保存。新增文案含七语言。
- cargo check --locked --tests通过（6.15秒），未生成EXE、未执行新增用例；背景、按钮、窄窗口布局和续播点击需运行验证。
## 2026-12-08 详情页与红果失效ID测试包核验

- 用户明确授权编译，测试程序编译与Release构建前均检查主程序进程及固定EXE独占访问，无占用。按用户要求停止处理《功夫女足》玫瑰4K的404资源。
- 测试程序编译33.95秒；定向用例执行15.73秒，46项通过（解析器8、选集11、TVBox主逻辑25、本地化2），包含失效ID回退、元信息不匹配拒绝及按集号选址。未运行全量测试。
- Release编译94.72秒；固定产物target/release/unity_yaml_viewer.exe，AMD64，文件/产品版本1.4.4，大小42361344字节；SHA-256：99BE65D0DE3E11605628E10605BB9A4CF1A4BF5473E72F63C6F22204ABC2CF70。未额外复制EXE，未发布。
- 本轮包含压暗海报背景、播放/续播/收藏/换源操作、矢量星形收藏状态切换，以及同订阅内严格验证后的红果失效ID回退。保留此前已验证的爱奇艺嗅探修复。
- 本地核验记录target/v1.4.4-detail-hongguo-build-verification.json；已更新通用记录及本地SHA-256文件。实际详情页布局、收藏星切换和该漫剧播放待用户运行验证，不以定向测试代替界面实测。
## 2026-12-08 收藏底色与详情背景圆角

- 按用户要求，详情页已收藏按钮使用绿色底色，保持白色实心矢量星与文字；取消后恢复半透明底色及线框星。
- 大海报背景改为带纹理圆角矩形，与底色、深色遮罩统一8逻辑像素圆角，避免只改遮罩而图片四角仍方形。

## 2026-12-08 重试占位布局与选集状态

- 取址未完成、媒体信息读取中、读取失败共用与正常播放相同的视频/侧栏/控制条区域划分；加载提示绘制在占位区内部，不再通过新增行改变右侧选集区域。
- TVBox无媒体信息时保留两行媒体信息的空间，并复用当前界面已测得的信息栏高度；全屏沿用无信息栏规则。未解析错误弹层不占主布局行。
- 同集同线路重试成功时保留用户当前浏览的线路与分组，真正改变播放集或线路时才同步选集位置。既有切线取消旧请求逻辑继续保留，不重新请求影片详情。
- 新增回归源码覆盖正常媒体/加载/错误/未解析占位的画布与侧栏矩形一致；扩展同集刷新用例核对线路及分组保持。

## 2026-12-08 橘汁平台网页与无效响应核查

- 用户确认B蓝光、QY可正常播放。QY为爱奇艺，YK为优酷，QQ为腾讯；不能仅凭线路名判断实际返回内容。
- 大医说（139196）YK源返回parse=0、v.youku.com/v_show/*.html，原流程将网页交给FFmpeg。现对严格匹配的优酷、爱奇艺、腾讯、芒果播放页路径，即使源错误标为直链，也进入已有网页解析；不匹配CDN和近似域名，保留原有正常爱奇艺媒体响应嗅探。
- 橘汁超级异兽金刚哥斯拉（594601）自建4K响应头为video/mp4、200；NS蓝光接口响应为application/json，正文code=202、解析失败、url为空，不是有效HLS清单。大医说QQ第一集本次头请求为404/text/html；不宣称这些上游资源已修复。
- 针对TVBox探测到的1×1 PNG等静态图片且没有音频，改为明确提示“播放地址返回占位图片，未取得有效视频”，不再接纳为视频并持续解码。该判断限播放剧集入口，不影响普通图片或其他有效音视频。
- 新增平台页/CDN分类与占位图防误伤回归源码；cargo check --locked --tests通过（5.86秒）。尚未执行新增用例、未生成EXE；实际优酷嗅探、占位布局和按钮圆角待运行验证。
## 2026-12-08 视频占位、优酷解析与样式测试包核验

- 用户明确授权编译；测试程序与Release构建前检查主程序进程和固定EXE独占访问，无占用。主程序版本保持1.4.4，未发布。
- 测试程序编译28.76秒；定向用例执行合计20.91秒，51项通过（占位布局/图片识别2、未解析占位1、同集重探测1、选集11、解析器9、TVBox主逻辑25、本地化2）。一次模糊名称筛选命中0项，已用准确名称补跑同集重探测1项，不将0项计入通过数。未执行全量测试。
- Release编译137.61秒；固定产物target/release/unity_yaml_viewer.exe，AMD64，文件/产品版本1.4.4，大小42434560字节；SHA-256：F641F63603E3AD4127CB13B4CCC0143FB42752C96EA7B20955A35FED874C5926。
- 本次包含视频占位及侧栏稳定布局、同集重试选集保持、误标直链的平台网页转解析、TVBox占位图片错误提示、已收藏按钮绿色底色和海报背景/遮罩统一圆角。
- 已更新target/v1.4.4-placeholder-youku-build-verification.json、通用核验记录与本地SHA-256文件。实际优酷播放、布局、绿色按钮和圆角效果仍待用户运行验证；不宣称上游NS解析失败或QQ的404已恢复。
## 2026-12-08 错误徽标单行与详情背景满宽

- 未解析错误浮层的初始宽度很窄，按钮按宽度自动换行导致“发生错误”变竖条；错误按钮显式使用Extend单行布局，按自然文字宽度分配。新增窄浮层回归源码检查最终文本只有一行。
- 详情背景宽度跟随内容最小尺寸，短简介时卡片收缩。详情卡片显式保留完整可用宽度，使纹理、圆角底色和遮罩铺满横向可用区域，不改变左侧海报尺寸。

## 2026-12-08 橘汁无效代理回退与误标网页响应

- 用户确认《大医说》YK优酷线路已能出画面，保留该处理流程。
- QQ：橘汁《康熙王朝》（128025）QQ选集原始base64 JSON中保留腾讯v.qq.com播放页，源play却返回IP代理m3u8；本次重新取址后只请求响应头仍为404/text/html。新增受限回退：原始选集确实含已知平台播放页且代理响应为图片、JSON/XML、HTML或明确HTTP错误时，回到该原始页面解析，不按线路名猜URL，不覆盖正常媒体或不明确响应。
- 原始页面仅接受严格匹配的已知平台域名/播放页路径；base64解码上限64KiB，使用已在依赖图中的base64 0.22.1并新增直接依赖，Cargo.lock同步。跨源回退仅保留User-Agent，不把失败代理的Cookie、Authorization等传给平台。
- 对无媒体扩展名的HTTP直链，以最多4秒的HEAD请求检查响应，确认HTML才进入现有网页解析；头请求不支持或失败按未知处理，不将其直接判为无效。检测及解析共用已有总期限和取消检查。
- 《旗安84的奇趣民宿第二季》（728665）VIP4K是mh.yichengwlkj.com/drama页面，本次HEAD为200/text/html，已覆盖误标网页转解析；OO蓝光本次为403，B蓝光独立HTTPS头请求也失败，尚无证据可通过通用解析恢复，不宣称已修复这些上游访问问题。
- 《上交修仙界》（475355）VIP短剧返回zijian_7639964716827167768_1，没有有效URL。同订阅红果该数值ID是70集且简介不同；另一个同名同简介候选7595783977646967870为93集，而橘汁为163集。未强行映射，内部标识转换仍未解决，不能写为已支持。
- 新增回归源码覆盖原始平台页提取、非平台拒绝、响应分类、HEAD不读取媒体正文。cargo check --locked --tests通过（6.18秒）；未执行新增用例、未生成EXE。实际QQ回退、VIP4K网页播放及两项布局修复待运行验证。
- 本地诊断仅获取详情/取址元数据及响应头，未下载视频；记录见target/juzhi-multiple-heads.json及各线路本地probe文件。
## 2026-12-08 继续定位：VIP短剧拼接分组与来源IP限制

- 补充并纠正前一轮“163集与70/93集不匹配”的判断：检查橘汁《上交修仙界》VIP短剧全部原始选集标识，前70项均为zijian_7639964716827167768_<1..70>，后93项为zijian_7595783977646967870_<1..93>，来源把两组拼成163项并把后组显示编号改成71起；不是单个163集版本。
- 已补通用zijian组内解析：识别来源base64 JSON且vodPlayFrom=duanju，按当前选集所携带的完整原生series ID统计其组内数量，再复用同订阅红果接口。原生ID、片名和组内集数一致才接受详情，最终按token内真实集号查找播放地址，不用外部显示编号猜集，不改变现有列表顺序或持久化选集索引。
- 两组分别实查详情及第一集play，均返回parse=0与5组清晰度地址。这里只验证取址元数据，未下载或实际播放视频；不能将后组第1集错误解释成原生第71集。
- 保留前一轮失效ID的唯一候选、完整元数据核对逻辑；新zijian桥接要求原始选集的结构和返回token一致，没有原始结构证明时不尝试套用。
- 新增回归源码覆盖拼接组内集数、外部编号3对应第二组内部第1集，以及橘汁zijian从原生ID详情到明确集号取址。普通不相关源和其他协议不增加猜测规则。
- 头请求误判保护：HTTP错误在同一4秒预算内再确认GET响应头，响应正文不消费；避免某些CDN只拒绝HEAD时误替换有效播放资源。新增HEAD403但GET媒体成功的回归源码。
- OO蓝光：本次GET仍为403，最多1KiB的错误正文明确为“the source ip is forbidden”；签名时间字段未过期且地址含whip来源IP参数。可确认来源IP被拒，不能仅凭403猜解码器、证书或已过期；本轮无合法可用的源端代理入口证据，未宣称已恢复。
- B蓝光：HTTPS响应头请求在Mozilla/okhttp两种UA下均ECONNRESET；同主机HTTP诊断也连接断开。问题发生在可读HTTP响应前，不是FFmpeg特有的解码故障，服务端或网络链路具体原因仍未确认，未改播放协议。
- cargo check --locked --tests通过（6.40秒）；未执行新增用例、未生成EXE。VIP两组实际播放和QQ/VIP4K回退均仍需运行验证；已确认可出画面的YK流程保留。
- 诊断记录：target/juzhi-zijian-raw-play-fields.json、target/juzhi-transport-probe.json、target/juzhi-http-headers-probe.json与两组native play元数据。
## 2026-12-08 播放失败自动换线设置

- TVBox设置新增“播放失败自动换线”，默认开启，修改即时生效并随工程自动保存。旧工程缺字段时按开启读取，不强制为补字段单独写盘；后续正常设置保存会补入字段，显式关闭值重开仍保持。
- 同一工程的已开播放器通过共享原子开关同步；关闭时取消尚未完成的自动换线，保留失败信息，取消后的结果不替换播放。手动选线/选集优先，取消旧请求并重置本轮失败记录。
- 在取址或实际播放失败且有多线路时，按线路顺序尝试同一影片的备用线路；按唯一集名或明确集号匹配，不同顺序可对齐，缺集或含糊重复编号跳过。单集影片可在单集线路间匹配，不扩展为跨站搜索或替换影片。
- 每轮每条线路最多一次，最多涉及16条线路（含原始失败线路）；全部失败后停止自动换线，用户可手动重试。只有单线路或开关关闭时沿用既有有界同线路重取址，不形成跨线路循环。正常片尾不触发失败换线。
- 换线保留可用进度与暂停/播放状态；明确换新集时从该集起播。持续成功播放超过5秒后可重置本轮失败记录。不同来源剪辑时长可能不同，不保证逐帧完全对齐。
- 新增回归源码：旧文件默认/关闭值持久化、共享开关按工程隔离、缺集/乱序/重复编号匹配、关闭取消待完成结果、备用线路耗尽停止。此前错误按钮、满宽背景、QQ回退及zijian分组修复一起进入本轮编译范围。
- 编译检查通过；定向测试与Release构建结果见后续核验记录，实际自动切线、用户操作优先及界面开关待运行验证。版本保持1.4.4，不代表发布。
## 2026-12-08 自动换线与待交付修复构建核验

- 用户明确授权编译，测试程序及Release构建前检查主程序进程与固定EXE独占访问，无占用。用户确认旧工程按默认开启读取，随之后正常设置保存补写，无需专门打开迁移写入。
- 测试程序编译57.76秒；定向用例执行16.71秒，61项通过（解析器14、选集/换线15、TVBox主逻辑26、错误徽标1、错误详情2、未解析占位1、本地化2）。覆盖旧字段默认值、关闭持久化、按工程共享、关闭取消待完成换线、缺集/重复编号、线路耗尽、zijian组内集数、HEAD误判保护等；未执行全量测试。
- Release编译87.50秒；产物target/release/unity_yaml_viewer.exe，AMD64，文件/产品版本1.4.4，大小42452992字节，SHA-256：378AE8B7F5AC97382319D1FE36315EE663CF9D1464EEBF70DD056E6DE534B18F。未复制额外EXE、未发布。
- 本次包含默认开启的自动换线设置、即时关闭与手动优先，及之前尚未生成EXE的错误徽标单行、详情满宽背景、QQ原始平台页回退、误标HTML解析、VIP短剧zijian拼接分组取址。保留已实测可出画面的YK优酷解析。
- 已保存target/v1.4.4-auto-line-build-verification.json，并更新通用记录与本地SHA-256。真实自动换线、QQ/VIP4K播放、VIP短剧两组播放与布局待用户运行验证；OO来源IP被拒和B连接断开未被宣称已修复。
## 2026-12-08 单线路VIP短剧片名格式兼容

- 橘汁《一见钟情顾影帝高攀了追妻有点甜第三季》（837198）单VIP线路为原生series 7715382198026652734、121集。同订阅红果详情ID和集数一致，简介去除HTML后完全一致，片名却为“一见钟情：顾影帝高攀了-追妻有点甜第3季”；此前严格原文片名比较导致取址前拒绝。
- 已补有限格式归一：忽略标点/空格，统一“第N季”的中文数字与阿拉伯数字写法，保留季号和其他正文。zijian原生ID有效时，只有片名格式等价、非空完整简介一致及组内集数一致才放行格式差异；原有完全同名的已验证原生分组路径保持。失效ID搜索也仍需唯一候选、完整简介和集数匹配。
- 新增回归源码覆盖第三季/第3季等价、第二十一季/第21季、季号不同、简介不同、集数不同拒绝。该121集首集实查play返回parse=0和5组清晰度地址；未下载或实际播放视频，新增用例尚未执行。

## 2026-12-08 详情背景高斯模糊与播放按钮白色

- 详情大背景增加独立高斯模糊副本，基于已加载海报的缓存图像异步生成，sigma=5源像素；继续双线性缩放、圆角、暗色遮罩。前方清晰海报、列表和其他贴图不被修改。
- 每个工程最多一个背景生成任务，最多缓存4张模糊背景纹理；正常海报加载后才派生，避免在渲染帧内重复模糊。背景未完成时显示原有深色底。
- 播放/续播按钮按用户要求保留蓝底，文字和矢量图标统一白色。

## 2026-12-08 拔刺403过期与先刷新后换线

- 橘汁《拔刺》（792604）NN蓝光的新代理yun2.jiexicn.top请求返回403，错误正文为expired；与此前OO的the source ip is forbidden不同，不能把所有403归为同一原因。
- 重新请求源play后立即访问，新URL与旧URL不同，在约1.19秒内返回200/application/vnd.apple.mpegurl，并确认少量文本以#EXTM3U开头。只读清单标记与错误文本，未下载媒体片段。证据：target/baci-denied-probe.json、target/baci-fresh-probe.json。
- 恢复顺序调整：多线路且开启自动换线时，实际播放失败先为当前线路重新取址一次，仍失败或取址直接失败再试备用线路。每条线路每轮最多一次同线刷新和一次备用选择，原有16线路总界限、手动优先、关闭取消与成功播放后重置保留；关闭或单线路的原有有界同线重试不变。
- 新增回归源码验证先刷新当前线路、刷新失败才选择备用线路，并调整耗尽用例。该策略有助于短效链接过期，不保证IP被拒或源端权限限制可以恢复。
- 本轮最终cargo check --locked --tests通过（5.82秒），未执行新增测试、未生成EXE。单线路VIP实际播放、真实过期恢复、模糊强度与按钮白色效果均待运行验证。
## 2026-12-08 VIP片名兼容、背景模糊与地址刷新构建核验

- 用户明确授权编译；测试程序及Release构建前检查主程序进程和固定EXE独占访问，无占用。版本保持1.4.4，未发布。
- 测试程序编译30.29秒；定向用例执行15.87秒，62项通过（解析器15、选集/刷新/换线16、海报缓存3、TVBox主逻辑26、本地化2），包含片名季数格式兼容和先刷新当前线路再切备用线路。未执行全量测试。
- Release编译87.71秒；固定产物target/release/unity_yaml_viewer.exe，AMD64，文件/产品版本1.4.4，大小42249216字节；SHA-256：62DE888F896D9E46AAB41F092EF3D4773E7AB69ADBC28B65E06C180AED153292。未复制额外EXE。
- 本轮包含单线路VIP片名标点与第三季/第3季格式兼容、独立异步高斯模糊背景、播放按钮白字白矢量图标，以及播放失败先为当前线路重取一次地址再自动换线。
- 已保存target/v1.4.4-vip-blur-build-verification.json并更新通用核验记录与本地SHA-256。实际VIP播放、短效链接过期恢复、模糊强度和白色按钮仍待用户运行验证；不以局部测试代替实测，不宣称OO的来源IP限制或B蓝光连接故障已修复。
## 2026-12-08 用户实测与详情按钮调整

- 用户确认此前单线路VIP短剧已可播放；记录为该案例通过，不扩展为所有VIP资源已验证。
- 播放/续播按钮底色改为与顶部“文件”按钮共用theme::BLUE（0,127,255），保留白字和白色矢量播放图标。
- 三个详情按钮按文字可见字形mesh bounds居中，不再按完整字体行高居中，修正视觉偏下；实际显示待运行验证。

## 2026-12-08 NN与QQ的PNG包装MPEG-TS兼容

- 橘汁NN《拔刺》新清单200且#EXTM3U有效，首分片来自图片CDN。检查首64KiB：完整1×1 PNG结束后第120字节起有连续188字节TS包；直接ffprobe误判PNG，内存去除已验证前缀后的同一小段数据可识别H.264 1920×816和AAC。仅为探测验证，未保存媒体文件或进行完整播放。
- QQ《康熙王朝》本次新代理返回200/image/png，但实际正文是HLS清单；首分片也有完整PNG前缀，TS同样从120字节起。因此不能仅凭Content-Type把有效QQ清单回退掉，也不能把分片当成真实静态图片。
- 已补通用、受限包装识别：只在完整PNG结束之后验证至少6个连续188字节TS包（含同步字节、传输错误位和非零适配控制）后才移除前缀；前缀扫描有64KiB界限，不改普通PNG、普通TS、其他媒体或不满足证据的内容。
- 兼容同时用于HLS压缩分片缓存和直接兜底传输；修正剥离后的Content-Length、媒体类型和本地字节Range。原清单BYTERANGE/密钥/初始化资源继续走原有透传规则。
- 媒体探测若先将HLS识别为无音频的静态图片流，会通过同一兼容层再探测一次；该探测使用独立临时桥且禁用投机预取，不把PNG错误带入后续播放信息。
- 源地址检查遇到image/png等非媒体类型时，只读取最多2KiB核对清单标记；实际为#EXTM3U则保留，不按错误MIME强制回退平台页。
- 新增Rust回归源码覆盖真实PNG保留、PNG+TS识别、非TS拒绝、剥离后的长度/Range、MIME误标清单；扩展真实FFmpeg本地HLS用例，比较普通流与包装流在起播/拖动后的音视频输出，并核对探测可得到H.264和AAC。新增Rust用例尚未执行，待编译授权后定向运行。
- 当前《拔刺》OO重新取址后GET仍403，错误正文为the source ip is forbidden，与PNG包装不同，本轮未修复来源IP拒绝。

## 2026-12-08 次元动漫401授权诊断

- 《至高之力》（3907）CYC_Main第1集section52369，匿名请求官网/api/v2/sections/52369/play-url返回401 unauthorized。官网公开播放页也明确提示登录后观看，需要验证登录状态；未发现公开访客取址流程。用户说明没有次元账号。
- 源适配器把401等API错误吞掉为null，再统一抛500“次元城播放地址获取失败”。新增仅针对已识别次元适配器的内存兼容投影，保留实际401/403为对应HTTP状态及清晰错误，不把其他失败都解释成登录问题；未知版本不匹配则保持原源码。下载文件和校验哈希不修改，不执行登录、注册或读取账号凭据。
- 次元仍需要有效授权才能播放，本轮只修正错误诊断，未宣称恢复无账号播放。
- Node本地模拟回归7项通过（约1.79秒）；当前真实源投影匹配、语法检查、幂等检查通过。新提示补齐七语言，已知提示在源请求错误处本地化。
- cargo check --locked --tests通过（5.76秒）；未生成EXE。NN/QQ完整播放、分片兼容Rust解码用例、按钮效果及次元实际授权错误展示待运行验证。
### 2026-12-08 PNG 包装兼容测试包构建核验

- 经用户明确授权，编译前已检查主程序进程及固定 EXE 的独占访问；Release 编译成功，沿用 1.4.4，只更新 `target/release/unity_yaml_viewer.exe`，未发布。
- 测试程序编译 32.16 秒；74 项 Rust 定向用例全部通过，执行 25.78 秒。包括真实 FFmpeg 对普通与 PNG 包装 HLS 在起播、拖动后的音视频输出比较；需外部地址的在线 HLS 用例未运行。此前同份 Node 源码的 7 项回归通过，执行 1.79 秒，未重复执行。
- Release 编译 88.47 秒；核验版本 1.4.4、PE AMD64、大小 42,429,440 字节。SHA-256：`7A90F13C7FDDCD2E2916675436D906BCDAEB9D3D5F1FCA1D6CBD1527D7E67218`。本地校验文件及 `target/v1.4.4-png-hls-build-verification.json` 已更新。
- 本包包含 NN/QQ PNG 包装分片与错误 MIME 兼容、次元真实授权错误提示、详情按钮蓝底及文字居中调整。NN/QQ 真实线路完整播放、按钮实际视觉效果和次元实际界面提示仍待用户验证；次元无账号播放未实现，OO 上游拒绝来源 IP 未解决。本轮为定向验证，不代表全量功能通过。

### 2026-12-08 NS蓝光与VIP短剧追加修复（未编译）

- 用户确认上一测试包 NN、QQ 可以播放；OO 按用户要求不再处理。NS蓝光-2 因用户暂无具体样本而暂缓。
- 橘汁《大医说》（139196）NS蓝光-1 最新列表 102926 字节、1466.64 秒、含 ENDLIST；前 3 个分片均为 PNG 包装，第 120 字节开始连续 188 字节 TS。按实际 FFmpeg 扩展名参数直接探测误识别为 PNG、无音频。旧取址另见 HTTP 200 但 JSON 解析失败，尚未确认具体有效期。
- 已识别包装分片后，不再因一次失败禁用兼容桥接、退回无法解码的原始 PNG；普通 HLS 保留原地址回退。HLS 原始探测失败也尝试一次兼容探测，两次都失败时保留原错误。扩展本地 FFmpeg 回归样本覆盖 PHP 查询入口、图片后缀分片及禁止包装流原址回退。本轮 NS 完整实播及恢复分支待验证，尚未认定该代码隐患为截图唯一原因。
- 橘汁《符仙人符道之祖第六季》（786170）VIP短剧内部 ID 7681894244394470425；原生详情标题多冒号、同为265集，橘汁却为占位简介。原校验因此拒绝。仅在原生 ID 已核验、规范标题和集数一致时允许空或已知占位简介；搜索回退仍要求真实简介一致，不放宽不同季、集数及真实简介冲突。
- 实际原生提供方已返回本剧5组清晰度地址；只验证取址，未声明完整播放通过。新增占位简介、季数和集数保护回归。
- cargo check --locked --tests 首次通过（7.19秒）。新增/修改用例尚未执行，未生成新EXE；关于窗口七语言摘要同步，实际界面待验证。

### 2026-12-08 切站后分类栏串站修复（未编译）

- 用户在橘汁点击漫剧多次看到苹果的分类栏，稍后刷新才恢复橘汁分类。发现 apply_state 切站只清筛选定义、未清分类栏，分类接口不返回 class 时会保留旧站分类，并可能写入新站目录缓存。
- 切站同步清理分类栏；同站分类请求仍保留该站分类。缓存恢复无筛选定义时明确替换为空，不再保留当前定义。
- 目录缓存键增加元数据隔离格式标识，旧格式缓存不再命中，首次重新加载；不修改订阅、收藏和播放历史，也不删除用户工程。
- 新增切站后仅返回列表、同站保留分类、空筛选缓存恢复与旧缓存键隔离回归。cargo check --locked --tests 通过（6.95秒），新增用例尚未执行，未编译新 EXE。真实切站、漫剧点击和旧缓存重建界面待验证。七语言关于摘要同步。

### 2026-12-08 本轮定向回归结果

- 经用户编译授权，构建前主程序进程与固定EXE独占访问检查通过。测试程序编译成功，30.03秒。
- 62项Rust定向用例全部通过：压缩分片12项（另1项需显式在线地址的用例忽略）、取址解析17项、TVBox工程27项、目录缓存4项、本地化2项。等待各测试进程及收集日志共16.57秒，各测试报告执行耗时合计13.26秒。
- 包含PHP查询入口与图片后缀分片的PNG包装流真实FFmpeg起播/拖动音视频比较、包装流禁止回退原始PNG、VIP占位简介与跨季/集数保护、切站分类隔离及旧缓存键隔离。
- 未运行全量测试，未重跑本轮源码未变化的Node回归；真实NS线路、VIP整集播放及切站界面仍待用户验证。NS蓝光-2和OO按用户要求暂缓。


- 本轮Release已完成（93.35秒），固定路径EXE核验版本1.4.4、AMD64、大小42430464字节，SHA-256：F2AFB33D4E756D22784AD705AC07A111DFDCB89B2025FC10E000B90841F29CFF 。本地校验文件与target/v1.4.4-ns-site-build-verification.json已更新；未发布。包含本轮NS兼容恢复、VIP占位简介及分类串站修复。

### 2026-12-08 NS蓝光-1探测与起播交接追加修复（未编译）

- 用户确认橘汁VIP短剧通过；NS蓝光-1《大医说》仍失败，截图有H.264、AAC及1466.64秒时长，不能解释为完全未取址。
- 实际日志显示本地兼容入口起播报无效数据，并再次回退原地址。前一轮保护只在播放缓冲真正下载并识别包装分片后生效；探测缓冲独立销毁，起播尚未拿到分片时保护未覆盖。
- 只在兼容探测成功且确实识别PNG包装后，保留已验证的点播播放列表元数据，供后续音视频起播复用；以完整URL和请求头哈希隔离，保留真实重定向基址，不保存媒体内容。共享记录最多8项/4MiB/120秒，各播放入口局部快照也受8项/4MiB限制；新地址独立取址，普通直播媒体列表不缓存。
- 起播使用上述已验证快照时立即标记需要兼容，不再等首次分片到达才保护。非播放列表响应记录字节数并返回502，不把JSON当媒体或无声重定向；日志不输出令牌和响应正文。
- 有一次新取地址的两次并发GET均HTTP200但返回code201/202解析失败JSON；随后重新取址的先读/并发对照又均返回完整HLS。可确认上游存在间歇非媒体响应，尚不能认定并发为唯一触发原因，也未捕获截图当次响应正文。新快照交接减少探测成功后重复请求易变入口。
- 扩展真实FFmpeg回归夹具：原入口在两次探测读取后返回HTTP200错误JSON，播放/拖动应继续使用验证快照并输出与原始音视频一致的数据；新增断言包装流起播不退回原PNG、普通流仍能原址回退。
- cargo check --locked --tests通过（首轮7.72秒）；本轮修改用例尚未执行，未生成新EXE。真实NS起播和界面仍待验证，不宣称已解决全部源端解析失败。

### 2026-12-08 NS探测起播交接测试包构建核验

- 经用户明确授权，测试构建及Release构建前均确认主程序未运行、固定EXE独占访问可用。测试程序编译30.56秒。
- 13项定向回归通过：HLS分片12项、普通缓冲回退暂停位置1项；报告用例执行合计5.04秒，等待进程及日志收集8.79秒。另1项需显式在线地址用例忽略。真实FFmpeg比较包含源入口在探测后返回错误JSON时，复用已验证列表的起播/拖动音视频输出一致。未运行全量或重跑源码未变的其他模块回归。
- Release编译89.30秒；固定EXE版本1.4.4、AMD64、大小42554880字节，SHA-256：7E933AFE171151540E99DBE4A9BAB50ED04FA708971F1B0827638A944B46B6F4 。本地SHA文件、target/v1.4.4-ns-handoff-build-verification.json及当前核验记录已更新；未发布。
- 本包包含NS探测成功后的验证列表交接、包装流起播前兼容保护及非媒体列表诊断。真实NS播放仍待用户验证，不以本地模拟通过替代源站实测。

### 2026-12-08 按原始剧集ID拆组并兼容收藏续播（未编译）

- 用户授权按ID拆分，明确不编译；另确认NS蓝光-1实测通过。橘汁《龙在江湖》VIP100项实际为3个单集同名电影ID及1个97集短剧ID；其他NS线路2集为合集，保留原样。
- 仅当某原线路所有播放项均可完整识别duanju/zijian原始ID时按原始剧集ID拆组，保留组的首次出现顺序及所有原播放ID，显示真实内部集号，分组标签带ID及集数。未知或混合标识不猜测、不改组。原Movie ID、原线路名和订阅播放列表不改写，请求仍传原线路flag及完整播放ID。
- 收藏及历史仍使用原站点/影片键；偏好增存原播放ID和显示分组。首次加载按旧原始线路/选集位置定位播放ID再映射新组，后续优先按ID重定位；观看秒数、片头片尾及收藏状态保留，观看名称更新为真实集号。原ID缺失时保留旧进度但不将其应用于其他内容。通过正常工程保存持久化，未强制改写用户工程。
- 自动与手动集号匹配均阻止不同原始ID互相对齐，且原生分集与未知ID合集集数不同不自动对齐；合集仍可手动选集。各组独立自动下一集，不跨组连续播放。
- 新增3个电影+97集短剧+2集合集的映射回归，覆盖旧第100项到新第97集、其他线路索引移动、83.5秒进度与收藏保持、保存重载、源条目删改、未知列表不拆分及换线不串组。新增用例尚未执行。

### 2026-12-08 清空全站搜索不改浏览站点（未编译）

- 用户在短剧小猫浏览时清空保留的搜索文字，误跳回旧橘汁站点；搜索为全站搜索，无需绑定站点。
- 清空只关闭聚合搜索及清除查询，不再应用search_return或last_browse旧站点记录，也不取消当前目录pending/more加载，不修改分类、当前海报和滚动位置。若处于搜索页，保留当前浏览状态用于返回浏览页。
- 新增旧橘汁搜索返回记录、当前小猫分类与列表、350像素滚动及后台目录请求同时存在的回归；调整原搜索返回用例以遵守全站搜索不改站点语义。用例尚未执行。
- cargo check --locked --tests通过（代码检查6.07秒），未生成EXE，未运行测试用例；实际分组、收藏续播、手动合集切换、自动换线及搜索清空界面待运行验证。关于摘要七语言、用户指南双语、README双语能力概览已同步。

### 2026-12-08 剧集拆分与搜索清空定向回归

- 经用户明确编译授权，构建前确认主程序未运行且固定EXE独占访问可用。测试程序编译34.26秒。
- 65项定向Rust回归通过：选集18、解析17、TVBox工程28、本地化2。各测试报告用例执行合计8.75秒，等待测试进程与收集日志12.53秒。未例行运行全量及本轮未改动的媒体解码/Node用例。
- 通过场景包括原始3个单集电影加97集短剧拆组、2集合集原样、旧第100项与83.5秒进度映射到真实第97集、收藏内存状态与原Movie标识保留、偏好序列化重载、源条目删除/重排、原ID缺失不误套进度、自动换线不串组，以及搜索框清空不改当前站点分类列表滚动和后台请求。
- 以上为用例执行结果，实际界面分组显示、用户旧工程收藏及续播、合集手动切换与搜索清空仍待用户实测。


- 本轮Release构建成功（86.67秒），版本1.4.4、AMD64、固定EXE大小42546176字节，SHA-256：917A52714ADEE7AB6C1320AA0A7710AF176256ED5D9D3BE62FFE046CEAF659C1 。本地校验文件和target/v1.4.4-groups-search-build-verification.json及当前核验记录已更新。仅更新固定路径target/release/unity_yaml_viewer.exe，未发布。

### 2026-12-08 简化剧集分组标签（未编译）

- 按用户指定，拆分组显示为VIP短剧(1)、VIP短剧(97)等“原线路名(集数)”，悬停显示完整原始剧集ID。详情页与播放器侧栏共用入口；未拆分线路名称保持原样。
- 仅新增显示标签映射，不改变内部稳定分组名、原播放ID、原API线路flag及分组顺序，收藏和续播对应关系不变。用户指南双语及当前关于摘要七语言同步。
- 本轮为低影响UI显示修改，未新增镜像测试；仅执行cargo check检查，未生成新EXE、未运行界面，标签与悬停实际效果待验证。

### 2026-12-08 1.4.5 发布准备与后续 egui 分支基线

- 用户明确要求升级主程序到1.4.5并准备发布，计划次日开展egui框架升级；本轮已同步Cargo.toml/Cargo.lock主包版本、新版本记录及索引、CHANGELOG、七语言关于摘要和发布说明草案。
- 1.4.4确已正式发布；其开发期间追加的测试过程原样保留并注明归档到1.4.5。关于窗口1.4.4摘要按本地正式v1.4.4标签恢复，避免把尚未发布功能混入历史摘要。索引默认显示1.4.5、1.4.4两版，其他历史收起、重开默认收起规则不变。
- 当前分支仍为master，egui/eframe仍为0.31，未创建框架升级分支、提交或标签；PS插件独立保持0.1.0，未调整其发布状态。
- cargo check --locked --tests通过（23.80秒）；仅编译检查，未执行1.4.5完整测试或生成新EXE。主程序固定EXE仍为上一轮1.4.4测试包，缺少短分组标签和新版版本号，不能作为1.4.5发布附件。
- 发布前需按工程约定取得明确构建授权、重新检查程序占用，执行主程序完整Rust/Python/Node及相关媒体集成正式验证，记录忽略与未验证项；再构建固定target/release/unity_yaml_viewer.exe并核验版本、AMD64、大小和SHA-256。发布GitHub Release时才生成版本号附件，标题严格v1.4.5，正文只含用户功能更新，不上传重复SHA256SUMS。发布状态与线上附件核验完成后才能更新为已发布。
- 2026-12-09拟在完成发布核验后从v1.4.5基线建立codex/egui-upgrade开展框架升级；目前只记录计划，不提前创建分支或修改依赖，也未创建自动提醒。

### 2026-12-08 1.4.5 最终测试包已构建（未上传）

- 用户明确授权编译最后版本，测试构建和Release构建前均重新检查主程序进程及固定EXE独占访问，未发现占用，未关闭用户程序。
- 完整默认Rust串行916通过/33忽略/0失败，报告执行45.76秒，进程及日志48.07秒；Python43通过/1跳过（报告9.43秒）；Node7通过（报告1.57秒）；FFmpeg字幕格式及SSA/WebVTT两组集成通过（11.09秒）。忽略用例仍需用户素材/环境/显式在线地址，未作为已验证。PS插件未构建/发布。
- 测试程序编译67.39秒，Release编译97.37秒。固定target/release/unity_yaml_viewer.exe产品和文件版本1.4.5，AMD64，42467328字节，SHA-256：702434C3A90B94698F052E297438ACD20C8B7E5B6C20F10D9C54D9F3841AF8DA。
- 本地SHA文件及target/v1.4.5-final-build-verification.json、target/v1.4.5-build-verification.json已更新。含VIP短剧(97)短标签和悬停ID、剧集ID拆组及记录迁移、搜索清空不切站、此前媒体/过滤/缓存修复和1.4.5七语言摘要。
- 未启动新的GUI遍历，短标签和悬停、旧工程收藏续播、搜索清空、关于窗口重开/折叠等实际效果待用户最终确认。源码未变后不重复相同验证；后续若仅更新记录无须重编译。
- 未复制版本号EXE，未创建提交、标签、分支或上传GitHub Release。当前master，egui/eframe0.31及PS0.1.0保持；正式发布上传及远程核验完成后方可标为已发布，并从v1.4.5基线切框架升级分支。

### 2026-12-08 v1.4.5 已正式发布

- 用户确认Git已提交并授权发布；本地工作区发布前干净，本地及远程master均为f988af41e59038f72845d73c7534210109b729cc，构建输入未比成品更新，复用最终验证EXE，没有重编译。
- 程序占用和固定EXE独占检查通过后生成发布副本UnityYAMLViewer-v1.4.5-windows-x64.exe。Release ID473774733，显示标题/标签v1.4.5，指向用户提交；北京时间2026-12-08 21:26:25正式发布并设为主程序Latest，非草稿/非预发布。
- https://github.com/EkyoZZ/UnityYAMLViewer/releases/tag/v1.4.5
- 附件ID850579275，42467328字节，GitHub digest sha256:702434c3a90b94698f052e297438acd20c8b7e5b6c20f10d9c54d9f3841af8da，远程状态uploaded，与本地固定EXE和发布副本一致。先上传核验草稿附件再正式发布，发布后复核标签、正文、Latest和附件通过。
- PS插件发布元数据前后未变；公开正文只有用户更新，附件只有EXE，未上传SHA256SUMS。本地target/v1.4.5-release-published.json保留核验结果，正式标签已同步到本地。
- 本次回写版本记录、索引、CHANGELOG、发布说明和本交接文件，仅文档修改，尚未另行提交；不移动已发布标签。框架升级分支尚未创建，可从已验证v1.4.5基线继续。


## egui_upgrade：egui 0.37 与彩色 emoji 交接

- 目标已实现并完成主程序默认 Rust 回归和定向 Computer Use 检查，仍待用户最终验收；所有改动在 egui_upgrade 工作区，未提交、未合并或发布。当前测试版本保持 1.4.5。
- eframe/egui/egui_extras 为 0.37.0，Markdown 组件为本地 0.26.0；保持 Glow 后端与现有 glutin-winit 透明窗口补丁。小型 egui_compat 模块集中适配面板／弹出菜单及无窗口测试输出生命周期。
- 新版紧凑按钮不再意外换行；字幕设置子菜单保留独立开关点击区域，但按整个父菜单边界定位，并给滚动条预留宽度，左右边缘回归通过。
- 917 项 Rust 默认用例通过、33 忽略、0 失败，执行 57.61 秒。测试程序最近编译报告 25.25 秒；最终 Release 编译 102.38 秒。未重跑 Python、Node 或 PS 插件，未声称跨平台或全部 GUI 入口验证通过。完整范围见 docs/versions/1.4.5.md 的“本分支最终验证与测试产物”。
- Computer Use 已验证 emoji 文件名／正文／查找输入、Unity Inspector、Markdown 及 Unicode 复制、CSV、GPU 图片、深浅主题、设置排序、关于历史展开与重开收起、本地 GPU 视频、圆角透明悬窗及菜单、全屏恢复、字幕子菜单。深色主题已恢复，程序保留打开的本地验证页签。
- 限制：系统字体决定覆盖，当前 Windows 旗帜显示为字母，部分符号仍单色。原生对话框／网页／文档栅格化与导出使用各自渲染器；屏幕阅读器和所有组合字符编辑行为未完整认证。
- 固定产物 target/release/unity_yaml_viewer.exe：1.4.5，AMD64，48,166,400 字节；SHA-256 BAFEFCE61DB0D4E88BC2378BC6128F065215B3FF5E3FA562845BD620081DA1E3。target/release/unity_yaml_viewer.exe.sha256 与 target/egui-upgrade-build-verification.json 已更新。未复制版本号 EXE。
- 回归日志：target/egui-upgrade-tests-final.log；编译日志：target/egui-upgrade-test-build.log、target/egui-upgrade-release-final.log。本地素材：target/egui-emoji-fixtures。

### emoji 偏高修正追加

- 用户指出 Markdown 列表、链接和代码块的 emoji 偏高；现在仅将 Segoe UI Emoji 可见字形按字号的 20% 下移，不改变字宽、行高及换行。12／16／24／32 字号、比例／等宽字体的底部差缩至 -0.81～+0.41 逻辑像素。
- 本轮 2 项字体及 8 项 Markdown 定向回归通过，执行合计 1.33 秒；测试程序编译 21.94 秒，Release 编译 104.75 秒。未重复上一轮 917 项默认回归。Computer Use 已重新检查修正后表格／列表／下划线链接／代码块，主程序保留在示例页供用户确认。
- 最新固定 EXE：1.4.5、AMD64、48,167,424 字节；SHA-256 B6BD48ABA56972B68BBCD2046FB3C44E3E8FFE1B177178FC3313A20E46E3893A。本地 SHA 文件及 target/egui-upgrade-build-verification.json 已刷新，前一段哈希仅为修正前历史。工作区仍未提交、合并或发布。


## 2026-12-09 悬窗与 emoji 下划线跟进

- Windows 悬窗使用 DWM 系统圆角及阴影，视频占满客户区，移除旧阴影留白；上下控件统一 6 点边距，设置菜单保持打开。整窗不透明度仍为 20%～100%，用户接受菜单随整窗透明。字体不再调整。
- Markdown 混合 emoji 链接按可视行连续绘制下划线，保留 2 物理像素留白。CatPaw 源名原样保留；Android JSON 装饰名不同，不跨格式同步。剧集列表由用户截图确认正常。
- 88 项定向回归通过；用例执行合计 1.10 秒，测试进程等待 8.22 秒，测试程序编译 25.80 秒，最终 Release 报告 1 分 40 秒。运行验证覆盖窗口贴边、上下控件、菜单及透明度、全屏返回和 Markdown 留白；原悬窗设置已恢复。没有重跑全量、没有发布或合并。
- 固定 EXE target/release/unity_yaml_viewer.exe，1.4.5，48,138,240 字节，SHA-256 B3F1B6E847645648C65702E8183A6B622E3A230693F61BC42BA3A2A93D0821D9；本地 SHA 与 target/egui-upgrade-build-verification.json 已更新。详见 docs/versions/1.4.5.md 最新节。


## 2026-12-09 线路／分段滚动及渲染二次对比

- 悬窗各一排，左右箭头只滚动；用户已截图确认可接受。普通播放侧栏线路和分段各最多三行，分别垂直滚动，详情页行内布局保留。Computer Use 已验证两区到末尾且暂停的第82集不变。
- 用户否定了首轮仅覆盖率曲线／图标目标坐标的观感，不计优化通过。现改为不 hint 字形、Gamma 0.55、关闭亚像素分箱，emoji 0.20 em 加0.6点墨迹偏移；小齿轮走实际 resvg 0.37及旧alpha链路，字体文件与字号不变。旧版保留EXE使用独立配置 target/font-comparison/old-profile 已打开作实物对比；当前新版停在目录设置弹窗，渲染仍待用户确认。
- 47项定向回归通过，1项手动样本生成器忽略；执行1.29秒，进程等待6.90秒，测试程序编译33.09秒，Release报告1分35秒。未重复全量或构建PS插件。
- 当前固定EXE：target/release/unity_yaml_viewer.exe，1.4.5，48,330,240字节，SHA-256 E2A8D3C79B71F1183A775C121669BEC871601146B764D6BDEFDD1B6F63FB1006。已更新SHA及target/egui-upgrade-build-verification.json；仍在egui_upgrade未合并／未发布。真实悬窗设置与验证前一致。
- 本地回归材料 target/egui-emoji-fixtures/单行选集测试.utv、selector-sites.json；本次Node REPL中的本地HTTP测试服务监听127.0.0.1:61993，提供20条线路、每条520个本地视频入口。该测试项目重开需要测试服务，真实订阅不依赖它。


## 2026-12-09 目录设置齿轮最终跟进

- 用户已确认小字明显改善，本轮保留文字参数。目录齿轮的旧 SVG 恢复仍被反馈不清楚，改为在既有按钮区域内扩大可见轮廓，直接绘制 DPI 对齐的六齿与中心孔；其他设置图标及点击范围不变。
- cargo check 17.59秒通过；Release报告1分35秒。局部可逆绘制调整未重复测试程序编译或单元回归。Computer Use已查看图标并点击打开原目录设置弹窗，当前留在此处供用户对比；图标最终观感待用户确认。
- 固定 EXE target/release/unity_yaml_viewer.exe，1.4.5，48,333,312字节，SHA-256 C41272ED988F2E83B58BB50A867816EC10D84E79B237731B22EE4CDD491143F6；本地SHA与构建JSON已同步。此前本地选集HTTP服务已停止。egui_upgrade分支未合并、未发布。


## 2026-12-09 粒子悬浮控制与暂停时间回放

- 右下角共用图标面板，暂停后可修改时间，后台固定种子重模拟；停止清空归零。
- 针对性测试58通过、3忽略，执行0.67秒；测试编译53.11秒，Release编译91秒。2D实测暂停、1/3秒输入回放、停止、重播；拖动手势、3D/UI入口实际交互仍待确认。桌面工具最大化窗口坐标异常经系统菜单还原恢复。
- 固定EXE 48,250,880字节，SHA-256 4DD295FB5CE254D5398D8E6DF07A011AFF95488D0B122E3DBFDAEE24F66B1C5F。仍为1.4.5，egui_upgrade未合并未发布。


## 2026-12-09 粒子网格序列帧

- 生命周期 Grid 整张／单行序列帧与暂停时间回放同步；其他模式保留未支持提示。粒子测试9通过2忽略（0.07秒），测试编译38.62秒，Release95秒；真实火焰1.0/1.2/1.0秒回放实测。拖动手势与3D/UI入口尚未GUI确认。
- EXE 48,310,784字节，SHA-256 138D7840604296A633F04EF8BD3E69796584CA60F92407031033BBD636163CD2，版本1.4.5未合并发布。


## 2026-12-09 UIParticle 3D 与当前激活数量

- 无真实 Canvas 自身／祖先时，UIParticle/CanvasRenderer 不再阻止 3D；仅内存副本恢复 UIParticle 禁用的渲染器，不写 Prefab。真实 Canvas 路径保留。控制面板新增时间标签，仅显示当前激活数量。
- 29针对性测试通过、2忽略；粒子0.06秒、静态预览最终0.86秒；最终测试编译27.23秒，Release94秒。实际 vip_popup_idle_effect1 切3D可见粒子，激活数量5，暂停回放0.1秒为4，停止0，重播5。未执行全量测试或全语言GUI。
- 固定EXE 48,244,224字节，SHA-256 87B5792762921371E01E6EF8ABFB4C57A51C80A863007CD62752CFB9F5C1CDF3。版本1.4.5、egui_upgrade，未合并未发布。应用留在该特效3D播放供用户检查。


## 2026-12-09 视角与GPU绘制解耦

- 模型/粒子2D与3D复用GPU场景及播放状态，修复无Canvas UIParticle二维空白；Shader时间与播放时间同步。普通精灵专用拾取路径保留。Canvas两视角复用GPU图片/文字/轮廓/粒子绘制，3D旋转其平面布局，不恢复逐控件Z。CPU仍做布局、字体及资源准备，现有自定义材质、遮罩兼容限制保留。
- 49针对性测试通过、2忽略；静态21项0.04秒、模型18项最终0.24秒、粒子9项0.07秒、真实UI粒子Prefab1项23.67秒。最终测试编译27.78秒，Release93秒。
- Computer Use确认独立UIParticle的2D显示、0.1秒暂停/激活数4在2D→3D→2D保持；UI两视角图片文字正常，用户确认UI平面可正常旋转。未执行全量和完整材质/遮罩/七语言GUI回归。
- 固定EXE 48,363,520字节，SHA-256 6A39ABCDA7BB2C3E94862FBE2450244B77F1EC03A285679EC6801ACF3BDA7F33；1.4.5 egui_upgrade未合并未发布。程序留在UI测试页。


## 2026-12-09 粒子 Shader Vec4 到 Vec3 修复测试包

- 用户明确授权后，检查无运行进程且固定 EXE 可独占打开，Release 编译通过（Cargo 报告 1 分 40 秒）。固定 EXE 1.4.5、AMD64、48256512 字节，SHA-256 E0B481E6EB2763AC2CF7592CF87A7B0DFF1D61AC63B5EE737C002F6181E5CA2F；本地 SHA 文件及 target/particle-shader-build-verification.json 已更新。未重复源码检查，未执行测试用例或实际 GPU 场景验证；未发布。

### 2026-12-09 粒子与场景网格修复测试包构建核验

- 用户明确授权后，测试编译与 Release 编译前分别确认无运行主程序且固定 EXE 可独占打开。仅更新 target/release/unity_yaml_viewer.exe，版本 1.4.5、AMD64、48407040 字节，SHA-256 87609218FD7CBC53B8510C6D423F66BCF6A51D784FF307A2F3C6EC54EAD60489。本地 SHA 与 target/render-fixes-build-verification.json 已同步，未额外复制版本 EXE，未发布。
- 定向普通回归 85 项通过：Shader 19、Mesh 3、模型 19、粒子 9、静态预览 21、世界预览 14；另显式运行真实瀑布资源与灯塔预热解析各 1 项，共 87 项通过。普通用例报告执行合计 1.71 秒，真实资源 2.05／0.24 秒，合计 4.00 秒。初始测试程序编译 47.91 秒，补充真实资源及诊断用例后最终测试程序编译 30.65 秒；中间诊断编译不计入用例执行耗时。Release 报告 1 分 43 秒（进程 103.95 秒）。未运行全量测试。
- 真实瀑布初次检查错误假设该 FBX 必须有非白顶点色及第二套 UV；核对后改为逐三角形比对原始 FBX，确认其颜色通道存在但全为白色，仅一套 UV，缺失 UV2 保持零值。原材质、_Time.y、顶点颜色／UV2 传递通过资源检查；独立合成用例验证非白 RGBA 与非零 UV2 不丢失。瀑布仍有既有形状弧度与非 View Billboard 粒子限制，未宣称这些模块已实现。
- 本包同时包含 UIParticleOrder 分类移除、灯塔 Renderer Pivot 符号修正，以及原材质 Shader UV 动画／顶点色链路。实际 GPU Shader 编译、灯塔与 Unity 的画面对照、持续刷新开关与两视角 GUI、关于窗口七语言及折叠行为仍待运行验证；单元及资源检查不等同视觉验收。
### 2026-12-09 蝴蝶与粒子控制修复测试包核验

- 经用户明确授权，测试编译及最终 Release 编译前分别检查无主程序进程且固定 EXE 未被占用。最终固定 target/release/unity_yaml_viewer.exe：1.4.5、AMD64、48541696 字节，SHA-256 E2A46E84D1115C1EECF9C9F9BBCADDAB600B665E9008DB817BD82A96253A396A。旁置 SHA 文件及 target/butterfly-build-verification.json 已更新，未额外复制版本 EXE、未发布；未实施体积优化。
- 最终定向 51 项通过：粒子 9（0.07 秒）、静态预览 22（0.05 秒）、模型 19（0.01 秒），以及显式真实蝴蝶 Prefab 1（1.20 秒），用例报告执行合计 1.33 秒；初始测试编译 34.58 秒，最终测试编译 30.85 秒，中间诊断编译不计入用例执行。最终 Release 报告 1 分 54 秒（进程 115.02 秒）。未运行全量测试。
- 真实检查核验三个 ParticleSystemRenderer 在预览副本中恢复，三个发射系统均能准备并有存活粒子；蝴蝶／光点两个有材质的子系统进入场景绘制准备。最初对三个系统均可准备的断言暴露了光点随机常量重力未支持，已补上且最终通过；根系统本身没有材质，不算可绘制子特效。Velocity／Noise、Stencil 等现有限制仍保留提示，不宣称完整 Unity 动态及遮罩复现。
- UI／场景的根节点默认控制和选中粒子节点显示控制器、失配时具体错误、以及半球与随机常量重力已包含。GPU 最终画面、实际点击暂停／重播／停止／回放和 Mesh 混合交互、本轮关于窗口七语言及折叠状态未进行 GUI 验证，待用户复测。
### 2026-12-09 目录与水花修复构建／界面核验跟进

- 用户已授权编译。目标 EXE 占用检查通过后，初始测试程序编译 52.11 秒；普通定向 70 项通过（目录 2、粒子 10、静态预览 22、模型 19、世界预览 14、Mesh 3），另四个真实 Prefab 的解析与实际网格／拖尾材质准备两个资源用例通过。瀑布 3 个渲染器（1 个 Mesh 模板）、船水花 12 个（6 个 Mesh 模板）、星形特效 5 个、拖尾 1 个已准备；原弧度／尺寸／Local／Mesh 阻断已消除，ClampVelocity、Velocity、Stencil 等未实现部分仍明确提示。
- 真实拖尾资源还使用 rate over distance，初速度为 0，且 Prefab 内无移动动画。静态预览不会发射粒子或生成长尾；当前不执行游戏脚本或还原外部发射器运动，不能把材质准备通过描述为该拖尾已能静止播放。
- 首次 Release 构建通过（Cargo 报告 1 分 37 秒），启动本机固定 EXE 做 Computer Use 复核时发现目录栏被横向无限内容撑到窗口宽度上限。已在虚拟列表内显式约束 viewport 宽度，增加无窗口三帧宽度回归。测试 EXE 独占检查通过后重新编译测试程序 37.20 秒，目录 3 项通过（0.05 秒）；其余源码未变，不重复已通过的粒子等检查。目前共 73 项不同的针对性用例通过，非全量回归。
- 固定 EXE 当前仍是宽度修正前的验证构建，运行进程占用中；最终 Release 重编译与校验待完成。已按工程占用规则请用户关闭验证窗口并再次确认编译，未自动关闭程序或更换输出路径。目录筛选／清除／滚动／设置弹窗与实际粒子 GPU 画面尚需最终构建运行复核，不能将仅查看初始界面算作完整 GUI 通过。
- 最终界面连续交互复核发现上一轮三帧宽度测试未覆盖真实主题描边导致的逐帧膨胀；进一步修正搜索框内宽，明确扣除左右描边及边距，并改用按钮内部截断文件名，避免预排版文字与按钮内边距叠加。虚拟内容宽度同时限制为实际 clip viewport。回归使用真实的一像素外框样式连续绘制 100 帧，目录三项最终通过（0.27 秒）；先前三帧通过不代表该问题当时已完全修好。
- Computer Use 实测输入 lmdh 只显示三个 landmap_middehungle 文件，点击框内 × 恢复全部文件及原选中项；初始及上一轮运行包仍有目录撑宽，因此不把它们列为最终视觉验收。当前代码已通过加强回归，但最后宽度修正尚未进入运行 EXE；需关闭由助手启动的只读验证窗口后重编译。文件内容未编辑，保留当前源文件；未自动关闭程序。
### 2026-12-09 目录与粒子修复最终测试包交付

- 用户再次明确授权关闭由助手启动的只读验证窗口并编译；使用 Computer Use 点击该验证窗口关闭按钮，随后确认主程序进程已退出且固定 EXE 可独占打开。最终 Release 编译通过，Cargo 报告 1 分 57 秒（进程 117.29 秒）。编译后未重新启动验证窗口，未自动打开安装器或其他程序。
- 固定 target/release/unity_yaml_viewer.exe，版本 1.4.5、AMD64、48634368 字节，SHA-256 316BD742C737CEF0163799A9DAD24565FF4B3C94314AFAC0BAB790B2DBD97B96。旁置 SHA 文件及 target/directory-water-build-verification.json 已同步。仅更新固定 EXE，没有复制版本号 EXE，没有发布或实施体积优化。
- 本轮共 73 项不同针对性用例通过，未运行全量测试。普通首轮 70 项报告执行合计 1.38 秒，真实资源 2 项合计 8.02 秒；目录三个用例最终重跑 0.27 秒（包含重复用例，不额外计入不同用例总数）。初始测试程序编译 52.11 秒；最后补强真实描边及 100 帧宽度回归后的测试编译 22.45 秒。中间诊断和编译耗时不计入用例执行时间。
- 最终包包含搜索外框扣除描边／内边距、文件名由控件内部截断及虚拟内容约束实际 clip viewport 的完整宽度修正。真实主题一像素描边连续 100 帧回归通过；筛选 lmdh 仅三个文件、框内 × 清除恢复列表及选中项已在原生界面验证。最后宽度修正经回归及 Release 检查，未再次原生启动验证，不宣称最终宽度 GUI 验收通过。验证期间已保存 folder_width=1165.6，用户首次打开可将分隔线拖回所需宽度；未擅自改写用户配置文件。
- 瀑布、船水花、星形效果和拖尾的真实资源准备检查通过，但完整 GPU 画面对照仍待用户测试。拖尾示例依赖 rate over distance 与外部发射器移动，静止 Prefab 不会产生粒子或长尾；Velocity、ClampVelocity、Stencil 等既有限制保留。关于七语言及折叠状态未再次 GUI 复核。未合并、未发布。
## 2026-12-09 粒子限速／噪声测试包

- 当前固定 EXE：target/release/unity_yaml_viewer.exe，1.4.5，AMD64，48549376 字节；SHA-256 F150C3F87ABD492907E14042FA3FFFD7BF21E2D15D5F725B540F1FA7206C6256。本地 .sha256 和 target/particle-dynamics-build-verification.json 已核验。
- 已获用户编译授权并检查目标占用，84 项针对性回归通过；测试编译 55.04 + 14.80 秒，用例执行合计 10.40 秒，Release 编译 101.41 秒。首次雨效预期数量错误已纠正，最终全部相关用例通过。未全量测试、未正式发布、未自动启动 GUI。
- 新增 src/particle_preview/dynamics.rs，限速、阻尼、阻力及 Curl Noise 使用确定性近似轨迹缓存，与 Mesh／Billboard／拉伸／拖尾共享；真实烟花四组锚点及动态模块、真实雨效和第三组水纹已检查。具体实现与数值限制见 docs/versions/1.4.5.md。
- 待用户在新 EXE 中与 Unity 对照烟花、灯塔、水纹及雨效画面；不保证原生噪声和阻尼逐点一致。Stencil、脚本驱动移动及其他提示限制仍有效。版本保持 1.4.5，未执行体积优化。

## 2026-12-09 后续特效与层级测试包

- 最新固定 EXE：target/release/unity_yaml_viewer.exe，1.4.5，AMD64，48654848 字节；SHA-256 A192E27DD83DE1326895A76F5286F45B164A347ED37CD30566F3F7549CE69A79。本地 .sha256 和 target/remaining-effects-build-verification.json 已更新，未创建版本号副本或发布。
- 91 项针对性回归通过，用例执行合计 11.08 秒；测试构建进程 64.40 秒，修正 Image 路径后的重编译 Cargo 28.66 秒；Release 进程 104.43 秒。未全量测试、未自动启动验证窗口。
- 新增 Image GPU 材质路径（Package Shader、UnityUI 兼容、UV 流动／扰动、源图主纹理、独立时钟），随机常量延迟、轨道／径向速度与速度倍率、Mesh 三轴初始旋转与方向修正、m_Children 层级顺序、未激活的普通空状态提示。
- 用户确认通过：烟花、landmap_middehungle_effect_01 瀑布水纹、ui_supply_station_motorboat_effect_03 临时激活后效果；新修改仍需画面对照，特别是船尾 Mesh 朝向。Image 材质准备回归已通过，但未运行 GL 视觉检查。动态模块为确定性近似，Stencil 等原有限制保留。

### 2026-12-09 Mesh Pivot 与三轴方向针对性验证完成

- 最终 30 项不同针对性用例通过：particle_preview 21、folder_browser 3、render_system::mesh 3，以及显式真实 water002 尺寸、真实水纹材质准备、真实水纹发射器解析各 1 项。用例报告执行合计 10.35 秒；未运行全量测试。
- 测试程序初次编译进程 37.73 秒，三轴方向修正后的最终测试编译进程 28.47 秒；最终 cargo check --tests 6.05 秒，git diff --check 通过。编译耗时与用例执行耗时分别记录，结果保存在 target/cap-direction-test-results.json。
- 主程序已退出，但此前检测到固定 EXE 运行占用，最终 Release 仍等待用户再次明确确认。当前主 EXE 尚未包含连续关键词查找、新提示、非单位 Mesh Pivot 与逆 Euler 三轴方向修正；船尾及弧形水 01／03、固定尺寸 02 的最终 GPU 对照仍待新包验证。

### 2026-12-09 水花方向与关键词查找测试包交付

- 用户再次明确授权编译，构建前重新检查主程序无运行进程且固定 EXE 可独占打开。Release 编译通过，Cargo 报告 1 分 38 秒，进程 98.94 秒；未重复已通过的 30 项针对性测试，未运行全量测试。
- 固定 target/release/unity_yaml_viewer.exe：1.4.5、AMD64、49080832 字节，SHA-256 80660E1AEC6BDDC27C7198F64AE19560FD7BF622692DA185865649E5C6E3ADCC。旁置 .sha256 与 target/cap-direction-build-verification.json 已核验；未生成版本号副本，未发布，未进行体积优化。
- 本包包含连续关键词筛选及关键词查找提示、非单位 Mesh Pivot 尺寸换算、三轴逆 Euler 方向修正。未自动启动程序；船尾位置与弧形水 01／03、固定尺寸 02 的最终 Unity GPU 画面对照仍待用户确认。

### 2026-12-09 船尾视觉确认与弧形水朝向跟进

- 用户确认最新测试包的 chessactor_boat_01_water_effect 正确，保留 Mesh Pivot 与船尾旋转实现；此项不再列为待确认。
- 用户反馈 ui_climb_water_effect 流向正确，但弧形 Mesh 翻转，固定尺寸的 mesh_02 同样翻转。上一轮 XYZ 全部取反的修正范围过大，先前方向断言只验证局部 Z 的投影，不能证明网格外形正确。
- 三轴路径恢复序列化 X／Y 网格倾角，保留当前粒子 Z 角转换；顶点、法线、切线共用。真实三层回归改为检查倾角与凸面朝向，包含固定尺寸 02。Shader 时间、UV 速度、网格资源、船尾和标量旋转路径不改。新朝向与流向组合尚待新 EXE 视觉确认，不宣称完成验收。
- 当前仅进行源码修正和 cargo check --tests；未生成新测试程序或主 EXE，实际新增断言尚未执行。关于摘要七语言同步标记三轴 Mesh 待视觉复核。

### 2026-12-10 弧形水 Mesh 倾角修正测试包

- 用户明确授权编译；测试构建与 Release 构建前分别检查主程序无运行进程且固定 EXE 可独占打开。粒子针对性回归 21 项通过、3 项忽略，用例执行 2.02 秒，测试程序编译进程 30.68 秒；未运行全量测试。
- Release 编译通过，Cargo 报告 2 分 11 秒，进程 131.86 秒。固定 target/release/unity_yaml_viewer.exe：1.4.5、AMD64、49083904 字节、SHA-256 71084186B37C6E49B9B0916A80B58A9643A9A0363F6AA26C76F14F5D1A7E174C。旁置 .sha256 与 target/mesh-tilt-build-verification.json 已同步，未生成版本号副本、未发布、未自动启动程序。
- 本包恢复三轴 Mesh 的 X／Y 倾角并保留粒子 Z 角转换，针对 01／02／03 翻面反馈；不修改用户已确认正确的船尾路径。数据回归通过不代表网格形状与流向组合已视觉验收，新包仍待用户与 Unity 对照。

### 2026-12-10 ui_fireworks002_effect 纸片与受力补齐

- 用户反馈与 Unity 差异明显。只读分析真实 Prefab：caidai 使用 4×4 贴图序列、RotationModule.separateAxes=1（X 为零，Y 为 ±π/2 rad/s，Z 为约 ±2.443 rad/s），旧逻辑因此拒绝整层，导致金色纸片缺失。star1_round 还使用 Local ForceModule，Y 随机范围 -200 到 0，原预览只有警告而未计算加速度。
- 支持生命周期 X／Y 角速度积分，配合已有 Z 旋转生成 Billboard 深度、法线与切线，保留发射器缩放；Mesh 路径同步支持分轴生命周期角度。未启用分轴旋转的既有绘制路径保持不变，不改变先前水花初始倾角规则。
- ForceModule 支持 Local／World、常量／随机常量／曲线／双曲线与每步随机重取，受力使用旋转方向而非发射器尺寸缩放。进入现有有界轨迹积分，组合重力、速度、阻力、限速和噪声；暂停／回放复用缓存，变换变化时重建。随机重取使用确定性采样，原生 Unity 随机序列与积分细节不保证逐点一致。
- 补充恒定加速度位移／速度、Local 旋转与非等比缩放、随机重放、纸片侧转深度／法线，以及真实 Prefab 八层解析、纸片发射与序列、受力下落的回归断言。尚未执行测试程序或编译主 EXE；最终视觉仍待新包对照，不宣称整个特效已验收。

### 2026-12-10 对话火焰 Vertical Billboard

- ui_scenario_talk_choose_fire_effect 的 fire_big、fire_as、fire_a、fire_a2 均使用 m_RenderMode=3（Vertical Billboard）、Local 对齐字段和 Pivot Y=0.4。之前模式检查拒绝四层，导致完全空白；根系统无材质是独立的资源事实，保留具体提示。
- 补充垂直公告板：始终沿世界 Y 直立，仅在水平面绕 Y 朝向相机，不用发射器 Local 对齐或相机俯仰／滚转倾斜平面；俯视退化位置使用稳定水平轴。保留原序列帧、颜色、Pivot 与播放逻辑。Horizontal Billboard、Facing／Velocity 对齐等仍未新增。
- 新增相机俯仰／滚转与俯视退化方向回归，以及真实四层解析、发射和序列帧准备断言。与本轮纸片／受力改动共同通过 cargo check --tests（7.99 秒），git diff --check 通过；测试程序尚未生成／执行，主 EXE 尚未更新，GUI 与 Unity 同时刻对照待验证。
- 关于摘要七语言同步；README 的粒子能力概览已包含部分粒子预览，未添加模式实现细节。垂直模式定义参考 Unity 官方 Renderer module 文档：https://docs.unity.cn/Manual/PartSysRendererModule.html。

### 2026-12-10 奖励烟花轨迹与 Cone 发射方向

- ui_lucky_drifting_reward_fireworks_effect 没有启用 VelocityModule／ForceModule／NoiseModule，纸片与星点主要使用随机初速度、重力和限速阻尼；不存在本轮可直接补齐的独立速度曲线。项目重力仍为 (0,-9.81,0)。
- 明确偏差是 Cone 方向计算：纸片／星点角度为 90°，点光约 87.75°；旧实现先将角度乘出生半径比例，导致盘内粒子仍带明显 Z 速度。改为从锥尖方向向量归一化计算，让 90° Cone 在任意出生半径都平面发散，0° 保持正轴方向。未按资产名或截图调整重力／限速系数，现有限速近似与固定随机种子限制保留。
- 新增 0°／45°／90°、盘心／内部／边缘方向断言，以及真实纸片／星点出生速度平面化、生命周期末端向下的轨迹回归。回归断言已编译检查，尚未实际执行，不代表与 Unity 同时刻轨迹一致。
- Unity 官方 Shape module 定义 90° Cone 为平面圆盘：https://docs.unity.cn/2021.1/Documentation/Manual/PartSysShapeModule.html。

### 2026-12-10 弧形水保留朝向、修正深度 Pivot

- 用户确认最新运行 EXE 中 ui_climb_water_effect 的 Mesh 朝向正确，但 01／03 又向上运动，预期应向下。保留已确认的 X／Y 倾角、Z 旋转，不再次翻转几何。
- 两层均使用 Z 尺寸从 0 到 1 的曲线、Renderer Pivot Z=0.8，02 为固定尺寸、Pivot Z=0.5。水花材质主贴图 UV 流速为 0；曲线没有反转。原实现把 Pivot Z 与 XY 一同沿正网格坐标相加，网格正 Z 经约 270° X 倾角投影为正屏幕 Y，从而形成向上扩展。
- 深度 Pivot 改为沿负 Mesh Z 换算，XY Pivot 规则与已确认船尾实现保留；不翻转顶点相对朝向、不更改尺寸曲线、Shader 时间或材质参数。此方向换算仍需新 EXE 与 Unity 同时刻复核，尤其 02 的静态深度位置；当前只是代码与数学回归，不能写成视觉验收完成。
- 补充分轴尺寸增长向下、Pivot 平移不改变顶点相对向量／UV／法线的合成回归，以及真实 water004 Bounds 与 01／03 Pivot 深度关系检查。与本轮烟花纸片、受力、垂直火焰改动共同通过 cargo check --tests；测试程序与主 EXE 尚未编译／执行，等待用户授权。关于摘要七语言同步。

### 2026-12-10 烟花、垂直火焰与深度 Pivot 测试包交付

- 用户明确授权编译，测试程序与 Release 构建前分别检查主程序无运行进程且固定 EXE 可独占打开。未自动关闭或启动用户程序。
- 68 项不同针对性回归通过：particle_preview 27、static_preview 25、world 14，以及显式真实水花／拖尾材质准备与真实发射器解析各 1 项。用例报告执行合计 11.35 秒；测试程序编译进程 74.15 秒。三项普通粒子忽略用例仅显式执行其中真实水花解析一项，其余不笼统计为通过；未运行全量测试。
- 覆盖真实 fireworks002 八层与纸片分轴旋转／受力、奖励烟花平面发射及末段下落、对话火焰四层垂直模式、弧形水原网格朝向与深度 Pivot 关系，以及场景／Canvas 的相关准备入口。新增解析、数学与回放断言实际执行通过；未进行 Unity 同时刻 GPU 画面对照。
- Release 编译通过，Cargo 报告 1 分 51 秒，进程 111.70 秒。仅更新固定 target/release/unity_yaml_viewer.exe：1.4.5、AMD64、48715264 字节、SHA-256 1BBE778FA84BF748B6E0DEDF770DA75D6FAACB18FD20484A94DFF8F60620A3D9。本地 .sha256 与 target/combined-particles-build-verification.json 已同步核验，无版本号副本、无发布、未实施体积优化。
- 本包包含纸片分轴生命周期旋转、Local／World 受力、Vertical Billboard、90° Cone 平面发射和 Mesh 深度 Pivot 换算。船尾已有视觉确认保留；弧形水 01／03 下落与朝向组合、02 静态位置、两个新烟花及对话火焰仍待用户复测。限速／噪声／随机力仍为已记录的确定性近似，不保证 Unity 原生逐粒子一致。

### 2026-12-10 弧形水用户视觉确认

- 用户在最新测试包中确认 ui_climb_water_effect 正确，并提供水柱与顶部弧形水截图；此前 Mesh 朝向与向下运动组合的问题记为用户视觉确认通过，保留当前实现。
- 此确认仅针对该特效，不扩展为其他烟花、垂直火焰或整版验收通过。此前船尾、烟花 ui_common_fireworks_1、瀑布水纹与临时激活补给站特效的独立确认继续保留。
- 本次仅补充验证记录，未修改源码、未重复测试或编译，固定 EXE 与校验记录保持不变。

### 2026-12-10 fireworks002 扩散程度继续排查

- 用户反馈最新包中纸片已出现，但 ui_fireworks002_effect 星点仍集中成环、未达到 Unity 的炸开表现；此特效尚未验收，不能将先前解析／回放测试通过视为视觉通过。已确认的弧形水与船尾保持现实现。
- 只读核对 star1_round 初速度随机 1500–2000、圆半径 10.22、总速度限制 1、Dampen=0.14、Force Y=-200–0、噪声强度 1；caidai 初速度 1500–4000、Dampen=0.22、重力倍率 60–110。资源中不是零初速度或漏发射。
- 当前 60-Hz 阻尼包络在 0.43 秒将星点径向速度降至约 31–42，累计径向位移约 163–217（仅连续包络估算，未计受力／噪声／出生圆半径，并非 Unity 实测）。诊断记录 target/fireworks002-damping-diagnostic.json。
- 已请求对齐 Unity 与预览约 0.43 秒的播放状态，等待用户反馈以区分时间差与阻尼求解偏差。未凭单帧图片修改共用阻尼系数、随机分布或资源；本次尚无源码修改、测试执行或新构建。

### 2026-12-10 烟花 002／003 扩散与 004 颜色继续修正

#### 同时刻对照与原版只读检查

- 用户确认 002 在 Unity 与预览均为 0.43 秒时，Unity 已明显散开，排除此前尚未对齐时刻的疑问；补充 003 同类扩散不足，以及 004 在 0.40 秒泛黄／重叠过亮对比。三项仍未视觉验收。
- 使用 Computer Use 在现有 g003 Unity 2022.3.62f2 中只读选择 004/dot1，观察 0.40 秒有 18 个粒子、Speed Range=56.5–186.0，初速度 1000–1500、寿命 0.4–0.7、重力倍率 40–85、初始颜色蓝／紫双常量、生命周期颜色双渐变。仅调整选择、Inspector 折叠与滚动，未改参数或保存资源；最后恢复 004 根节点、Inspector 顶部及原 0.40 秒暂停状态。
- Unity 员工公开说明 Dampen 按原生模拟更新应用，公式本身不带 dt；不能把本轮参考步长近似写成已完全复现原生求解器。来源：https://discussions.unity.com/t/trying-to-replicate-particlesystem-dampen/935339。

#### 阻尼参考步长

- 移除硬编码每秒 60 次的阻尼参考，改用项目 ProjectSettings/TimeManager.asset 的 Maximum Particle Timestep 作为确定性重模拟参考；本地 g003 为 0.03 秒。积分缓存仍有界，按当前积分步长做等效指数换算，不依赖 UI 帧率；并非直接按显示帧率重放 Unity 的每次更新。
- 共用 prepare 路径供 Canvas／场景读取项目设置，最多检查目录索引前 32 个路径并去重工程根，单设置文件上限 64 KiB；有效范围 0.001–1 秒，缺失／非法时用 0.03 秒。设置更新时重建活粒子、残留拖尾与预热轨迹缓存。
- 该项目时间字段是最大粒子步长，不等同所有原生运行帧的实际步长。使用它作为稳定参考是本轮兼容近似，002／003／004 以及此前确认的其他限速烟花仍需视觉回归；不保证任意 Unity 播放帧率逐粒子一致。

#### 随机采样拆分

- 发现旧实现把同一随机因子用于寿命、速度、尺寸、颜色和重力，导致短寿命／某些颜色同步消失、长寿命／较大偏黄粒子集中存留，增强小圈和黄色叠加。Billboard 改用稳定独立通道分别抽取上述属性与生命周期颜色／尺寸；保持发射位置的随机序列和暂停／回放确定性。
- Mesh 使用此前随机采样，保留已确认的船尾及弧形水粒子采样；不修改 Mesh 朝向或 Pivot。Billboard 的固定常量不变；随机结果仍不宣称与 Unity 原生随机序列相同。004 的最终过亮／颜色是否完全恢复仍待 GPU 复测，未把随机拆分当作视觉通过。

#### 验证状态

- 新增参考一步阻尼／半步组合、随机通道范围／相关性／回放／Mesh 兼容，以及真实 002／003／004 在对应 0.43／0.40 秒的扩散诊断回归。断言比较配置参考步长与旧 60-Hz 参考的扩散差异，不作为原生 Unity 数值等价证明。
- cargo check --tests 通过（6.07 秒），git diff --check 通过；新增用例尚未实际执行，未生成新测试程序或主 EXE。上次 68 项通过仅对应前一构建，不代表本轮代码已运行通过；等待用户明确编译授权。
- 补充不生成可执行程序的 JavaScript 数值诊断：256 组独立随机通道最大绝对相关系数 0.0888，低于回归阈值 0.25；这不是 Rust 测试程序执行结果。
- 构建准备检查发现固定主程序仍在运行（进程 32500）。未关闭或覆盖程序，需用户先关闭后明确确认编译，再重新检查占用。

### 2026-12-10 奖励烟花明确验证未通过

- 用户再次提供 ui_lucky_drifting_reward_fireworks_effect 运行截图，明确反馈没有改善、验证不通过。该特效继续列为未通过，不得以先前 Cone 修正、数学断言或 68 项回归通过替代用户视觉验收。
- 当前固定 EXE 仍是 SHA-256 1BBE778FA84BF748B6E0DEDF770DA75D6FAACB18FD20484A94DFF8F60620A3D9 的上次构建。本轮项目步长阻尼参考、Billboard 独立随机通道尚未进入 EXE，不能将本图视为这些未构建修改的运行结果。
- 将奖励烟花加入 002／003／004 共用扩散回归：读取原始配置、比较对应时间的新参考步长与旧 60-Hz 参考轨迹，并保留已有出生方向／重力检查。新增断言尚未实际运行；下一包需要对照扩散范围、下落轨迹、星点尺寸与纸片分布，尚不承诺视觉已修复。
- 编译仍需用户关闭占用程序后明确确认，未自动关闭程序或生成新 EXE。已确认正确的弧形水与船尾继续保留。

### 2026-12-10 连续烟花上升光线位置

- 用户提供 ui_main_board_lucky_fireworks_continuity_effect 在两端均为 0.20 秒的对比：Unity 上升光线在爆点下方，预览被推到上方。单独排查此项，不归为 002／003 的扩散问题。
- L_line 锚点 (-375,-631)、延迟 0.1，R_line 锚点 (354.91217,-530.01526)、延迟 0.5，均为速度拉伸 Billboard，Length Scale=10、Velocity Scale=0、Pivot Y=3。形状体积初始分布和速度均朝上，位置方向不应整体反转。
- 旧绘制先将高度拉伸十倍，再用拉伸高度乘 Pivot，导致额外放大 Pivot 偏移。改为保留拉伸前粒子尺寸计算 Pivot，四角仍按拉伸后的高度绘制；保留速度、生命周期曲线、锚点、长度与左右发射延迟。
- 新增普通长度与附加速度长度两种几何回归：同样 Pivot 位移不随拉伸长度重复放大，实际光线高度仍正确；新增真实左右光线的 0.20 秒延迟／向上速度检查。未改变 Mesh Pivot 或无拉伸 Billboard。

### 2026-12-10 奖励烟花 ui_reward_fireworks_effect

- 用户另提供 ui_reward_fireworks_effect 在两端均为 0.40 秒的对比，同样表现为扩散偏小、中心叠加过亮。该特效记为未通过，不与先前已通过的 ui_common_fireworks_1 混淆。
- 只读确认 star／dot2／dot1 的 Dampen 分别为 0.15／0.1／0.18，与 004 对应配置一致；dot1／dot2 使用已有按段分布拖尾贴图与继承粒子颜色。加入本轮项目参考步长、独立 Billboard 随机采样的真实扩散回归，按 0.40 秒检查，未按文件名改参数或单独改亮度。
- 与连续烟花几何修正共同通过 cargo check --tests；新增断言尚未实际执行，主 EXE 未更新。最终泛黄／过亮是否完全恢复需新包 GPU 对照，不能仅凭配置一致归为已修复。

### 2026-12-10 烟花扩散与连续光线测试包交付

- 用户明确授权编译；测试程序重编译前检查测试目标未被占用，首次测试构建与最终 Release 前另确认主程序无运行进程且固定 EXE 可独占打开。未自动关闭或启动用户程序。
- 最终 72 项不同针对性回归通过：粒子 31、static_preview 25、world 14，以及显式真实水花／拖尾材质准备与真实水花发射器解析各 1 项。用例报告执行合计 11.75 秒，未运行全量测试。初次测试程序编译 44.71 秒，最终重编译 21.30 秒；中间失败诊断编译不计入用例执行耗时。
- 首轮粒子 28 通过、3 失败：重力预期沿用了旧随机通道；真实奖励烟花断言错误要求所有粒子消失前均向下；扩散检查错误要求弱阻尼层至少增加 25%。修正为对应通道物理位移、与无重力轨迹比较并确认存在下落粒子、按强弱阻尼区分扩散要求。测试修改中间出现作用域／数值类型编译错误，已修正；生产算法未为通过断言而临时改参数。最终相关粒子全部重跑通过。
- 实际诊断例如 002 的两层平均 XY 位移约 289.95／302.26，对应旧参考约 166.71／187.45；003 两层约 258.76／437.41，旧参考约 160.33／265.07。仅作为本轮算法扩散变化记录，不代表 Unity 原生数值等价；弱阻尼奖励点光变化较小符合配置。
- Release 编译通过，Cargo 报告 1 分 54 秒，进程 114.69 秒。固定 target/release/unity_yaml_viewer.exe：1.4.5、AMD64、48633344 字节、SHA-256 E340EE66F48CB05AB12BA0F52A036C81422640A60FBA075078BD172FB2FFA352。旁置 .sha256 与 target/fireworks-spread-build-verification.json 已核验；无版本号副本、无发布、未做体积优化。
- 本包包含项目粒子步长阻尼参考、独立 Billboard 属性随机采样和拉伸光线 Pivot 修正。Mesh 采样／朝向／Pivot 保留此前实现；船尾与弧形水已有用户确认继续有效。002／003／004、两种奖励烟花及连续烟花新画面仍待用户复测，不宣称本轮通过视觉验收；原生更新频率与随机序列仍存在已记录的兼容近似。

### 2026-12-10 闪光时序与星点后期尺寸待原生采样

- 用户反馈 004/bomb_light 的最亮阶段在 Unity 约 0.13–0.14 秒，预览 0.35 秒仍强亮；006/star1_round 在 0.25 与 0.49 秒显著偏大，继续记为未通过，不改写先前验收结论。
- 004 闪光配置 Start Delay 随机 0–0.2 秒、固定 randomSeed=5878、寿命随机 0.7–1 秒。只读复算当前预览得到延迟 0.177950 秒、首粒子寿命约 0.877950 秒，Alpha 高位区约 0.273495–0.363869 秒，解释了晚亮现象。根源包含随机启动采样差异，不能仅把原始渐变关键点前移。
- 006 星点原始尺寸 30–60、寿命 0.6–0.4 秒、双尺寸曲线；原版 Auto Random Seed 开启，重新播放的具体粒子可不同。文件与已读 Inspector 初始字段一致，目前未找到可确定的曲线解析错误，不能凭截图硬压尺寸或宣称问题已修复。
- 用户授权继续操作 Unity；通过 Computer Use 打开 006、选择 star1_round 读取字段，期间遇到输入状态／激活恢复，未修改组件参数、保存文件或运行诊断代码。目前 006 预览阶段打开，时间因重新打开回到 0；本轮未自动编译主程序。
- 已在 tools/unity/ParticlePreviewProbe.cs 准备独立诊断脚本：在隐藏 Preview Scene 中复制原生 ParticleSystem 组件，禁用外部关联模块，锁定当前种子，分别采样固定步长与单步 Simulate 的实际启动延迟、寿命、当前尺寸／颜色及原生尺寸曲线值；不模拟或修改原系统、不复制其脚本、不保存 Prefab。零源种子时使用 1 并明确记录 probeSeed，不能用于宣称匹配原版另一轮自动种子。
- 脚本尚未复制进 Unity 工程、尚未编译／运行，未产生原生数据。需用户明确授权临时加载诊断脚本（Unity 会编译编辑器程序集）后再采样定位；当前仅有源码审查与只读数值诊断，主 EXE 不变。

### 2026-12-10 Unity 诊断脚本随机种子报错修复

- 用户执行诊断脚本时原生 Console 报错：在系统仍播放或保有粒子时不允许设置 randomSeed，定位到 SampleSystem 每轮采样设置种子的位置。此前 Simulate 会保留暂停／活粒子状态，仅首轮 Stop 不足。
- 脚本改为 CopySerialized 后，以及每一轮设置种子前，先调用 Stop(false, StopEmittingAndClear)，确保临时系统完全停止并清空；只作用于隔离预览对象，不停止或修改原特效。
- 已直接同步修正到用户已安装的 C:/Git/g003_client/Assets/Editor/ParticlePreviewProbe.cs，源码与目标 SHA-256 一致（43C785DB945576702681C693DD028F2C214CC20BC858C2C8BFDCF3B63895552F）。Unity 原生界面显示重载后 Console 错误数 0；尚未完成一次修正后导出，不能据此宣称实际采样已通过。
- 未编译主 EXE；004 闪光时间和 006 星点尺寸问题仍待有效原生诊断数据。

### 2026-12-10 原生粒子导出已取得
- 004 与 006 的原生 probe JSON 已位于 target，脚本修复后成功导出。004 启动延迟已根据原生种子 5878 由 0.177950368 修为 0.009095646 秒；修改位于 src/particle_preview.rs，新增原生值与 fileID 无关性测试。
- cargo check --tests 通过，8.36 秒；未执行测试或重新构建 EXE。固定 Release 仍是上一轮 E340EE66… 包，不包含此次延迟修正。
- 006 双尺寸曲线独立数值复算与原生相符，但随机属性／混合权重仍不一致；继续查原生随机序列，不能标记星点大小或烟花视觉通过。分析脚本与报告在 target/analyze-native-size-curves.cjs、target/native-size-curve-analysis.json。

- 006 后续：诊断工具新增 sizeRandom（固定种子／单位初始尺寸／三个固定年龄）与 initialRandomState。已同步 Unity 安装脚本，等待重新导出006；target/analyze-controlled-size-random.cjs 将按种子提取权重并核验跨年龄一致性。不要把未经验证的随机候选或尺寸缩放写入生产算法。

### 2026-12-10 006 随机大小已修正，待构建视觉复核
- 已识别并实现原生 Size 随机偏移 0x8d2c8431 + xorshift128 首次低23位，以及初始属性四路种子步进367；native_initial 仅应用非 Mesh、非分轴、无3D/随机翻转、双尺寸曲线 Billboard。Shape/速度随机保持近似；源 AutoRandomSeed 的另一轮逐颗位置不保证一致。
- 888 个受控权重全部吻合，40 颗初始粒子种子／寿命／尺寸吻合；0.25/0.49 秒65个尺寸最大误差0.00006873。固定回归fixture在 tools/unity/fixtures/fireworks006-size-reference.json；Rust用例已编译检查，尚未执行。
- 需要用户明确授权后才能编译测试程序和固定Release EXE；编译前重新核对目标程序占用，不自动关闭。旧EXE不含本次006与004延迟修复，不可拿旧包复验本次改动。未更新版本号、未正式发布。

### 2026-12-10 006 尺寸测试包已编译
- 当前固定 target/release/unity_yaml_viewer.exe：1.4.5 AMD64，48610816 字节，SHA-256 D46F403E9173F6ADB3163E6019ED9C09CF8966D5BB35173CD13EB7EF0B793D98。包含004延迟及006随机尺寸修复。校验记录 target/native-size-build-verification.json 与固定 .exe.sha256。
- 粒子专项33通过、0失败、3忽略；测试程序编译53.887秒，用例执行4.93秒（进程6.628秒），Release438.412秒。未运行全量、未重新启动GUI验证画面、未正式发布；待用户复测006在0.25／0.49秒的星星大小及004闪光时序。

### 2026-12-10 006 同种子最终尺寸继续排查
- 用户设star1_round种子1后仍偏大；不能将差异归因于种子。Noise.sizeAmount=0.8..1.5，现有外观尺寸近似未核验最终几何。诊断脚本新增BakeMesh四边形边长，已同步安装，等待006新导出（bakedSize字段）。
- ui_star001_a实际TintColor=[.8773585,.8773585,.8773585,.5]，新增world真实材质准备回归断言；只做cargo check --tests，未执行新用例、未编译新主EXE。源生产算法未新增修复，不要宣称006视觉通过。

- 006最新原生JSON已是seed1并含bakedSize。基础尺寸与最终边长确实不同，最早帧Noise系数均值约.9476，不可用统一缩放修正。工具新增noiseSize隔离Damping对照已安装，等待再次导出；不要擅自去掉appearance中的frequency补偿，尚无原生开关对照证据。
- Unity窗口用户正在处理其他水材质，停止输入；尝试导出未完成，原seed1 JSON保留。当前生产源码尚无本轮最终尺寸修复。

### 2026-12-10 006外观Noise采样已改用当前位置，待构建
- 新noiseSize数据证实Damping也按1/frequency缩放尺寸，不能去掉此项；fixture在tools/unity/fixtures/fireworks006-noise-damping.json。
- 明确缺陷：Noise.appearance先前用出生位置，Scroll=0使006整段寿命的尺寸噪声系数冻结。现改Emitter.noise_appearance统一用motion(p,age).0当前位置；接入Billboard/Mesh尺寸与旋转。不动TintColor／原始曲线／速度／Mesh朝向。
- cargo check --tests通过；新增移动/静止零Scroll和原生Damping关系测试待执行，真实TintColor用例也待执行。没有新EXE，当前固定Release D46F403E…仍不含此次修复。Native Curl排列仍近似，006视觉未验收。

### 2026-12-10 Noise当前位置修复测试包已完成
- 固定target/release/unity_yaml_viewer.exe：1.4.5 AMD64，48610816字节，SHA-256 D13C9ABC41D78CF7ADAD4735011428C7CFF6053675138229622B797046D38CC8。含Noise外观尺寸/旋转改用当前位置采样；原生Curl Noise排列仍近似，不能宣称006视觉已通过。
- 粒子35通过、真实TintColor与混合状态1通过，共36；3项忽略，未全量。测试程序首构建36.126秒、重建23.856秒，用例执行3.72+0.44秒，Release101.872秒。外部素材开关数量变化的旧硬编码断言已改为逐模块核对，不改生产算法规避失败。
- 固定sha256与target/noise-motion-build-verification.json已更新。未启动GUI，待用户重点复测006在0.03/0.09/0.25/0.49秒的星芒变化。

### 2026-12-10 006过渡闪跳继续调查，待新导出
- 用户确认大小基本接近，但过渡闪跳未通过。视频1是Unity，视频2是Viewer，均25fps；联系表target/006-video-1-contact.png和2-contact.png。
- 已安装诊断新增noiseMotion（固定位置／速度0、100、600的时间序列）和colorRandom（常量两条渐变直接查询随机权重）。请求用户保持种子1再次导出，新增数据尚未取得。
- 颜色生命周期偏移候选0x591bc05c、0xd91bc05c，现有Color32精度不足以区分；预测843点每通道误差<2字节。待colorRandom后决定最终值，未改生产代码。噪声是否需要沿模拟快照插值也待时间序列证据，不盲目降频或增加平滑窗口。

### 2026-12-10 006过渡源码已调整，待授权构建
- 新导出已有noiseMotion48、colorRandom296。静止零Scroll系数固定；移动时原生首步内仍固定后随模拟改变。已把Noise外观放进trajectory Sample并按快照插值，不再每次绘制重新空间采样。Sample含appearance[旋转,尺寸]，最大513条约16KiB/粒子。
- 增加native_color_random偏移0x591bc05c与color_life_at共用入口，只作用已有native_seed的Billboard路径。296受控值／843生命周期Color32样本均在2字节量化误差内；其他路径仍近似。精简fixture tools/unity/fixtures/fireworks006-transition-reference.json。
- cargo check --tests通过；新增快照首步保持、连续性、Native颜色与Alpha测试未执行。固定EXE仍D13C9ABC…不含本轮过渡修复，需要明确编译授权并重查占用。006大小已被用户认为接近，过渡仍未验收。

### 2026-12-10 所有共用预览灰色预设改为Unity
- 共用背景按钮显示Unity，七语言不翻译，统一颜色#223B54／[34,59,84]。常量theme::UNITY_PREVIEW_BACKGROUND用于场景/Canvas、图片、SVG、九宫格和平铺等，模型/Spine复用场景背景绘制。图片内部枚举改名Unity，持久化gray键保留兼容旧设置，自定义背景不重置。
- 不改Shader默认gray纹理、灰度与其他灰色语义。背景即时生效/自动保存机制沿用已有实现。未编译新EXE，待连同006过渡修复构建复测。

### 2026-12-10 顶部搜索框内清除
- main.rs::search_field将清除图标放入TextEdit右侧并预留文字右边距，清除后request_focus；原搜索与选择定位逻辑保持。cargo check --tests通过，未运行GUI、未编译新EXE。
- 下次授权构建需同时覆盖006过渡、Unity背景#223B54、顶部搜索框内清除三组待交付变更。固定Release仍D13C9ABC…。

### 2026-12-10 水浪Mesh Z旋转与闪电随机角度已修正，待构建
- 新原生导出：target/ui_supply_station_motorboat_effect_01-particle-probe.json、02同名、ui_vs02_effect-particle-probe.json。Mesh三轴必须正向Z，4组逐顶点RMS<0.0003，旧负Z误差207..1140；mesh_euler已统一正Z。Billboard负Z原生正确，未翻转。
- 闪电角度随机-40..60，固定种子1625920382原生角度19.522068°。原生四路初始采样复算吻合，因此去除必须双尺寸曲线的多余限制，推广到符合已支持配置的非Mesh、非分轴、无3D/随机翻转Billboard。没有按特效名、节点名特调。随机序列帧起始相位仍近似。
- fixture tools/unity/fixtures/native-mesh-and-billboard-rotation.json +新的draw顶点／FBX源顶点／初始角度回归已cargo check --tests通过，尚未执行。需授权构建后同时回归已有弧形水、船尾与这三例。
- 下一次测试包还包含此前006过渡、Unity背景#223B54、顶部搜索框内清除；固定EXE仍旧D13C9ABC…。

### 2026-12-10 合并测试包已交付
- 当前固定target/release/unity_yaml_viewer.exe：1.4.5 AMD64，48608768字节，SHA-256 D68241B00FDB9FBBBE26CCC8399D7A3369CBA2E0F7AF23E2419DFBE1C4699347。校验在.exe.sha256及target/water-transition-build-verification.json。
- 包含：006噪声外观快照插值与生命周期颜色权重；Mesh正向Z旋转、普通受支持Billboard原生初始随机采样；全预览Unity背景#223B54且不翻译；顶部搜索框内清除。
- 40项针对性用例通过（粒子38、TintColor1、水素材1），2项默认忽略未跑；测试程序构建61.526秒，用例6.86+0.46+1.15秒，进程11.063+2.362+1.170秒；Release235.659秒。未全量，未自动启动GUI或视觉验收，不算正式发布。下一轮重点复测006过渡、摩托艇01/02与闪电、旧弧形水方向及新背景/清除布局。

### 2026-12-10 用户复测与新视频反馈
- 用户确认当前测试包的 ui_supply_station_motorboat_effect_01、ui_supply_station_motorboat_effect_02 与 ui_vs02_effect 已正确；保留这些场景作为后续共用逻辑回归对象。
- ui_fireworks004_effect：用户确认标出的星点在0.5秒后仍向上，尚未通过。现有原生导出的star层在0.20/0.35秒部分粒子仍向上，0.49秒存活粒子均向下，不能只用0.20秒截图判断，也不能把持续上飘视为已解释。
- ui_fireworks006_effect：用户提供新的闪烁1.mp4（Unity）与闪烁2.mp4（预览），文件更新时间20:19/20:20。抽帧仍见预览部分星芒尺寸/亮度明显偏强，过渡尚未通过；此前快照插值与颜色专项测试通过不等于噪声外观已匹配。噪声场仍为近似实现，未根据视频特调幅度、频率或单个资产。
- 本轮仅分析视频与已有原生数据、补充验证状态，没有改生产代码或重编译。新视频抽帧：target/006-new-unity-contact.jpg、target/006-new-viewer-contact.jpg。录屏时间不等同粒子播放时间，不以两个视频同一帧号作严格时序误差结论。

### 2026-12-10 006噪声尺寸／004连续轨迹继续诊断
- 新增通用诊断数据replayFrames：非Mesh且启用Noise或Limit时，以120Hz连续模拟1秒，按粒子seed保存中心、速度、生命周期颜色及BakeMesh最终尺寸。区别于原有每次重新Simulate(t)的跳时采样，最多每帧256粒子。
- 新增noiseAmountRandom：256组系统种子，在静止单粒子、相同噪声场中分别设置Size Amount=1与随机0..1，记录实际粒子seed与最终尺寸，用于独立验证噪声尺寸随机权重。尚未拿到新版原生数据，不能宣称已恢复该随机流。
- tools/unity/analyze-particle-transitions.cjs可只读分析新版导出，统计0.5秒后中心上移／正Y速度并计算噪声尺寸权重。不含特效名或节点名分支。
- 诊断C#使用本机Unity程序集编译为检查DLL通过（约1.38秒，5条已有BakeMesh旧API警告）；JS语法与补丁空白检查通过。脚本已同步Assets/Editor/ParticlePreviewProbe.cs，双份SHA-256一致。未运行Unity新版诊断；需用户重新导出004与006。
- 用Node复算004现有初始速度、重力与阻尼的简化轨迹（未含噪声，不能替代实际运行验证）：0.5秒各粒子Y速度向下，最快向上粒子转向接近0.5秒。持续上飘尚未定位，不据此修改重力符号。主程序源码和固定EXE均未变。

### 2026-12-10 原生数据核对与共用随机采样修正
- 004 star的120Hz连续轨迹在0.5秒后没有中心上移或正Y速度；dot2仍有向上的原生粒子，不能对所有层强制下落。
- 006的202组条件良好Noise Size Amount配对恢复独立随机偏移0x38683aaf；004/006共388组有效配对交叉复算，最终尺寸最大误差4.443e-6。生产路径对已有原生particle seed的Noise Size Amount使用独立流，未修改强度、频率或重力。
- 004 star启用size3D，过去因此排除原生初始采样。本轮按参数扩展受支持Billboard，依次消费X/Y/Z尺寸随机值，包括上下限相等的随机常量。10颗原生粒子seed完全一致，寿命最大误差4.396e-8、三轴初始尺寸3.907e-6、旋转1.880e-5度。Mesh路径保持原实现。
- 新增noise-size-amount-random.json、fireworks004-axis-size-reference.json与专项回归：原生尺寸权重、三轴取值、重播确定性及0.6秒存活星点向下断言。cargo check --tests通过；用例尚未实际执行，004/006视觉尚未验收。
- Curl场、形状/初速度随机仍有近似，不按特效名、节点名或fileID调参。等待用户授权测试程序及Release构建后执行回归。固定EXE未更新，仍D68241B0…。

### 2026-12-10 噪声尺寸与三轴初始采样测试包已编译
- 用户明确授权编译；测试构建与Release构建前分别检查主程序未运行，并独占打开固定EXE确认无占用。未自动关闭或启动程序，版本维持1.4.5，未发布。
- 测试程序编译38.216秒；粒子专项40通过、0失败、3默认忽略未执行，用例执行1.45秒、进程4.103秒。新增独立噪声尺寸权重及三轴初始采样/重播/0.6秒向下运动测试通过，Mesh/Billboard原生顶点与水浪/闪电相关回归通过。未执行全量，未做本轮运行画面对比。
- Release成功：Cargo1分45秒、进程105.838秒。固定target/release/unity_yaml_viewer.exe：1.4.5 AMD64，48624128字节，SHA-256 821DA54F5ACD42A6BA031B4E6CD1E8988669D50EBDAAE344D62281D1568CA823。已更新.exe.sha256与target/noise-axis-build-verification.json，未生成版本号副本。
- 用户待复测：006尺寸/透明度过渡与004在0.5秒后的运动。数值专项通过不代表原生视觉一致；Curl场及形状/初速度随机仍有近似。

### 2026-12-10 闪烁形态澄清与三轴噪声尺寸
- 用户确认004受重力向下已正确，但004/006均闪烁明显、缺少过渡；示意图描述Unity持续变形、预览中间消失。因此尚不能标记这两例视觉通过。
- 曾尝试沿轨迹对尺寸噪声做时域抗混叠，用户澄清形态后已撤回，未交付此滤波。当前生产代码不含filtered_appearance，不通过滤波、修改强度或频率掩盖问题。
- 004原生同seed的宽高比例随时间改变；初始size3D开启，原实现却把同一标量噪声用于三轴。本轮按size3D分别使用噪声X/Y/Z尺寸因子，并逐轴缓存/插值。非size3D继续等比噪声。未改变运动、重力或噪声场。
- Sample外观由旋转+标量尺寸变为旋转+XYZ尺寸，单粒子最多513样本约20KiB（此前约16KiB），样本数与粒子数上限不变。新增原生宽高比变化及逐轴局部缩小回归，尚未实际执行。
- 006现有导出2335组网格宽高相等，不能直接套004分轴规则。诊断新增singleReplayFrames：保留原模块、只渲染一颗粒子，以60/120Hz分别采样原始四顶点、UV、尺寸和颜色，另记startSize3D。C#检查DLL编译通过（约1.40秒，6条BakeMesh旧API警告），已同步Unity项目且哈希一致，待重新导出006。不得把此项写成006已修复。
- cargo check --tests通过；未生成新主程序EXE，固定测试包仍821DA54F…。

### 2026-12-10 006仅普通缩放，密集曲线核对
- 用户进一步明确：006没有竖长/横宽交替变形，只是缩放动画过渡未还原。004分轴噪声修复不套用于006，006保持size3D=false下的等比缩放。
- 读取006最新replayFrames全部2335个样本，以其normalizedAge、startSize及独立原生生命周期尺寸随机权重复算源SizeModule双曲线；最大尺寸误差0.0000293373。相关曲线的11个weightedMode均为0。曲线插值本身暂未发现取值错误；这项核对使用原生年龄，不排除预览时钟采样差异，也不包含叠加后的噪声尺寸。
- 新增fireworks006-dense-size-curve.json与native_006_lifetime_size_curve_matches_dense_full_replay回归，覆盖完整生命周期而非仅0.25/0.49秒。cargo check --tests通过；新增回归尚未实际执行，无新EXE。
- 下一步006仍需新版单粒子singleReplayFrames，核对最终网格尺寸及60/120Hz步长；不以曲线数值接近宣称视觉通过，不任意修改曲线切线、频率、强度或添加滤波掩盖闪烁。

### 2026-12-10 006单粒子数据与尺寸外观噪声候选修正
- 用户重新导出006，种子1，startSize3D=false。singleReplayFrames共180帧，60Hz有26帧单粒子存活，120Hz有53帧；同一粒子3690984874的宽高保持一致。基础SizeModule曲线平滑，最终BakeMesh尺寸有明显噪声波动，且随模拟步长改变。
- 256组受控静止、strength=1、frequency=0.5、damping=true、Size Amount=1样本：Unity归零5/256，均值1.0210、标准差0.4539；原预览Curl分量方案复算归零81/256，均值1.2657、标准差1.1942。标量Perlin势场候选归零4/256，均值0.9630、标准差0.5592。数据和复算在target/noise-field-distribution.json、target/compare-noise-fields.cjs。
- 本轮尺寸外观使用连续标量势场作为新的通用近似，不再直接复用运动Curl导数分量；保留原频率、强度、阻尼、随机权重、Remap和层数。运动Curl、旋转噪声、重力与轨迹不改，等比/三轴尺寸仍按配置分开。没有按特效名/节点名设置参数，没有时间滤波。
- 这不是已证明的Unity原生核复现，随机排列/相位仍不同；分布更接近只能说明过度归零偏差减小，006实际过渡仍需用户验收。004分轴噪声的候选修复仍合并待测。
- 新增noise-size-field-reference.json和受控分布/归零率回归；当前累计未执行的新用例还有三轴宽高比与006全生命周期曲线核对。cargo check --tests通过；未获新编译授权，尚未运行新测试或更新固定EXE，仍821DA54F…。

### 2026-12-10 尺寸外观噪声测试包已交付
- 用户明确授权编译。测试程序与Release构建前分别检查主程序未运行并独占打开固定EXE，确认无占用；未自动关闭或启动程序。
- 测试程序编译38.915秒（Cargo38.77秒）；粒子专项43通过、0失败、3默认忽略未执行，用例执行1.41秒、进程3.876秒。新增受控噪声尺寸分布/归零率、004分轴宽高变化及006全生命周期2335样本曲线核对均通过；水浪/闪电与重力相关回归通过。未执行全量或本轮GPU视觉对比。
- Release成功：Cargo1分40秒、进程100.888秒。固定target/release/unity_yaml_viewer.exe：1.4.5 AMD64，48554496字节，SHA-256 24589B0E6096288BADEB611E5F30E20ED290685F926FA36EC03D7D925625828B。已更新.exe.sha256及target/noise-potential-build-verification.json。未生成版本号副本，未正式发布。
- 同包包含三轴初始尺寸噪声按轴缓存/插值及尺寸标量势场近似。运动Curl、重力与参数不改。004/006实际闪烁/缩放过渡仍待用户复测，原生排列/相位仍近似。

### 2026-12-10 用户确认004与006通过
- 用户明确确认ui_fireworks004_effect、ui_fireworks006_effect通过：本轮反馈涉及的重力下落、闪烁形态与缩放过渡已获用户视觉验收。
- 对应固定测试包：1.4.5 AMD64，48554496字节，SHA-256 24589B0E6096288BADEB611E5F30E20ED290685F926FA36EC03D7D925625828B。
- 此确认仅适用于上述两例，不扩大为所有粒子或所有噪声配置完全复现；原生随机排列/相位近似限制保留。此前水浪01/02及ui_vs02_effect的通过记录保留，其他未通过事项不自动关闭。
- 本轮只补充验收记录，不修改源码、不重编译、不自动升级版本或发布。

### 2026-12-10 主程序升级1.4.6
- 用户要求主程序升级至1.4.6，主题为egui 0.37升级和Unity粒子预览对齐。Cargo.toml/Cargo.lock、docs/versions/1.4.6.md、版本索引、CHANGELOG及七语言关于摘要已同步。
- 关于窗口默认1.4.6与1.4.5两版，更早历史默认折叠；1.4.5摘要已依据v1.4.5标签还原为实际发布内容，发布后开发证据保留原记录，并注明归入1.4.6。
- cargo metadata --offline --no-deps及版本/七语言/索引静态校验通过，校验记录target/version-1.4.6-validation.json；新关于窗口未实际运行验证。PS插件仍0.1.0。
- 用户随后明确授权编译1.4.6，并要求完成文档后由用户自行提交Git，再通知发布。因此只构建本地固定EXE，不提交、不推送、不创建标签或Release；线上发布状态与更新清单不变。

### 2026-12-10 1.4.6本地构建与提交交接
- 主程序版本升级至1.4.6，主要内容为egui/eframe 0.37升级与Unity粒子预览对齐；版本记录、CHANGELOG、版本索引、七语言关于摘要及docs/releases/1.4.6.md发布说明草稿已完成。1.4.5关于摘要恢复为该标签实际发布内容，后续开发证据保留并标明归入1.4.6。
- 经用户明确授权，检查主程序未运行及固定EXE无占用后构建；Release约1分41秒、进程102.254秒。没有重复运行源码未变化的43项粒子专项；粒子两项源码哈希与上次通过时一致。正式发布全量验证与新关于窗口运行验证未执行。
- 当前固定target/release/unity_yaml_viewer.exe：文件/产品版本1.4.6，AMD64，48516608字节，SHA-256 1138D26C107A04421FFC243FD3B4730F1076E9FB904FA93F7E44B818079DB747。校验在.exe.sha256及target/version-1.4.6-build-verification.json。未生成版本号副本，未自动启动程序。
- 用户将自行提交Git，提交后再通知发布。本轮未提交、推送、创建标签/Release或改线上清单，PS插件仍0.1.0且未构建/发布。后续发布前核对用户最终提交和正式验证范围，不因本地构建成功直接发布。

### 2026-12-10 v1.4.6正式发布验证通过，准备发布
- 用户已提交并推送b44e014c4df2beaa4730888549c5b787f07efd06至master，明确授权发布1.4.6。初始工作区干净，远程Latest为v1.4.5，尚无v1.4.6标签；PS正式版ps-v0.1.0 ID451041187保持不变。
- 首次完整默认Rust：974通过、1失败、40忽略（9.36秒）。失败来自ui_common_fireworks_1外部Prefab已变更的锚点坐标，用户确认在Unity中更新/减少过粒子。旧断言保留；改为仓库内固定最小样本，不改生产预览或用户资源。首次失败日志保留target/v1.4.6-rust-tests.log。
- 修复后完整默认Rust975通过、0失败、40忽略，执行8.26秒、进程10.705秒。测试程序初次编译73.561秒、修复后30.932秒。Python43通过/1跳过，执行7.542秒、进程10.164秒；Node7通过，执行2.248秒、进程3.517秒；两组FFmpeg字幕集成验证通过，进程6.037秒。未新增完整GUI遍历，忽略项不计通过。
- 发布复用已验证1.4.6 EXE（48516608字节，SHA-256 1138D26C107A04421FFC243FD3B4730F1076E9FB904FA93F7E44B818079DB747）；后续仅cfg(test)用例/固定样本与文档变更，生产代码和嵌入资源未变。需要将固定样本与验证记录纳入后续提交后创建发布标签；本阶段尚未创建Release。

### 2026-12-10 发布前提交推送受自动审批阻止
- 全部发布验证已通过，发布附件副本及正文已准备，尚未创建标签或Release。
- 自动审批拒绝代理创建并推送测试固定样本/验证文档提交：原因是用户授权发布，但此前说明由用户自行提交Git，尚未明确授权代理提交推送这批后续文件。命令未执行，HEAD仍b44e014，5项修改仍在工作区。
- 不通过替代命令绕过。需用户自行提交推送后通知，或明确授权代理提交并推送这5项修改后继续发布。正式核验记录target/v1.4.6-final-validation.json，待发布正文target/v1.4.6-release-body.md。

### 2026-12-10 v1.4.6正式发布完成
- 用户自行补交并推送c32521018965db977bbb3d1695a97d6996f8189f（补交用例），工作区干净后继续发布；代理未提交或推送Git。
- 北京时间2026-12-10 21:47:10正式发布https://github.com/EkyoZZ/UnityYAMLViewer/releases/tag/v1.4.6，Release ID476736505，标题/标签v1.4.6，目标提交c325210，主程序Latest，非草稿、非预发布。
- 附件仅UnityYAMLViewer-v1.4.6-windows-x64.exe，ID860587619，48516608字节，uploaded。GitHub digest与本地SHA-256一致：1138D26C107A04421FFC243FD3B4730F1076E9FB904FA93F7E44B818079DB747。未上传重复SHA256SUMS。
- 发布后再次核对标题、标签提交、Latest及附件元数据通过；PS插件ps-v0.1.0 ID451041187的名称/草稿/预发布/发布时间等状态前后未变。
- 产物沿用已核验1.4.6，无新生产代码或嵌入资源变化，不重复构建/测试。正式验证Rust975通过40忽略，Python43通过1跳过，Node7通过，FFmpeg两组通过；限制及GUI未覆盖事项见docs/releases/1.4.6.md。
- 发布记录target/v1.4.6-release-published.json、附件记录target/v1.4.6-release-asset.json。已回填版本/发布文档、版本索引、CHANGELOG和本交接；这些发布后文档尚未提交，交由用户按此前约定处理。

## 可见粒子预览扩展至15个（本轮源码）

- 动态播放与场景缓存上限提高到15个，单后台任务依次准备，仅可见卡片播放；超过数量或预算时轮换，悬停优先。
- 场景几何及纹理估算总预算512MiB，单场景仍限64MiB；这不是进程总内存上限，待完成截图场景可暂时超出预算。GIF上限仍为4个。
- 依据截图完成延迟调整约5～15FPS；复杂素材不保证15个同时流畅播放。
- cargo check --offline --tests通过（6.26秒）；新增15槽、预算和帧率边界用例仅编译未执行。未生成新EXE，实际GPU负载与滚动暂停待运行验证，旧构建不含本轮修改。
## 目录工具栏紧凑布局

- 目录标题、刷新图标按钮及瀑布流小开关改为同排显示；刷新始终使用现有矢量图标，瀑布流复用共享小号开关，保留即时生效及自动持久化行为。
- cargo check --offline --tests通过（6.49秒），未生成EXE；实际窄侧栏及多语言布局待界面验证。
## 窄栏工具栏与路径对齐

- 目录栏依据本地化文字实际宽度自动切换：宽栏同排标题、刷新图标和小开关；窄栏仅竖排刷新及无文字开关，保留悬停提示，即时生效和持久化不变。
- 瀑布流当前路径在剩余空间内左对齐，紧跟包含子目录，过长截断并提供完整路径提示。
- cargo check --offline --tests通过：窄栏改动6.27秒，路径调整后5.49秒；未生成新EXE，窄栏、多语言和实际路径对齐待界面验证。
## 本地视频卡片预览

- 支持MP4、M4V、MKV、MOV、AVI、WebM、WMV、FLV、MPEG/MPG、TS/MTS/M2TS。复用已配置或已安装FFmpeg，不主动安装，不加载音频；解码支持取决于组件。
- 近可见区域按需后台取约1秒处一帧，失败或空结果回退0秒。悬停500毫秒后按需解码约3秒、8FPS片段，同时只播放鼠标所在的一个视频，移开恢复静态帧，离屏停止播放。短片按实际帧数循环。
- 预览256×144、保持比例并补黑边；共享现有192项/64MiB内存缓存，刷新目录清缓存，未做跨进程磁盘缓存。单次解码超时8秒，最多24帧；失败保留已有静态图。后台已启动任务可在移开后完成并缓存，不继续播放。
- 验证：cargo check --offline --tests通过（7.20秒），未生成新EXE。真实视频、旋转/色彩、鼠标悬停与多视频滚动尚待运行验证；不宣称全量测试通过。

## 视频预览测试包构建

- 用户授权后检查主程序未运行、固定EXE可独占访问，Release离线编译成功，进程耗时99.88秒；本轮未再编译测试程序或执行用例，先前cargo check --offline --tests最终检查6.40秒通过。
- 固定产物target/release/unity_yaml_viewer.exe，版本1.4.6，49526784字节，SHA-256 91D64B641159036A1855C263AD85FB946F4737B49D9C21063A33F2C2E831EC43。本地.exe.sha256及target/gallery-video-build-verification.json已更新，含本轮源码哈希。
- 包含15个可见粒子动态上限、窄栏工具栏、路径左对齐及本地视频静态/悬停预览。真实视频与GPU运行效果仍待用户体验；未运行全量测试、未发布、未生成版本号副本。

## 修复目录工具栏挤占

- 原工具栏with_layout使用整个侧栏剩余高度，水平布局的垂直居中把控件置于中部，并挤出搜索和目录树。改为显式分配紧凑工具栏区域：宽栏24逻辑像素，窄栏按刷新按钮、间距及开关高度计算；后续搜索和目录树继续向下排列。
- cargo check --offline --tests通过（5.80秒）。未编译新EXE，实际宽窄拖动与目录树恢复待界面验证。
## 粒子动态上限调整为18个

- 按用户六列三排布局，将可见粒子同时动态播放和已准备场景缓存上限从15提高至18；512MiB场景资源估算预算、单场景64MiB及负载降帧保持不变。复杂素材仍可能因预算减少实际动态数量，超出名额继续轮换。
- 更新18槽预算用例。cargo check --offline --tests通过（7.11秒），用例仅编译未执行；未生成新EXE，实际18个同屏流畅度待运行验证。

## 18个动态预览测试包构建

- 经用户授权，检查主程序未运行且固定EXE未被占用后，Release离线编译通过，进程耗时100.44秒。沿用已通过的本轮cargo check --offline --tests，不新增测试程序编译或用例执行，未执行全量测试。
- 产物target/release/unity_yaml_viewer.exe，版本1.4.6，49383424字节，SHA-256 4EDD35A577B682C9741B99392D07B7CE1984F3E6D30A7EB0DD555DC9BEC7817B；本地.exe.sha256与target/gallery-18-build-verification.json已保存。没有生成版本号副本或发布。
- 包含18个动态预览上限、目录工具栏占高修复和此前视频预览；实际运行效果待用户体验。

## 视频预览保持实际宽高比

- 修复固定256×144补黑边导致竖屏视频被当成横屏卡片的问题。静态及悬停帧均按显示宽高比缩放到256×512边界内，无补边，卡片根据实际解码帧尺寸重排；保留8FPS、最多24帧及超时控制。
- 使用有界PNG帧流保留每帧尺寸，限制输出16MiB并校验帧边界、数量和解码尺寸。新增竖屏帧尺寸、截断数据及超量帧用例。
- cargo check --offline --tests通过（最终5.75秒），新增用例仅编译未执行，未生成新EXE；真实横竖视频、旋转及悬停切换待运行验证。已有补边缓存需刷新目录或重启清除。

## 视频宽高比修复测试包构建

- 用户授权并检查主程序未运行、固定EXE未占用后，Release离线编译成功，进程耗时105.36秒。复用已通过的cargo check --offline --tests（5.75秒），本次未新增测试程序编译或用例执行；新增比例解析用例仅编译未执行。
- 固定产物target/release/unity_yaml_viewer.exe，版本1.4.6，49354240字节，SHA-256 9CF527226B5F90DD4FBA3409534C703265AA3EC7DBF27027B808703B662B44DB。已更新本地.exe.sha256及target/gallery-video-ratio-build-verification.json。未生成版本号副本、未发布。
- 包含视频静态及悬停预览实际宽高比修复；真实视频显示仍待用户运行体验，未作全量测试。

## 视频悬停等待缩短

- 视频悬停触发及等待重绘由500毫秒缩短为100毫秒，首次预览仍需等待后台解码，缓存命中可直接播放。
- cargo check --offline --tests通过（6.43秒），未生成新EXE，实际交互延迟待运行体验。
## GIF与视频统一悬停播放

- GIF改为默认静态首帧，悬停100毫秒后按原帧延迟循环完整动画；GIF和视频共用单一悬停目标，移开重置首帧及播放时钟，离屏或切换页签停止。粒子18槽不变。
- GIF不再自动轮换播放4项；继续按需解码和共享有界内存缓存，超原有GIF帧数或容量预算仍回退静态首帧。首次悬停可能等待后台解码。
- cargo check --offline --tests通过（初次6.62秒）；未生成EXE，实际GIF/视频切换与停止待运行验证。
## GIF最终采用可见区域持续循环（覆盖上一节GIF悬停方案）

- 依用户最新选择，GIF在可见区域持续循环，不需要悬停，也不再轮换限制4项；离开视口或切换页签暂停。视频仍仅鼠标悬停100毫秒后单项播放。
- 复用单后台解码队列、GIF最多256帧/8MiB和共享192项/64MiB缓存，超限GIF保持静态首帧。大量可见GIF仍有上传与绘制开销，不保证所有素材低负载。
- 最终cargo check --offline --tests通过（6.00秒），未生成新EXE，实际多GIF循环与滚动待运行验证。
## 瀑布流目录卡片

- 列表加入目录卡片，目录优先、使用主题色矢量文件夹剪影，不解码缩略图。普通浏览显示直属子目录；包含子目录及搜索时随递归扫描显示匹配目录。
- 点击目录卡片进入该目录、清除当前搜索，左侧同步选中、展开祖先与目标目录并滚动定位，不作为文件打开。沿用流式扫描及虚拟可见卡片绘制。
- 更新目录扫描回归用例，覆盖直属目录卡片、递归内容及.meta忽略规则。cargo check --offline --tests通过（6.90秒），用例仅编译未执行，未生成EXE；实际点击与目录树滚动联动待运行验证。

## 文件夹卡片测试包构建

- 经用户授权并检查主程序未运行、固定EXE未占用后，Release离线编译通过，进程耗时102.4秒。沿用本轮已通过cargo check --offline --tests（6.90秒），本次未新增测试程序编译或用例执行，未作全量测试。
- 固定产物target/release/unity_yaml_viewer.exe，版本1.4.6，49415680字节，SHA-256 3887C3251EFC8711EB44F775FAD10CB4CB50FBFAD11DDE775FF228876210898B。本地.exe.sha256及target/gallery-directory-cards-build-verification.json已更新；未生成版本号副本、未发布。
- 包含目标宽度300且自适应的文件夹卡片、进入目录与左树定位、GIF可见循环和视频100毫秒悬停。实际点击、动画和性能待用户运行体验。

## 文件夹剪影消除叠色

- 将文件夹主体和页签的半透明重叠矩形合为单一无重叠三角网格，去除交叠亮块，保留主题色与整体尺寸。
- cargo check --offline --tests通过（6.59秒），未生成EXE；实际显示待运行确认。
## 递归浏览仅显示文件

- 瀑布流选项改为“显示子目录文件”，同步七语言；未开启时保留直属目录卡片，开启后递归收集文件，不再加入目录卡片。递归全局搜索同样仅显示匹配文件，左侧目录树保留。
- 更新扫描用例预期。cargo check --offline --tests通过（6.52秒），用例仅编译未执行，未生成EXE，实际界面待运行验证。本节覆盖此前递归/搜索显示目录卡片的描述。
## 纠正路径标签容器居中

- 此前仅设置Label内部左对齐，add_sized仍让短路径标签在整块剩余区域居中。现移除固定宽度add_sized，使用自然宽度标签紧跟“显示子目录文件”，保留截断及完整路径悬停提示。
- cargo check --offline --tests通过（8.18秒），未生成EXE；此前关于路径已左对齐的构建检查不等同于实际界面验证，本次仍待运行确认。

## 瀑布流布局修复测试包构建

- 用户授权且主程序未运行、固定EXE未占用后，Release离线编译成功，进程耗时106.19秒。复用本轮cargo check --offline --tests（最终8.18秒），本次未编译测试程序或执行新用例，未运行全量测试。
- 固定产物target/release/unity_yaml_viewer.exe，版本1.4.6，49340928字节，SHA-256 BF3683D03569F8957D6BA84ED5ECC45EB42C664F44CBEA64DB58486F413F8447；本地.exe.sha256及target/gallery-layout-fixes-build-verification.json已更新，未生成版本号副本、未发布。
- 包含路径自然宽度靠左、文件夹一体剪影及显示子目录文件时隐藏目录卡片；实际界面待用户运行验证。

## 瀑布流返回配置根目录内的上一级

- 在递归选项后、当前路径前增加矢量返回按钮，普通目录及递归文件浏览均可用；点击进入父目录并同步展开、选中及定位左树，保留递归开关，清除搜索与悬停目标。
- 只在当前目录是所选左侧根目录的严格后代时显示，返回至该配置根即隐藏；不以磁盘根目录作为边界。根目录索引分别判断，不跨根导航。
- 新增深层/一级子目录、配置根、越界和同名前缀边界用例。cargo check --offline --tests通过（6.32秒），用例仅编译未执行，未生成EXE；实际按钮与左树联动待运行验证。

## 返回上一级测试包构建

- 经用户授权并确认主程序未运行、固定EXE未占用，Release离线编译成功，进程耗时101.49秒。复用本轮cargo check --offline --tests（6.32秒），本次未新增测试程序编译或用例执行，未作全量测试。
- 固定产物target/release/unity_yaml_viewer.exe，版本1.4.6，49518592字节，SHA-256 D57DDA21142A39EFCABE40FA9EA4CC1FF5CF58E37B4D8F9E54FEED2E5A31FED3；本地.exe.sha256及target/gallery-parent-build-verification.json已更新。未生成版本号副本或发布。
- 包含路径前返回上一级按钮，止于左侧配置根目录；实际点击和目录树定位待用户运行验证。

## 关闭瀑布流定位当前目录

- 关闭瀑布流开关时，将当前浏览目录转交完整树形，清除搜索筛选，展开祖先和目标目录，并按完整树形实际行位置滚动定位；异步目录加载完成后继续定位，不打开目录为文件或改变文件页签。保留目录高亮，点击文件后恢复文件选中。
- 新增切换后的目录选中、清除筛选、根与子目录展开用例。cargo check --offline --tests通过（最终5.89秒），新增用例仅编译未执行，未生成新EXE；完整树形实际滚动和切换效果待运行验证。
- 用户此前已实际确认返回上一级与到达配置根目录后隐藏按钮正常，该验收仅覆盖返回导航，不扩大为本次关闭定位验收。
## 文件预览准备后切换，减少混帧闪烁

- 根据用户录屏，普通文件预览切换曾在布局中途换路径，旧视频区域与新Prefab层级混在同一帧。新增路径变化检测，丢弃该次混合布局并重画。
- 对启用自动预览的Prefab/Unity场景，先在独立不可见预览实例中准备场景与资源，保留当前页签内容；就绪后提交目标页签、层级和预览实例。连续点击替换待切换目标，已关闭目标不再提交。准备实例沿用背景、维度、排序轴和嵌套展开选项。
- 完成条件覆盖粒子/模型场景准备、普通世界资源构建及UI贴图加载；不承诺首个GPU提交已完成，也未将视频首帧解码纳入此预加载门槛。等待期间当前内容继续显示。
- 新增准备前保持旧路径、连续选择以最新目标为准的用例。cargo check --offline --tests通过（最终6.29秒），新增用例仅编译未执行，未生成新EXE；真实文件快速切换、GPU首帧与内存峰值待运行验证。
## 兼容旧程序的共享单实例转交

- 已核实.utv用户打开命令指向UnityYAMLViewer-v1.4.5-windows-x64.exe，而运行的是固定测试EXE。保持该关联不变；此前请求修改关联被自动审批拒绝，未落地。撤回未交付的按EXE隔离通道方案，继续使用旧版兼容的open_requests共享目录及instance.lock。
- 单实例主进程在启动取得锁后即启动后台收件线程，每50毫秒接收JSON。兼容旧版路径数组及现有OpenRequest，先收入有界32项内存队列，再删除请求文件作为确认；不再依赖GUI轮询才能确认接收。收到请求后唤醒窗口；GUI按原流程打开、恢复并聚焦。删除暂时失败时避免重复入队。
- 收件线程退出后再释放锁；队列满时不提前确认，不另开第二窗口。真实GUI长时间阻塞仍会延后实际打开，不承诺消除文件加载耗时；关联EXE必须仍存在，否则系统无法启动发送端。
- 新增旧数组/中文空格路径、GUI未轮询也能确认接收、单次入队用例。cargo check --offline --tests通过（最终5.52秒），用例仅编译未执行，未生成EXE；双版本实际转交、最小化唤醒与快捷方式仍待运行验证。注册表只读复查仍保持旧版EXE路径。

## 快捷方式转交与预览切换测试包

- 用户授权后检查固定程序未运行、EXE未占用。针对用例3通过/0失败：旧版请求数组独立后台确认、预览准备前保持旧路径与最新目标优先、关闭瀑布流目录定位。测试程序编译50.02秒，用例执行合计约0.15秒；没有全量测试。
- Release前重新检查占用，离线编译通过，进程耗时95.44秒。固定产物target/release/unity_yaml_viewer.exe，版本1.4.6，49583104字节，SHA-256 FBF12BB7CAC79B8FE108DAA35E59B7F1DA3301BB8B422B2D60B477C0148C80EB。已更新本地.exe.sha256及target/forwarding-preview-build-verification.json，未生成版本号副本、未发布。
- 实际旧版快捷方式转交、最小化唤醒、准备后切换与GPU首帧仍待用户体验。本轮未修改注册表文件关联。

## 最近打开清理失效

- 最近打开菜单底部增加“清理失效”，同排位于“清空记录”前；仅移除系统确认不存在的本地路径记录，保留HTTP/HTTPS地址及权限等无法确认状态，不删除文件，自动保存记录。
- cargo check --offline --tests通过（7.59秒），未生成新EXE；实际菜单操作待运行验证。
## 目录临时预览避免闪回最后页签

- 确认open_folder_file在新文件加载前调用close_tab，后者激活其他普通页签；上一轮预加载只延后新内容提交，未覆盖旧临时页签提前关闭。
- 改为将旧临时预览标记待移除，等待文件加载及预览准备结束、当前内容已离开旧预览后再关闭；连续目录点击取消旧的待提交预览，保留已修改文件/播放列表的既有保留行为。打开已存在普通页签也能清理替换的临时页签。
- cargo check --offline --tests通过（最终6.33秒），未生成新EXE；录屏所示快速连续切换与普通视频页签保持待运行验证。
## 无根目录关闭目录浏览区域

- 最后一个左侧根目录移除后，自动关闭瀑布流开关/固定页签，清除目录选择并释放预览；左侧目录栏随空根列表隐藏。重启加载到空根列表时也纠正残留开启设置并自动持久化。不以目录内部文件为空判断，仍保留真正的空目录浏览。
- 删除最后根目录的当帧请求重新布局，避免残留空侧栏一帧。新增空根状态关闭及清除选中用例，并纠正旧测试对关闭瀑布流保留筛选的过时预期。
- cargo check --offline --tests通过（最终5.98秒），新增用例仅编译未执行，未生成EXE；实际移除和重启布局待运行验证。
## 网络音频缓存、歌词、电平与悬浮窗

- 纯音频已完成探测后允许缓存，不再被直连格式发现状态禁用；按音频编码无转码封装：AAC/ALAC→M4A、MP3→MP3、Opus/Vorbis→Ogg、FLAC→FLAC、PCM→WAV，未知或首选封装失败回退MKA。复用取消、完整性校验及缓存识别流程；不是另存为用户指定位置。
- 网络音频不为完整波形额外解码整首；使用播放器实际消费PCM采样的峰值显示单声道或L/R电平，属于解码采样峰值而非输出设备电平。本地原有波形保留。显示来源曲名及探测到的标签，不伪造缺失元数据。
- 实际只读查询当前酷听来源：/mp3/sdwvw.html播放结果含lyric，LRC代理返回1186字符、63个时间标签（不在文档转载歌词）。接通Source.lyrics到预览，支持lyric/lrc字符串、HTTP(S)地址及内联文本；后台限1MiB/15秒，拒绝HTML。逐句居中高亮、随时间滚动，拖动进度定位；无时间戳文本静态滚动，无歌词/失败回退音频信息。不接入第三方歌词搜索，不保证其他站点字段兼容。
- TvBox纯音频侧栏底部改为顺序/随机/单曲循环，设置即时持久化；跳过片头尾仅用于视频。随机复用已有洗牌算法，自动结束和下一曲按模式推进；上一曲目前仍按列表顺序，非随机播放历史。
- 纯音频右下角增加独立窗口入口，复用原播放器状态、独立窗置顶等设置；显示歌词/信息、电平及控制，控制不自动隐藏。独立窗关闭或返回页签保持播放；视频原关闭暂停行为保留。
- 新增封装选择和LRC多标签/偏移解析用例，并适配来源结构及采样计数测试。cargo check --offline --tests最终通过（6.71秒）；新增用例仅编译未执行，未生成EXE。真实缓存产物、音频设备回调、歌词平滑滚动、播放模式切歌及悬浮窗待运行验证。
## 本地同名LRC与小tabs显示切换

- 本地独立音频与播放列表均优先后台读取同目录同名.lrc（兼容.LRC），有内容默认歌词，无歌词或读取失败显示波形并隐藏切换；目前不读取音频内嵌歌词，限制1MiB。切歌重新判定，同一播放实例保留用户手动波形选择，不新增保存步骤。
- “音频编辑”后显示小tabs“波形/歌词”；有歌词时不预先解码完整波形，切换到波形才生成。电平保留；不影响进度和播放。网络音频用“信息/歌词”，位于曲目名之后、“缓存到本地”之前；无歌词隐藏tabs，不提供网络完整波形。
- 新增本地同名LRC默认选择、手动切换保持和无LRC回退用例。实际小tabs布局、歌词滚动与悬浮窗仍待运行验证，测试/构建结果见后续记录。

## 音频功能测试包构建

- 用户授权后检查主程序及固定EXE未占用。针对性测试7通过/0失败：LRC时间解析、本地同名歌词默认/手动切换/缺失回退、音频封装映射、采样时钟、洗牌、空根关闭、瀑布流状态。测试程序编译55.73秒，用例约0.03秒；额外测试进程记录保存在target/audio-feature-targeted-tests.json。未执行全量测试。
- Release前再次检查占用，离线编译成功，进程耗时109.3秒。固定产物target/release/unity_yaml_viewer.exe，版本1.4.6，AMD64，49714688字节，SHA-256 2F681494678704DD180432CB7075B970CC5DEE3F29A058D11E0446EB1917E4AC；本地.exe.sha256及target/audio-features-build-verification.json已更新。未生成版本号副本、未发布。
- 包含音频缓存/歌词/电平/模式/悬浮窗及本地小tabs、最近记录清理、目录预览延迟移除和无根目录自动关闭。实际缓存文件、音频回调、歌词滚动及悬浮窗布局待用户体验，不能以局部测试代替界面验收。用户要求先体验悬窗再调整，保持本轮布局。

## 歌词切换复用主题小号分段样式

- 将信息/歌词、波形/歌词由两个独立selectable按钮改为theme::small_selector，共用主题控件的连体分段绘制、边框与小号尺寸；位置和切换行为不变。
- 未生成新EXE，实际主题样式待运行验证；本轮cargo check --offline --tests结果见target/lyric-theme-tabs-check.log。
## 按示意图重做音频悬窗及缓存歌词

- 新增专用audio_mini模块，不再缩小主播放页。音频窗跟随主窗口主题背景，顶部菜单/居中曲名/关闭，底部左侧列表和音量、居中前曲/播放/后曲、右侧模式图标及返回页签。播放模式图标循环顺序/随机/单曲，悬停显示名称；保留已有菜单设置。
- 默认560×260，最小460×200，标题/进度/控制区固定占高，拉大主要扩展中间区域。歌词当前句高亮居中，较矮时仅显示一句；无歌词显示实时采样电平，不显示波形。音频列表从窗口内左侧抽屉展开，接通TvBox和本地播放列表；切歌保留抽屉状态。视频悬窗保持原布局。
- 缓存音频同时将来源歌词保存为同目录同名.lrc，读取/保存复用1MiB/15秒限制，兼容内联文本与HTTP(S)地址；已有本地LRC优先使用。歌词失败明确报错但保留音频，允许再次点击缓存补存歌词，不重复下载音频。文件关联不改。
- cargo check --offline --tests已通过（最终5.67秒），新增最小窗/左抽屉布局用例；实际歌词行高、主题、悬窗播放和歌词缓存仍待运行验证。构建与针对性测试结果见后续记录。

## 新音频悬窗与歌词缓存测试包构建

- 经用户授权并在测试程序、Release编译前检查固定EXE未运行且可独占访问。针对性用例20通过/0失败：最小窗和左抽屉布局1、LRC2、原悬窗15、封装映射1、洗牌1。测试程序编译55.42秒，用例执行合计约0.06秒；额外进程记录见target/audio-mini-targeted-tests.json。未做全量测试。
- Release离线编译通过，进程耗时112.86秒。固定产物target/release/unity_yaml_viewer.exe，版本1.4.6，AMD64，49700864字节，SHA-256 8F8547AE7FD3625B3F768A6D1F1443CF321377DEA0DD25F369547D63F6D5DFA7。已更新本地.exe.sha256及target/audio-mini-build-verification.json，未生成版本号副本、未发布。
- 实际主题外观、歌词居中/单行、电平、左侧切歌及音频/LRC联合缓存仍待用户运行验收。自动用例和编译成功不代表完整GUI或真实缓存已验证。

## 网络音频仅保留选中歌词标签

- 按用户反馈移除网络音频“信息/歌词”二选一，曲目名后仅保留主题小号样式的单个选中“歌词”标签，不重复提供信息视图；详细信息仍保留在原菜单。没有歌词时仍按原回退显示，不伪造歌词。仅本地保留波形/歌词切换。
- cargo check --offline --tests通过（最终6.01秒），未生成EXE，实际样式待运行确认。
## 纯音频缓存状态文案

- 修复纯音频使用主轨缓存时仍显示“视频已缓存”，现在依据探测媒体类型显示“音频已缓存”；视频及分离音轨提示保持原样，复用已有七语言翻译。
- cargo check --offline --tests通过（6.36秒），未生成EXE；实际界面待运行确认。
## 音频悬窗圆形播放按钮

- 中央播放/暂停按钮使用直径54逻辑像素的圆形边框和背景，图标及悬停/点击行为保持不变；上一曲、下一曲和其他按钮不变。
- cargo check --offline --tests通过（6.47秒），未生成EXE，实际圆形外观待运行确认。
## 音频悬窗歌词字号缩小

- 悬窗当前句字号20→18，前后句16→14；保持居中、高亮和矮窗单句显示，主窗口歌词字号不变。
- cargo check --offline --tests通过（6.37秒），未生成EXE；实际字号待用户体验。
## 悬窗曲目弹出列表

- 曲目列表由左抽屉改为列表按钮的悬浮弹出层，不再改变歌词宽度；优先向上，空间不足时按上下可用高度选择方向，限制高度并滚动。打开时定位当前曲目，选曲后关闭。当前使用与菜单相同的视口内弹层，不是独立跨窗口的系统菜单。

## 悬窗进度和控制按钮

- 进度条复用主题滑杆的已播放高亮填充，保留拖动跳转。上一曲/下一曲改为64×34逻辑像素长按钮，中央圆形播放保持不变。
- 模式改为矢量循环箭头、交叉随机箭头、循环箭头加1，参考Lucide repeat/shuffle的通用语义，悬停名称及三模式切换不变；没有引入外部图标资源。
- cargo check --offline --tests通过（最终6.11秒），弹层布局用例已适配但仅编译未执行，未生成EXE；实际弹出方向、进度着色及图标外观待运行确认。
## 穿透标题与歌词上下渐隐

- 音频穿透模式仍绘制歌名，保持非交互穿透范围；视频原规则不变。去掉悬窗歌词/电平区域的独立实底，统一使用窗口主题背景。
- 同步歌词在上下边缘按逐带Alpha渐隐，中央高亮保持清晰；不改变主窗口歌词显示。cargo check --offline --tests通过（6.65秒），未生成EXE，实际渐隐和穿透待运行验证。

## 浅色悬窗设置菜单对比度

- 移除设置弹层强制深色背景，弹层完整继承父级主题样式，文字和背景共同切换，修复浅色模式黑字叠在黑底上。
- cargo check --offline --tests通过（6.45秒），未生成EXE；浅色/深色弹层实际显示待运行确认。
## 可选默认磨砂玻璃与背景透明度

- 音频悬窗设置增加主题小号“玻璃效果”开关，默认开启，新增“背景透明度”0～100%，默认45%透明（底色不透明度55%）。设置即时应用并复用现有自动保存；旧配置缺少新字段时采用默认，不改变已有整窗opacity。
- 使用透明客户区和DwmSetWindowAttribute的DWMWA_SYSTEMBACKDROP_TYPE=DWMSBT_TRANSIENTWINDOW，Windows 11 build22621及以上由DWM提供Desktop Acrylic；设置失败/非Windows回退不透明主题背景。系统透明效果关闭、远程会话等可能影响实际呈现，未实现旧Windows非公开Accent接口。
- 仅背景底色使用新Alpha，歌词/图标/按钮自身不降Alpha；标题不重复覆盖实底。现有整窗不透明度仍调用原生分层Alpha，因此主动降低整窗不透明度仍会同时淡化文字。
- 新增旧配置默认玻璃、整窗透明度保留与新字段序列化回归用例。cargo check --offline --tests通过（最终5.84秒），用例仅编译未执行；未生成EXE，实际DWM磨砂、背景Alpha、穿透及整窗透明度组合待运行验证。
- 原生支持依据Microsoft DWM_SYSTEMBACKDROP_TYPE文档：https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwm_systembackdrop_type 。本节为已接入源码与兼容范围，不代表视觉已验收。
## 音频悬窗进一步缩小与自动隐藏内容区

- 最小尺寸由460×200降至360×140逻辑像素；标题、进度和控制区保持固定占高，中间可用高度不足48逻辑像素时不绘制歌词/电平，拉高自动恢复，不改变播放进度。
- 内容隐藏时清理未显示采样峰值，避免恢复时显示旧峰值；曲目弹层和底部控制保持可用。最小布局用例扩展至360×140、460×200、560×300三种尺寸及弹层开关状态。
- cargo check --offline --tests通过（7.12秒），扩展用例仅编译未执行，未生成EXE；实际缩窗与控件间距待运行验证。

## 音频悬窗微调与磨砂测试包构建

- 经用户授权并在测试/Release构建前分别检查固定程序未运行、EXE未占用。针对性19通过/0失败：三种尺寸和曲目弹层布局1、悬窗/新旧设置16、歌词2。测试程序编译38.29秒，用例合计约0.07秒；额外进程见target/audio-window-adjustments-targeted-tests.json。没有执行全量测试。
- Release离线编译成功，进程耗时110.25秒。固定产物target/release/unity_yaml_viewer.exe，版本1.4.6，AMD64，49387008字节，SHA-256 8E839B97D7AA53B2E9AE736691508D0B72295389E56980410936F599643CB5F8；本地.exe.sha256及target/audio-window-adjustments-build-verification.json已更新，未生成版本号副本、未发布。
- 包含小号主题切换、音频缓存文案、圆形播放及长前后曲按钮、小字体/渐隐/穿透歌名、曲目弹层、进度高亮、玻璃开关及背景透明度、360×140自动隐藏内容。原生DWM磨砂、浅色菜单对比度和实际缩窗仍待用户体验，不以无界面测试代替视觉验收。

## 本地播放列表悬窗归属修复

- 确认本地播放列表传入悬窗归属后，内部音频播放器在绘制入口时又将其覆盖成单首音频路径；管理器不存在该单曲独立条目，立即移除悬窗，表现为按钮打不开。
- 播放列表每帧显式绑定列表路径，内部播放列表模式不再覆盖归属；独立本地音频保持绑定本文件，网络列表继续使用网络页签归属。
- cargo check --offline --tests通过（7.10秒），未生成EXE；实际本地列表打开、切歌、返回页签待运行确认。
## 玻璃悬窗原生控制按钮与按钮表面

- 修复DWM玻璃扩展后系统最小化/最大化/关闭按钮叠加：核验窗口属于当前进程后，移除原生标题、系统菜单和最小/最大化样式，保留缩放边框并刷新非客户区；悬窗自绘标题和关闭入口保留。
- 玻璃已启用时，音频悬窗按钮背景和描边按正常/悬停/按下状态半透明处理，前景图标不改Alpha；玻璃关闭或回退时沿用普通主题表面。不会修改全局主题按钮。
- cargo check --offline --tests分别通过（原生按钮6.48秒、半透明表面6.34秒），未生成EXE；真实Win32标题栏清除、浅/深玻璃按钮对比度待运行验证。
## 失焦时保持玻璃活动外观

- 用户确认磨砂变实底发生在失焦后。保留DWM Acrylic，并在当前进程悬窗玻璃启用时动态解析SetWindowCompositionAttribute，设置WCA_FORCE_ACTIVEWINDOW_APPEARANCE；关闭玻璃或进入全屏时清除。只改变合成器外观，不激活窗口、不夺取焦点，不调用SetForegroundWindow。
- 这是可选的非公开合成器属性，接口缺失或不支持时继续正常DWM回退，系统省电/透明效果禁用仍可能使用实底；不能宣称所有系统失焦材质均已修复。实际当前系统持续失焦/穿透待运行验证。
- cargo check --offline --tests通过（6.43秒），未生成EXE。背景透明度已有0～100%可调，数值越大底色越透，系统Acrylic自身底色仍可能保留；整窗不透明度独立。
## 轻着色模糊与浅色目录输入框

- 悬窗改为原生轻着色模糊，背景透明度控制材质着色，取消应用层重复着色；歌词及按钮前景保持清晰，整窗不透明度独立保留。最低着色 Alpha 为 1/255，动态合成接口不可用时回退主题背景，实际效果依赖系统。
- 目录忽略规则输入框移除固定白色文字，随当前主题显示。
- cargo check --offline --tests 通过，耗时 5.59 秒；实际透明效果、失焦保持及浅色输入框待用户运行验证。
- 音乐悬窗播放模式与音量交换位置：模式在列表右侧，音量在返回按钮左侧。

- 最终 Release 编译通过（94.60 秒），固定 EXE 49391616 字节，SHA-256 9ED71AD796C20AE029BCFC806DF8B4C71F140F5CFB264D1142858E1463AE0452；核验记录 target/light-blur-build-verification.json。未运行全量测试，实际界面待用户验证。

- 网络音频悬窗标题隐藏来源/合集前缀，只显示当前曲目；主窗口页签不变。运行显示待验证。

- 音频悬窗固定启用最高背景透明度的轻着色模糊，移除玻璃开关与背景透明度选项；忽略旧配置中的这两项，不支持时回退主题色。整窗不透明度保留。此项取代此前可选玻璃说明，实际界面待验证。

- 音乐悬窗列表图标由 SVG 小尺寸纹理改为像素对齐的实心圆点/横线直绘；播放模式图标按 DPI 对齐，随机交叉箭头加宽、交点留空以改善小尺寸辨识。实际视觉待验证。

- 音频悬窗无歌词时，电平固定在标题下方内容区顶部，不随窗口增高而垂直居中；歌词居中规则不变。实际界面待验证。

- 音频悬窗电平收紧横向留白：L/R 使用紧凑标签宽度，Mono 保留较宽标签并相应缩短色条；右侧按读数字体预留稳定宽度，避免数值变化导致色条跳动。主窗口电平布局不变，实际界面待验证。

- 本轮 Release 编译通过，耗时 105.61 秒。固定 EXE 49635840 字节，SHA-256 98E4EE8E88580F8F9A6AEFC895871006A5CC84EC4A1B1838D576D04E958F5B7C。已通过针对性 cargo check；未执行全量测试，实际显示待用户验证。核验记录 target/audio-mini-refinement-build-verification.json。

- 音频悬窗进入有效鼠标穿透时隐藏进度条与底部控制器、关闭曲目弹层，并收起对应 84 逻辑像素高度；保留歌名和歌词/电平区域。退出穿透恢复原窗口尺寸和控件，保存的普通窗口尺寸不被折叠尺寸覆盖。取消置顶或全屏暂时解除穿透时同样恢复。
- 针对性 cargo check --offline --tests 通过，耗时 6.06 秒；未生成新 EXE，实际切换与窗口恢复待验证。

- TvBox 站点选择改用仅点击外部关闭的弹层，避免菜单默认点击关闭行为导致搜索输入框无法编辑；选中站点后明确关闭。实际交互待验证。

- 本轮 Release 编译通过，耗时 100.24 秒。固定 EXE 49927680 字节，SHA-256 E8A945CB91F262023ECB3862E540DF6EA0A13E0FF992EAEE9597917CAFE675D3；核验记录 target/audio-passthrough-site-picker-build-verification.json。针对性 cargo check --offline --tests 已通过，未执行全量测试，实际窗口恢复及站点搜索交互待用户验证。

## 1.4.7 发布准备验证（2026-12-11）

- 版本/七语言摘要/默认两版与历史折叠索引静态校验通过，cargo check --offline --tests 通过（26.21秒）。新关于窗口未实际运行遍历验证。
- Rust正式测试程序编译101.98秒。首次双线程回归1017通过、1失败、40忽略（用例9.54秒）：本地HTTP慢请求连接被重置，原日志保留于target/v1.4.7-rust-tests.log。
- 失败项原样单独复查1通过（0.11秒）；无需修改源码，串行完整复查1018通过、0失败、40忽略（用例19.29秒，进程19.32秒）。首次并发失败仍作为偶发/时序风险记录，不算首次通过。
- Python43通过、1跳过（用例22.051秒，进程23.90秒）；Node7通过（1.838秒）；两组FFmpeg字幕格式集成验证通过。忽略/跳过项不计入通过，未执行完整GUI及所有Windows/DPI/失焦环境遍历。
- 用户已确认站点搜索与穿透模式收起/恢复；本轮只准备固定路径新版本，不提交Git、不创建标签、不上传Release，等待用户提交后通知。

## 1.4.7 构建核验

- Release离线编译通过，98.09秒；测试程序编译101.98秒与用例执行耗时分别记录，不混同。
- 固定程序target/release/unity_yaml_viewer.exe：文件版本与产品版本均1.4.7，49,885,696字节，SHA-256 4FD53BAE535C980D89C1C37FE4FC4C979FD3F10513FEEB20FB63A63FD3317D6C。
- 已保存本地.exe.sha256和target/v1.4.7-build-verification.json；未生成带版本号EXE，未提交、创建标签或发布，等待用户提交Git后通知。

## 正式发布核验（2026-12-11）

- 北京时间2026-12-11 19:23:01正式发布v1.4.7，Release ID478069717，标题与标签完全一致，Latest、非草稿、非预发布；目标提交5884e46d336b88f80908cb1b7ec3f7ef06683eb3已核对远端master。
- 附件UnityYAMLViewer-v1.4.7-windows-x64.exe，ID865069167，49,885,696字节，状态uploaded；GitHub SHA-256与已验证固定程序一致：4FD53BAE535C980D89C1C37FE4FC4C979FD3F10513FEEB20FB63A63FD3317D6C。未重复编译、未上传重复校验附件。
- 公开正文仅包含用户功能与修复。PS插件Release状态核对未变；首次发布请求超时留下的本次未发布重复草稿已核验身份后清理，正式Release再次核验通过。
- 发布结果及附件证据保留target/v1.4.7-release-published.json与target/v1.4.7-release-asset.json；本地构建核验记录target/v1.4.7-build-verification.json。
- 发布后文档回填未自动提交或推送，交由用户处理。


## 1.4.8 阅读入口、图标及书源管理（2026-12-11）

- 主程序版本 1.4.8；新增“新建阅读”、空源 .uybk 工程、书籍线条图标及 Windows 文件关联资源 ID 4。PS 插件仍为独立 0.1.0。
- 支持本地阅读书源 JSON、HTTP(S) JSON 直链和 GitHub 仓库根地址／releases/latest 手动订阅。仓库地址查询官方 Latest API，仅选择 books.json。规则与订阅保存在工程内，按源地址合并，保留启停状态，不自动更新、不内置第三方源、不执行脚本。
- 已完成源筛选、启停及删除和即时持久化；发现、分类榜单、搜索、正文获取、TXT 缓存、章节及进度仍待实现。
- cargo check --locked 通过（首轮 21.81 秒，管理接入后 7.05 秒）；最终 cargo check --locked --tests 22.73 秒通过，仅编译检查，4 个新增用例未执行。未生成主程序 EXE、未编译测试可执行程序、未运行 GUI、未提交或发布。日志见 target/reading-cargo-check-tests.log。
- 真实第三方配置仅下载至被忽略的 target/reading-source-inspection.json 作结构研究，不作内置源。具体待验项见 docs/versions/1.4.8.md。


## 1.4.8 小说优先实现（2026-12-11，覆盖上阶段待实现状态）

- 阅读工作区已接入 TvBox 式发现／封面／详情／书架、源选择、静态分类榜单、单源及前24源搜索；支持部分静态 HTML/CSS 和 JSON 规则，不执行源脚本，不承诺完整 Legado 兼容。新增 scraper 0.29，Cargo.lock 已同步；只扩大 TvBox 封面缓存类型的可见性以复用，不改变影视加载行为。
- 本地 TXT 编码识别、章节分段、目录、字号／段落间距／背景及章节／段落锚点进度持久化已接入；正文与书架保存在工程旁 .uybk-cache 中。
- 在线章节及分页合并、全书顺序缓存／取消／重试和完整性受限的 TXT 导出已接入。缺章失败不覆盖输出；源目录未提供的内容不能保证包含在导出内。
- 用户确认阅读产品范围为小说和漫画，随后明确漫画暂缓、优先小说。本轮入口只处理小说源；其他类型配置保留。漫画默认PDF导出作为后续需求，未接入PDF写入或其他转换组件。
- 本轮仅进行 cargo check --tests 检查，14个针对性用例仅编译未运行。最终日志 target/reading-final-check.log。未运行GUI、未生成测试／Release可执行程序，固定EXE仍为上一版产物。后续构建仍须用户明确授权及占用检查。


## 1.4.8 用户测试包构建完成（2026-12-11）

- 用户明确授权编译，主程序与固定EXE占用检查通过。Release 196 秒；阅读测试程序编译 131 秒，14 个用例全部通过，执行 0.04 秒；其他 1058 个用例未运行。
- 固定程序 target/release/unity_yaml_viewer.exe：文件／产品版本 1.4.8，51237888 字节，SHA-256 83F59E136B809DC0A31A2C9E7D2ABAE339C41540ECE583EA4A06E45A6491FFC7。本地 .exe.sha256 与 target/v1.4.8-build-verification.json 已更新。
- 本条覆盖此前“未生成EXE／用例未执行”的阶段状态。GUI 与真实书源端到端尚未验证，待用户测试；漫画和PDF导出暂缓。未额外复制带版本号EXE，未提交、推送或发布。


## 1.4.8 用户测试导航调整（2026-12-11，尚未重新构建）

- 文件菜单新建阅读移除图标；源管理改为固定页签，与发现／我的书架／继续阅读共享持久导航，管理页可直接返回；删除重载工程按钮。
- 版本继续1.4.8，只做 cargo check，不生成EXE。此前 target/v1.4.8-build-verification.json 与SHA-256仍描述旧测试包，不包含这些源码调整；后续重建前必须重新检查进程及固定EXE占用。

- 后续封面空白反馈：切换源自动加载首分类并清理旧提示、发现缺规则回退至搜索列表、缺封面字段时从列表img提取，脚本列表在请求前明确拒绝。番茄当前样本仍依赖JS，未实现。新增3用例仅编译检查通过；固定EXE仍未更新。


## 1.4.8 界面与列表调整测试包重建（2026-12-11）

- 用户授权后重新确认主程序未运行、固定EXE可独占访问，测试程序编译前核对既有测试EXE未占用。
- 本测试包已包含：菜单移除图标、发现／书架／源管理固定页签、删除重载按钮、切源清理旧提示并加载首分类、发现规则回退和列表图片提取、分类滚动筛选浮层及搜索靠右。
- Release编译 126 秒；阅读测试程序编译 59.81 秒，用例执行 0.04 秒，17通过、0失败；其他1058用例未执行，不是全量回归。
- 固定程序 target/release/unity_yaml_viewer.exe：文件／产品版本1.4.8，51334144字节，SHA-256 85A8F406A62D8107CF917B52E2FBE1C43E488EAC8E8FE81F5A2D857B240EE78B。本地.exe.sha256与target/v1.4.8-build-verification.json已更新；没有额外带版本号EXE，未发布。
- 本记录覆盖上阶段“尚未更新EXE”的状态；GUI和真实源仍待用户验证。番茄脚本兼容未实现，不能将静态规则回退描述为番茄已经可用。

- 最新用户测试反馈：阅读封面网格改为显式纵向卡片，参照TvBox使用等比封面、底部书名遮罩与下方作者／来源；列数包含间距，修复封面间省略号和横向溢出。cargo check通过，尚未重建EXE。

后续阅读源码已加入独立正文页签、搜索／历史、可携带进度、设置卡片及Legado启用开关；详见1.4.8版本记录。最后cargo check --locked --offline --tests通过（6.74秒）；未执行新增用例、未重建EXE，GUI待验证。

## 本轮测试包编译与核验（2026-12-11）

- 用户明确授权编译，构建前确认主程序和目标EXE未占用；阅读测试程序编译前确认测试EXE未占用。版本保持1.4.8，仅更新固定路径 target/release/unity_yaml_viewer.exe，无额外版本名EXE，未发布。
- Release编译101.34秒；测试程序编译47.19秒；阅读用例执行0.01秒，26通过、0失败，1058其他用例未执行。测试覆盖静态规则、TXT章节／缓存、导出失败保护、分页去重、历史转收藏及可携带进度等；不是全量回归。
- EXE文件／产品版本1.4.8，51490304字节，SHA-256 346F1FA264EC5B19BB6B106B5FB8BC34E0571E2A13EAB7271576090801292E35；本地.exe.sha256及target/v1.4.8-build-verification.json已更新。
- 本次产物已包含此前源码阶段的阅读界面与设置开关调整，取代上文未重建状态。GUI实际效果及真实在线书源端到端仍待用户验证；脚本、XPath、登录交互及漫画仍未支持。

本轮小说详情新增“下载”：静态规则与页面链接获取TXT/ZIP原文件，成功后选择保存路径；不自动解压、导入或收藏。最多8请求、两层中转、每响应64MiB，脚本/登录/网盘未支持。源码阶段，未执行新增测试或重建EXE。

本轮新增共用Node设置卡片、Node常用Legado宿主接口及XPath、URL多链接拼接修正、筛选记忆／搜索历史、可调目录与阅读全宽、自动滚动／到底下一章、底部统计、封面记录删除／本地来源及书名导出。见1.4.8最新记录。Node桥接9模拟场景通过；Rust仅check编译，未生成新EXE，GUI／真实源／安装未运行验证。

后续补充：TXT导出建议名为书名；章节缓存／导出和原文件下载在转圈后显示真实完成进度／失败数，目录和正文滑条固定贴右。最后check --tests通过（6.81秒），未生成新EXE。

## 后续阅读改动测试包构建（2026-12-11）

- 用户明确授权编译，Release前确认主程序与固定EXE未占用；两次测试程序编译前均确认主程序及测试EXE未占用。仍为1.4.8，仅更新target/release/unity_yaml_viewer.exe，没有额外版本名EXE，未发布。
- 本次包含此前源码阶段的卡片／详情／搜索／站点管理、Node.js共用组件与兼容接口、XPath、URL多链接修正、原文件下载和地址复制、阅读布局／统计／自动阅读及下载进度等调整，取代上文未更新EXE状态。
- Release编译101.41秒；测试程序首次编译63.98秒。首轮用例执行1.27秒，34通过、1条仍要求拒绝脚本的旧预期失败；仅更新cfg(test)内旧用例并加入已安装Node实际宿主桥接验证，生产代码未变化，无需重复Release编译。测试程序增量复编29.07秒，最终用例执行1.40秒，35通过、0失败、1058其他用例未执行，不是全量回归。此前Node独立9个模拟接口场景通过记录保留。
- 固定EXE文件／产品版本1.4.8，51695104字节，SHA-256 11FB89B4F9E65167222FDBD3DDEEE0B853C0C9DA49141CEF5EFAF323B66CB989；本地.exe.sha256和target/v1.4.8-build-verification.json已更新，测试后复核Release文件未变化。
- GUI、本次真实书源浏览／正文／下载、自动滚动与Node安装界面仍待用户验证；常用脚本支持不代表全部Legado源或完整Java／登录接口可用。

最新源码：已取消阅读底部状态预留，工具栏红框错误可悬停／点击详情；阅读背景改共用小号分段控件。此变更在35项测试通过的EXE生成之后，尚未重建测试包，GUI待验证。

最新源码新增自动完整目录／第一章试读（不更新阅读进度、默认不收藏）、详情辅助操作独立行、有效地址才显示下载／拷贝、封面2:3圆角和共用简介末尾展开；站点Grid行层级已修正并加绘制测试。新增限定Rhino let转换、Node正则回退及严格UTF-8→GBK→GB18030解码，Node13独立模拟场景通过，番茄研究样例jsLib转换后仅语法解析通过。用户已授权处理完成后编译，仍须先检查固定EXE占用，不能自动关闭程序；当前EXE尚不含这些源码更改。

## 本轮阅读体验统一测试包（2026-12-11）

- 用户授权后，测试程序编译及Release编译前均检查主程序和目标EXE未占用；版本保持1.4.8，只更新固定target/release/unity_yaml_viewer.exe，未发布。
- 已包含上文最新源码调整：工具栏状态、小号主题切换、阅读页签标题、TVBox式卡片与详情、站点多行表格、首章自动试读、有效地址才显示下载操作、限定Rhino转换、Node正则回退及编码回退。取代此前这些调整尚未重建的状态。
- 阅读定向Rust用例最终40通过、0失败，1058其他用例未执行；用例执行1.37秒。测试程序首次编译45.03秒，首次执行1.32秒（37通过，3条测试适配失败：旧页签标题预期及两处egui纹理结果未释放），修正测试后增量编译25.15秒。覆盖36站点三列绘制、独立页签恢复、缓存试读不改进度及实际Node桥接等；不是全量验证。
- Node独立13场景通过，约5.90秒，宿主接口模拟、未联网；番茄研究样例jsLib转换后仅语法解析通过，不代表真实源全面兼容。
- Release编译99.33秒，文件／产品版本均1.4.8，51916800字节；SHA-256：E9EE013E6B83A294EC7C2115E2CD7C3FB29051A6A4AAC7164E61BF1B8B069872。本地.exe.sha256及target/v1.4.8-build-verification.json已更新。
- GUI实际效果、真实书源端到端与Node安装界面仍待验证；本轮未执行全量测试，未发布GitHub Release。

## 浅色详情辅助按钮与章节行（2026-12-11）

- 详情背景卡片为固定深色，局部控件同步使用深色视觉，修复浅色主题下辅助按钮白底白字；不改变卡片外部浅色主题。章节数与下载／缓存／导出／缓存目录放入同一自动换行行。
- 截图所示笔趣阁132／斗破苍穹当前公开首章地址为https://www.biquge7.xyz/34819/1，目录地址和首章一致；独立原始HTTP检查本次返回200、text/html;charset=utf-8、18779字节，严格UTF-8通过，无压缩响应头，尚未复现程序中的编码失败，不能宣称已解决。正文解码失败现在附带实际最终URL、Content-Type、响应长度及前16字节十六进制，便于区分返回内容；仍不使用有损解码吞掉错误。
- cargo check --locked --offline --tests通过（6.82秒）；未执行用例，GUI待验证。主程序进程34624占用固定Release EXE，本轮未重建，当前EXE尚未包含此修正。


## 浅色详情修正测试包构建（2026-12-11）

- 用户明确授权后重新检查主程序和固定EXE未占用，Release编译通过，耗时106.22 秒。版本保持1.4.8，仅更新固定target/release/unity_yaml_viewer.exe，未发布。
- 已包含浅色主题详情按钮配色、章节数与辅助操作同排、正文解码失败响应诊断。此前cargo check --locked --offline --tests通过（6.82秒），未重复运行用例；实际GUI待验证，编码错误尚未复现／确认解决。
- 文件／产品版本1.4.8／1.4.8，52233728字节，SHA-256：3E7A2C25A729DD6DC9AB3672BAAC42FF0F43B06C1E1042BD66ACB0660B4DC5F0。本地校验文件与构建核验JSON已更新。


## 书源恢复与阅读清除按钮（2026-12-11）

- 上次选用的书源URL与分类入口自动存入外部library.json；重新打开工程恢复书源、加载分类后按入口匹配恢复分类并加载列表。旧缓存缺省为空，失效／停用书源不自动请求，分类入口不存在则回到第一项。自动恢复仅尝试一次，失败不每帧重试。
- 阅读搜索与筛选共用输入框右侧常驻×，文字垂直居中，点击清空并保留焦点；影响发现搜索、独立搜索、书源选择筛选、分类筛选及站点管理筛选，未替换主工具栏／TVBox已有控件。
- 扩充设置序列化往返用例；cargo check --locked --offline --tests通过，6.74秒，未执行用例、未生成新EXE，重开恢复及界面交互待运行验证。版本仍1.4.8。

## 书源记忆排查（2026-12-14）

- 现有 12 月 11 日 23:49 版程序未包含书源记忆。检查时本地工程的书源仍在，但旧缓存没有记录上次选择。使用含修正的版本后需先选一次，选择会保存在工程旁的本地缓存。
- 本轮合并阅读工程与独立正文初始化，修复正文先打开及书源稍后启用时跳过恢复的问题。恢复只在“发现”触发，加载失败可重新点选原站点。上次暂停前的书源列表筛选高度调整也已记入版本记录。
- `cargo check --locked --offline --tests` 通过，耗时 16.80 秒。尚未执行新增阅读回归用例或更新主程序。主程序版本保持 1.4.8。

## 书源恢复测试包（2026-12-14）

- 经用户授权，已更新 `target/release/unity_yaml_viewer.exe`。文件和产品版本均为 1.4.8，大小 52366848 字节，SHA-256 为 `DA353A0C24BFA9AFD9DC2EA32C3C9BE7E8727EE5A9A8DB2CDA1500DB8CF47D99`。校验文件与 `target/v1.4.8-build-verification.json` 已更新，未发布。
- 测试程序编译 49.48 秒，41 项阅读测试通过，用例执行 2.84 秒。Release 编译 109.88 秒。日志见 `target/reading-restore-tests.log` 与 `target/reading-restore-release.log`。
- 用户实测通过三项，包括重开工程恢复上次选择的书源和分类、搜索书源时弹窗高度保持稳定、阅读搜索框常驻清除按钮。老版本未留下选择记录的工程需先选一次。真实书源内容加载仍待单独验证。

## 阅读和 TVBox 详情页签、阅读分页修正（2026-12-14，源码）

- 详情页签统一放在搜索之后。阅读解析器修正文字分页链接误选网站图标的问题，回归用例覆盖有无下一页的情形。下次实测可用笔趣阁 132《斗破苍穹》的首章试读，并检查从发现、影视和搜索进入详情时的顺序。
- 最终 `cargo check --locked --offline --tests` 通过（7.22 秒）。未运行新增用例或编译主程序。检查时固定路径的主程序仍在运行，需关闭后重新确认编译并检查占用。上次测试包仍为原版本，未包含本次修正。

## 2026-12-14 阅读排版及 Kokoro 朗读测试包（1.4.8，未发布）

- 用户再次确认定向测试及编译。两次编译前分别检查进程与 33 个目标 EXE 独占访问，均无占用。阅读 51、Kokoro 3、TVBox 详情 1，共 55 项通过，0 失败，过滤 1083 项。测试程序编译 67.35 秒，用例执行 2.45 秒，Release 编译 126.87 秒。包含上一节的图标误作分页链接和详情页签顺序修正。
- 固定产物 `target/release/unity_yaml_viewer.exe`，文件版本与产品版本均为 1.4.8，52,451,328 字节。SHA-256 `E6F0FAE722A484BD7274F9E9FFE847C77B314CE1915DABE1EE048FC65DDCD444`。本地核验文件为 `target/release/unity_yaml_viewer.exe.sha256` 和 `target/v1.4.8-build-verification.json`，日志见 `target/reading-speech-*.log`。未复制版本号 EXE，未发布。
- 后续实测可先检查预览和正文首行缩进、续行左对齐、嵌入章名居中、详情页签顺序与真实书源分页。再由用户按需安装“设置 → 第三方支持 → 管理第三方组件 → Kokoro 本地朗读”，检查音色试听、高亮跟随、暂停恢复、自动滚动互斥和播完续章。真实模型、音频设备和界面尚未验证。
- 环境检查时曾两次调用 LibreOffice 附带的 Python，因缺少 python313.dll 启动失败，未改动该环境。新组件仅使用自身目录中的独立运行环境。用户确认后本轮定向测试和构建未启动 Python，也未下载模型。

## 2026-12-14 朗读设置弹窗修正（1.4.8，本地测试）

- 关闭主程序并获得用户再次确认后，测试及 Release 编译前均复查进程和 33 个 EXE 的独占访问。朗读与独立阅读状态 5 项定向用例通过，含无窗口音色下拉交互回归。测试程序编译 43.53 秒，用例执行 0.15 秒，Release 编译 103.67 秒。尚未在桌面实际试听。
- 固定路径 `target/release/unity_yaml_viewer.exe` 已更新，文件和产品版本均为 1.4.8，52,114,944 字节，SHA-256 `8031A995D38BBCE2E98EFA51C9C320BCD7BE531BBEC182E203E279A2240FC241`。校验文件 `target/release/unity_yaml_viewer.exe.sha256` 与 `target/v1.4.8-build-verification.json` 同步更新。构建和测试日志见 `target/reading-voice-popup-*.log`。未生成版本号副本或发布。

## 2026-12-14 Qwen3-TTS 与 Kokoro 双引擎（1.4.8，本地测试）

- 用户确认关闭程序后授权定向测试和编译。测试程序及 Release 构建前分别检查进程和 33、34 个 EXE 的独占访问。定向 23 项通过，0 失败，1126 项未执行。测试程序编译 77.27 秒，用例执行 0.41 秒，Release 编译 111.56 秒。
- 固定路径 `target/release/unity_yaml_viewer.exe` 文件及产品版本 1.4.8，52,365,312 字节。SHA-256 `6AEBA5726414AD80EAB84E8053ADD66AA47138D6F1033D8B1494704E01D3F804`。校验文件 `target/release/unity_yaml_viewer.exe.sha256` 和 `target/v1.4.8-build-verification.json` 已更新。日志见 `target/reading-qwen-*.log`。未生成版本号副本，未发布。
- 本机 RTX 4060 8 GB，DXGI 检测返回 Cuda，仅验证了分支选择。安装入口为设置中的第三方支持，Qwen 卡片应显示 GPU · NVIDIA CUDA，整套下载约 7.26 GB。用户安装后可在朗读齿轮切换引擎，用同一音色试听自然和小说演绎并对比，另测切回 Kokoro、独立阅读页高亮跟随及跨章。本轮未自动安装、未执行 Python、未实测合成或播放。

## 2026-12-14 Qwen 分段播放与 GPT-SoVITS V5 Turbo（1.4.8，本地测试）

- 已获定向测试及编译授权。每次编译前检查进程及固定 EXE、测试产物的独占访问。首轮 32 项通过，1 项无窗口布局测试因未清理纹理更新而失败。补充清理后仅重跑该项，通过。合计覆盖 33 项，未选取 1126 项。测试程序编译 76.39 秒及 26.80 秒，用例执行 0.10 秒及 0.01 秒，Release 编译 113.70 秒。日志见 `target/tts-compare-*.log`。
- 固定路径 `target/release/unity_yaml_viewer.exe` 文件和产品版本 1.4.8，52,308,480 字节。SHA-256 `56D989022ECB261FC5FCE9D017E176CFDAA3B72732F047F2BF16C27908BC4F89`。已写入并读回核对 `target/release/unity_yaml_viewer.exe.sha256` 与 `target/v1.4.8-build-verification.json`。未另存版本号副本，未发布。
- 经授权使用已安装的 Qwen 专用 Python，在 RTX 4060 上离线合成自拟短句。等长 7.52 秒样本耗时由 13.94 降到 5.64 秒，模型已加载时约 0.97 秒返回第一段。五档语速管道测试见 `target/test-tts-frames.log`，进程启动至首段约 8.88 秒。未读取书籍或播放音频。实际听感、长章衔接、CPU 路径及桌面界面待验证。
- V5 Turbo 使用 gsv.cpp 0.1.3，独显优先 Vulkan。按用户选择未下载或运行 V5 组件。用户可在第三方支持中按需安装约 3.41 GB 的组件，在朗读设置中选择 V5 Turbo，指定有权使用的 3–10 秒单声道 16 位 PCM WAV 并输入对应文字，与 Qwen 用同一句试听。安装、推理、停止后退出及临时文件清理尚需实机验证。

## 2026-12-14 1.4.8 朗读试听与第三方支持布局

- 已将苏瑶、福伯两份 Qwen 生成的参考 WAV 和逐字稿嵌入主程序，保留 V5 Turbo 自定义参考设置。千问自然和小说演绎调整采样、对白语气与句间音量。第三方支持改为统一卡片，修正路径行挤出窗口的问题。
- 经用户授权并检查占用，定向 Rust 测试 37 项通过，1125 项未选取。测试程序编译 66.16 秒，用例执行 0.10 秒。Python 测试 6 项通过，用例执行 0.179 秒。Release 编译 119.10 秒。日志见 `target/tts-tone-*.log`。
- 固定路径 `target/release/unity_yaml_viewer.exe` 文件及产品版本 1.4.8，52,973,568 字节。SHA-256 `653EA1A8116B4438CB8D7FB22A3FA2F8542AE29D81CD050E8886C94B97ECB559`。已读回核对相邻的 `.exe.sha256` 和 `target/v1.4.8-build-verification.json`，并确认三份参考资源的完整字节均在 EXE 内。未生成版本号副本，未发布。
- 使用已安装的 Qwen CUDA 和 V5 Turbo Vulkan 分别离线合成自拟短句。千问两种风格的相邻音量波动均减小，见 `target/qwen-tone-before.log` 和 `target/qwen-tone-after.log`。V5 两份样音均通过推理，见 `target/tts-tone-gsv-check.log`。未读取书籍或播放声音。主程序实际试听、长章衔接、CPU 推理、桌面布局与关于窗口交互仍待验证。

## 2026-12-14 1.4.8 千问连续朗读对比与移除 V5 Turbo

- 移除 V5 Turbo 入口、安装和推理代码及内置参考资源。旧设置选中 V5 时优先回退已安装的千问，否则回退 Kokoro。本机已核对并删除 V5 专属组件目录，9,467 个文件合计 3,201,047,012 字节。保留千问、Kokoro、字幕 GPU 运行库和原始参考文件。
- 经用户授权，用 11 段指定样文离线对比苏瑶、小说演绎、1 倍速。固定每个风格的朗读提示，避免分拆旁白与引语，合并很短的引语开头并降低两级采样随机性。测试音频保存在本机 `target/serena-before.wav`、`target/serena-after.wav`、`target/serena-compare-7-8.wav`，未作为应用资源打包。对比文件第 17.08 秒起为新版。测量见 `target/serena-metrics.log`，仅供辅助判断，真实听感和长章播放待验证。
- 复查程序及文件占用后，Rust 定向测试 31 项通过，1125 项未选取。测试程序编译 69.04 秒，用例执行 0.08 秒。Python 7 项通过，用例执行 0.115 秒。Release 编译 109.20 秒，日志见 `target/tts-serena-*.log`。未执行全量测试。
- `target/release/unity_yaml_viewer.exe` 文件及产品版本 1.4.8，52,135,424 字节。SHA-256 `4B978D6C59C7296EEE972AB8210C85255BCCF7E27BA1F6B0DCF308D64A918AB1`。已读回核对 `target/release/unity_yaml_viewer.exe.sha256` 与 `target/v1.4.8-build-verification.json`，确认 EXE 内未包含 V5 安装标识或旧内置参考 WAV。未另存版本号副本，未发布。

## 下次对话继续小说下载

- 用户试听新版苏瑶的小说演绎样文后反馈“感觉是同一个人”。朗读保留 1.4.8 当前方案，进一步优化留待后续有需要时再做。
- 下次对话回到小说下载，具体问题以用户接下来的反馈为准。

- 用户已确认 1.4.9 的桌面歌词跨屏拖动及双屏切单屏后的自动恢复正常。

## 笔趣阁6桌面目录适配测试包（2026-12-16）

- 经用户授权、进程与固定 EXE 独占打开检查通过后，笔趣阁6桌面目录适配测试版 Release 编译成功（112.20 秒，473 条警告）。固定产物 target/release/unity_yaml_viewer.exe，Windows x64，文件／产品版本 1.4.9／1.4.9，53800960 字节，SHA-256：502AAF1AF37CC368492E3D72609872BF4C8E1471CDF32AFC20C237F535AC95AE。本地 .exe.sha256 与 target/v1.4.9-build-verification.json 已更新。未重复执行已通过的编译检查，未执行测试用例；应用内完整目录、正文试读和关于窗口待用户测试，未发布。

- 笔趣阁6详情入口补齐测试包：沿用本轮用户编译授权，占用检查确认固定 EXE 空闲后 Release 编译通过（115.50 秒，473 条警告）。文件／产品版本 1.4.9／1.4.9，Windows x64，53800448 字节，SHA-256 7DAC92F11DCF3FB6363242EE3C8022A5F351A3282170025A1A50C6760818A5F3；固定 EXE、本地哈希和核验 JSON 已更新。独立 HTML 抽查三页过滤隐藏条目后为 100、100、79 条不同链接（合计 279，含非编号条目），此为网页结构核对，非应用内用例执行。未执行测试用例，应用内完整目录和正文仍待用户测试，未发布。

## 阅读站点回退与正文测试包（2026-12-16）

- 经用户再次明确授权并重新确认进程与固定 EXE 均未占用，阅读站点回退及笔趣阁6编码正文测试版 Release 编译通过（118.22 秒，473 条警告）。固定产物 target/release/unity_yaml_viewer.exe，文件／产品版本均 1.4.9，Windows x64，53778944 字节，SHA-256：54EAD057C0A2576F41461B5331595CF9482E2839D7FB942EF79525183518F52D。相邻 .exe.sha256 与 target/v1.4.9-build-verification.json 已更新并读回核对。未重复执行已通过的 cargo check --tests，未执行测试用例；三站实际回退、稳定途径偏好、完整目录及正文试读、关于窗口仍待运行验证。未生成版本号副本，未发布。

## 笔趣阁6随机解码函数名测试包（2026-12-16）

- 经用户再次明确授权，重新检查主程序进程与固定 EXE 独占打开均确认无占用后，笔趣阁6随机解码函数名适配测试版 Release 编译通过（124.31 秒，473 条警告）。固定产物 target/release/unity_yaml_viewer.exe，文件／产品版本均 1.4.9，Windows x64，53778944 字节，SHA-256：47689A3E6B09B0F60C743CE95D641A2EF063D06FDC4DEE440A96932309FAA028。本地相邻 .exe.sha256 与 target/v1.4.9-build-verification.json 已更新并读回核对。沿用本轮已通过的编译检查及两份真实 HTML 解码对照结果，未执行 Rust 测试用例；应用内正文、章节切换与关于窗口仍待用户复测。未生成版本号副本，未发布。

- 用户确认最新随机解码函数名修复测试包（SHA-256：47689A3E6B09B0F60C743CE95D641A2EF063D06FDC4DEE440A96932309FAA028）已能获取笔趣阁6正文，章节切换正常。这两项标记为用户实测通过；不代表其他书源、三站故障回退、稳定途径偏好、全量测试或关于窗口运行验证已通过。当前版本保持 1.4.9，未发布。
## 分类主页首项与失效分类恢复测试包（2026-12-16）

- 经用户授权、重新检查主程序进程与固定 EXE 无占用后，分类恢复初版 Release 编译完成（127.09 秒）；用户随后明确要求分类首项固定为主页，继续修改并完成 cargo check --tests（9.95 秒），再次检查占用通过后重新编译最终测试包（136.62 秒，473 条警告）。最终固定产物 target/release/unity_yaml_viewer.exe，文件／产品版本均 1.4.9，Windows x64，54095360 字节，SHA-256：36226821A905D950B853C32C0FF966B8EE8AA4C728FE336DD5FB450F8A8E0536。相邻 .exe.sha256 与 target/v1.4.9-build-verification.json 已更新并读回核对。未执行测试用例，主页首项及内容、旧分类恢复、切换书源及关于窗口待运行验证。主页自动识别暂限首屏。未生成版本号副本，未发布。

## 阅读三路并发速度测试包（2026-12-16）

- 经用户明确授权、重新检查程序进程和固定 EXE 均无占用后，阅读三路并发速度测试版 Release 编译通过（129.18 秒，473 条警告）。固定产物 target/release/unity_yaml_viewer.exe，文件／产品版本均 1.4.9，Windows x64，54244352 字节，SHA-256：66934876FE5A9DD96ADD50AF36C866E974A947AD2BA5025F7DECC3A9F799D4F6。相邻 .exe.sha256 与 target/v1.4.9-build-verification.json 已更新并读回核对。沿用本轮已通过的 cargo check --tests，未执行测试用例；实际三站竞速、脚本兼容、取消、批量请求和切源至首章试读耗时待用户验证，未宣称已测得提速。未生成版本号副本，未发布。

- 用户反馈三路并发测试版切源至试读速度明显加快，记录为用户主观实测改善；未记录具体耗时或倍数，不代表全部书源获取成功。截图同时显示笔趣阁4目录失败，与速度反馈分开跟进。
- 修复笔趣阁4目录兼容：Legado 选择器 !0:1:2:3:4:5:6:7:8 现支持同一父节点下多项索引排除，保留单项排除行为，非法索引仍报错；新增多项、分父节点、单项及非法语法用例。bqg6.xyz 已知移动详情地址到桌面完整目录的适配不再限定旧 chapterList 字符串，避免另一套移动规则继续请求桌面不存在的 /info-147321/。截图书籍移动详情与正确桌面 /147_147321/ 抽查均返回 200，桌面列表含最新条目及正文，正文首项有请假公告，不擅自删除原站条目。
- cargo check --tests 通过（9.13 秒），仅编译检查，未执行用例、未生成新 EXE。笔趣阁4应用内完整目录、正文与切章仍待测试；共享选择器相关使用入口待运行回归。沿用 1.4.9，未发布。
## 笔趣阁4目录兼容测试包（2026-12-16）

- 经用户明确授权，重新检查程序进程与固定 EXE 均无占用后，笔趣阁4目录与多项索引排除规则测试版 Release 编译通过（109.47 秒，473 条警告）。固定产物 target/release/unity_yaml_viewer.exe，文件／产品版本均 1.4.9，Windows x64，54218752 字节，SHA-256：7C25A6915BF4EFF4CAF2D52942EFBC3DDE6C00B3A29BEC38882C09EF49D3B010。相邻 .exe.sha256 与 target/v1.4.9-build-verification.json 已更新并读回核对。沿用本轮已通过的 cargo check --tests，未执行测试用例；笔趣阁4完整目录、正文和切章待用户运行验证，共享选择器相关入口尚未完成运行回归。未生成版本号副本，未发布。

- 用户反馈最新笔趣阁4目录兼容测试包已可以获取内容，截图显示《雪鹰领主》目录共 1639 章且首章试读有正文。笔趣阁4目录获取、正文试读标记为用户实测通过；对应测试包 SHA-256：7C25A6915BF4EFF4CAF2D52942EFBC3DDE6C00B3A29BEC38882C09EF49D3B010。截图与反馈未单独确认章节切换，不标记该项通过；不代表其他书籍、共享选择器全部入口或全量测试已通过。当前保持 1.4.9，未重新编译，未发布。
- 用户反馈笔趣阁4《大主宰》首轮试读出现连接超时，点击重新加载后成功，截图为目录首项武动乾坤结局感言以及新书。记录为手动重试获取成功，不标记自动重试或首轮稳定性已通过，也不擅自移除原站公告条目。
- 正文请求接入可取消的超时重试流程：无请求体的 GET 超时后最多自动重试一次，三路候选均适用；非超时错误不因此重试，POST 等操作不重复发送。用户取消或其他候选胜出后停止后续重试。已进行的阻塞调用仍受现有超时约束。
- 修复书源登记 HTTP、章节地址已升级 HTTPS 时默认端口的同域三站识别失败；仍保留章节请求原有协议、路径与端口，不降级 HTTPS，私有请求头及显式不同端口继续拒绝跨站。新增 HTTP 源／HTTPS 章节三路候选、协议路径保持及私有请求拒绝用例。此为代码可复现的漏判，不宣称已读取用户本地书源并确认本次超时唯一原因。cargo check --tests 通过（8.71 秒），未执行用例、未生成新 EXE；自动超时恢复、取消及真实源协议兼容待运行验证。沿用 1.4.9，未发布。
## 正文超时恢复与主页错误汇总测试包（2026-12-16）

- 经用户明确授权，重新检查程序进程与固定 EXE 均无占用后，正文超时恢复及主页错误汇总测试版 Release 编译通过（113.16 秒，473 条警告）。固定产物 target/release/unity_yaml_viewer.exe，文件／产品版本均 1.4.9，Windows x64，54290944 字节，SHA-256：DF8300599E5D98A71157F6B6A780DB3300A7EB2AFBB6732EF2922BD1A2E9B4AE。相邻 .exe.sha256 与 target/v1.4.9-build-verification.json 已更新并读回核对。沿用本轮已通过的编译检查，未执行测试用例；自动重试、HTTP源与HTTPS章节三路识别、主页错误汇总及关于窗口待运行验证。一曲书库已确认的证书过期不因本次构建而解决，未绕过证书校验。未生成版本号副本，未发布。

## 源级过期证书开关（待构建与实测）

- 最终 cargo check --tests --offline 通过（8.07 秒），七语言标签／提示列数核对通过。仅编译检查，未执行验证器用例，未构建 EXE；真实证书与界面运行验证待进行。笔趣阁4公开桌面目录保留原书源标识以应用源级证书选项，不转发导入书源的私有请求头。

## 源级过期证书开关测试包（2026-12-16）

- 经用户明确授权，重新检查程序进程与固定 EXE 均无占用后，源级过期证书开关测试版 Release 编译通过（109.18 秒，474 条警告）。测试程序编译前再次确认无占用；针对性证书验证器单元用例 1 项通过，1237 项过滤未执行，测试程序编译 Cargo 报告 1 分 51 秒，用例执行报告 0.00 秒（命令合计 113.35 秒）。该用例使用模拟标准验证器检查例外范围及其他错误继续拒绝，不等于真实 TLS 服务端集成验证或全量通过。
- 固定产物 target/release/unity_yaml_viewer.exe，文件／产品版本均 1.4.9，Windows x64，54180864 字节，SHA-256：47A6B503CCD3EAEB4BC8C15AC4681138FAF1C5CA5902AB95CEEE0C4B28BDC8F1。相邻 .exe.sha256 与 target/v1.4.9-build-verification.json 已更新并读回核对。未生成版本号副本，未发布；开关界面、保存恢复、真实过期证书站点及跨域跳转仍待实测。

## 过期证书设置与实际导航修复（待构建测试）

- 用户反馈一曲书库开启源级过期证书选项后仍请求 /sort/1_1/，浏览器实际桌面分类为 /xuanhuan/1.html。修正启用例外的书源重载分类流程：先并发读取网站当前主页导航，成功后替换导入旧分类路径，探测失败才回退原配置；继续保留主页首项。新增桌面分类链接识别用例，核对不会生成旧 /sort/ 路径。
- 修正 TLS 1.2 握手回退重建客户端时丢失源级证书例外的问题；候选传输线程继承启动时的只读脚本上下文快照，回退连接使用同一源级验证器，同时显式保留 TLS 1.2 限制，不改为忽略所有证书错误。首页探测同步设置当前源上下文，保证回退不使用上一书源的标识。
- 证书偏好改为单独读取 library.json 中的设置字段，不再依赖整本阅读库记录校验；某条无关缓存记录损坏不会令允许列表悄悄变空。文件缺失、JSON／设置格式错误仍默认关闭。新增缓存记录无效但设置有效时独立读取用例。未确认用户本地存在坏记录，此项为代码检查发现并修正的潜在失效路径。
- 最终 cargo check --tests --offline 通过（5.67 秒），仅编译检查，新增用例未执行，未生成 EXE。真实一曲书库证书例外、导航刷新、TLS 回退与运行界面仍待实测；沿用 1.4.9，未发布。
## 一曲书库导航及源级证书设置修复测试包（2026-12-16）

- 经用户明确授权，重新检查程序进程与固定 EXE 均无占用后，一曲书库导航与源级证书设置修复测试版 Release 编译通过（121.05 秒，474 条警告）。固定产物 target/release/unity_yaml_viewer.exe，文件／产品版本均 1.4.9，Windows x64，54006784 字节，SHA-256：EC626D7022F496C732D330FF5390669798010DCD41829FACDFC146D5A6960E88。相邻 .exe.sha256 与 target/v1.4.9-build-verification.json 已更新并读回核对。沿用本轮已通过的编译检查，新增用例未执行；真实一曲书库过期证书、导航地址更新、书籍列表和 TLS 回退仍待用户运行验证。未生成版本号副本，未发布。

## 一曲书库分类空结果竞速修复测试包（2026-12-16）

- 经用户明确授权，重新检查程序进程与固定 EXE 均无占用后，分类空列表竞速修复测试版 Release 编译通过（116.27 秒，474 条警告）。固定产物 target/release/unity_yaml_viewer.exe，文件／产品版本均 1.4.9，Windows x64，53846016 字节，SHA-256：CBE5B23FAE4C0C733CB68012A6B84DD09676F6B282C101673A2657C5137E3A8A。相邻 .exe.sha256 与 target/v1.4.9-build-verification.json 已更新并读回核对。沿用本轮已通过的编译检查，新增用例未执行；一曲书库实际请求的分类地址、三路结果与书籍列表仍待用户确认和复测。未生成版本号副本，未发布。

## 分类按各站导航独立匹配（待构建与实测）

- 用户指出桌面站仍请求移动分类 /sort/1_1/，明确要求继续修正各站导航与分类地址处理。现对自动识别分类及开启源级过期证书的书源，在分类加载入口将分类名称传入解析器；www、无 www、m 各路先读取自己的首页导航，再按名称解析该路分类地址，并请求其页面。目录路径不再从另一站直接换域名；同名优先精确匹配，只有唯一包含关系才回退匹配，无对应或匹配有歧义时该路失败，继续其他候选。其他导入规则与内置分类保持原入口，未宣称全部 API／自定义分类均可自动识别。
- 各路的首页与分类请求仍并行，同一路的首页→分类请求按依赖顺序处理；传输仍共享 12 个在途候选上限，规则脚本保持原工作线程。按源 URL 与请求 origin 缓存各路导航，本次运行最多 256 组，超限清空；分类请求错误或结果为空时清除该路缓存，下次尝试重新探测，不再复用失败映射。主页入口直接读取该路主页。自动识别分类首屏限制保留。
- 新增桌面 /xuanhuan/1.html 与移动 /sort/1_1/ 同名分类分站匹配、无匹配及歧义拒绝用例。最终 cargo check --tests --offline 通过（7.26 秒），新增用例未执行，未生成 EXE；一曲书库真实导航、各路分类请求、书籍列表及缓存失效仍待运行验证。沿用 1.4.9，未发布。
## 各站独立分类导航匹配测试包（2026-12-16）

- 经用户明确授权，重新检查程序进程与固定 EXE 均无占用后，各站独立导航匹配测试版 Release 编译通过（109.12 秒，474 条警告）。固定产物 target/release/unity_yaml_viewer.exe，文件／产品版本均 1.4.9，Windows x64，54248448 字节，SHA-256：64677988F5BB4F1E1C27E88D25193E92DB02BFBD98DC4893755FAB6C555D5FD6。相邻 .exe.sha256 与 target/v1.4.9-build-verification.json 已更新并读回核对。沿用本轮已通过的编译检查，新增用例未执行；一曲书库各路实际分类地址、书籍列表、分类切换与导航缓存失效仍待用户运行验证。未生成版本号副本，未发布。

## 自主网站分类与网页入口修复（待构建测试）

- 用户反馈网页浏览仍打开旧 /sort/2_1/，并确认后台没有书籍，要求网站分类应自主分析，支持没有规则时直接添加网站。排查确认前次只调整分类传输，发现页网页浏览仍调用旧 host 替换函数；现改为成功获取书籍列表后按源及分类名记录实际返回页，浏览器链接使用该页，不再把移动路径换成 www。尚无成功地址时入口禁用，不生成猜测链接。内容解析为空的错误附带实际返回 URL。该项不代表后台书籍加载问题已验证解决。
- 从本机最近文件记录定位并只读核对 D:/zhangzhi/Media/Reading.uybk 及其阅读库：一曲书屋的源 URL 为 https://m.yiqushuku.com，导入分类仍为 /sort/...，过期证书例外已保存开启。未修改用户工程或缓存文件。
- 普通网站的分类发现现优先读取实时主页导航，不再绑定是否开启证书例外；专用内置站点保留已有适配，实时探测失败时保留导入规则回退。站点管理新增网站名称（可选）、小说网站地址、添加网站入口；无需 JSON 或书源规则，未填名称时采用域名，未填协议时使用 HTTPS，规范化到主页，重复地址拒绝，带账号密码或非 HTTP(S) 地址拒绝，沿用原工程保存流程。
- 无规则自动识别范围为公开分类导航与首屏书籍列表，不代表自动搜索、完整目录、正文或全部动态站点已支持。新增地址规范化／无规则源构造、无效地址、网页入口不改写移动路径及分类隔离用例；最终 cargo check --tests --offline 通过（7.35 秒），新增用例未执行，未生成 EXE。真实一曲书库书籍获取、分类网页入口、添加网站及七语言界面待运行验证。沿用 1.4.9，未发布。
## 自主网站分类与直接添加网站测试包（2026-12-16）

- 经用户明确授权，重新检查程序进程与固定 EXE 均无占用后，自主网站分类与直接添加网站测试版 Release 编译通过（127.61 秒，474 条警告）。固定产物 target/release/unity_yaml_viewer.exe，文件／产品版本均 1.4.9，Windows x64，54207488 字节，SHA-256：4042715E04E5FC0AA75A220BB433D3B01AD2BE311EA11F4FE3B6BA8EF7C486CD。相邻 .exe.sha256 与 target/v1.4.9-build-verification.json 已更新并读回核对。沿用本轮已通过的编译检查，新增用例未执行；一曲书库书籍列表、各站实际分类地址、分类网页入口、直接添加网站及七语言界面待用户运行验证。无规则能力范围仍仅公开分类导航与首屏书籍识别。未生成版本号副本，未发布。

## 空列表诊断、导航网页入口及七猫响应头兼容（待构建测试）

- 用户新增七猫截图：www 与裸域报 invalid HTTP header parsed，m 未匹配内容。独立读取桌面首页返回 200，HTML 含 /shuku/数字/ 书籍链接；m 本次转到 zhushou.qimao.com/become-author，不能视为书库获取成功。针对七猫三种主机的无请求体 GET，仅在错误链明确含 invalid HTTP header parsed 时额外重试一次，使用 HTTP/1 无效响应头行兼容解析；正常请求仍先严格解析，其他站点和 TLS 证书策略不改变。未宣称已在 reqwest 运行中复现并解决服务器不规范响应头，curl 抽查不等于相同客户端验证。
- 用户再次反馈一曲书屋不报错但没有书，网页浏览灰色。确认此前把浏览器链接绑定到成功书籍列表，门槛过严；改为优先使用各站已解析导航地址（www、裸域、m 顺序），即使书籍启发式未匹配也可检查实际分类页。书籍解析为空时保留真实导航，网络请求失败仍移除对应缓存；没有任何解析地址时仍禁用，不拼造旧路径。新增导航存在但无书籍时可打开网页及七猫书籍与分类链接区分用例。
- 工作区统一补上首屏 Listing 为空时的显式未匹配提示，防止其他入口的空成功结果继续表现为无错误的 0 本。此为错误呈现和已发现路径的修正，未确认一曲书屋空列表的完整根因或实际获取成功。最终 cargo check --tests --offline 通过（7.34 秒），新增用例未执行，未生成 EXE；真实一曲书屋、七猫列表与兼容重试、分类网页入口和界面错误状态待运行验证。沿用 1.4.9，未发布。
## 主页入口与分类悬停地址（待构建实测）

- 按用户建议明确区分发现页入口与分类地址：网页浏览固定打开当前书源根主页，保留源域名与协议，清除分类路径、查询和片段，不再绑定书籍加载结果。悬停分类下拉按钮显示当前分类已经识别的实际导航地址；展开分类后，每个分类项悬停显示对应地址，尚未识别则显示尚未解析到分类地址，不展示猜测出的 /sort/ 换域名链接。加载期间分类按钮不可操作时仍可悬停查看。书籍详情页网页入口保持原用途。
- 分类地址优先来自各站导航缓存与成功返回页，auto／builtin 已知地址作为后备，普通导入配置不冒充已识别地址。移除旧发现页分类网页入口函数，更新相关地址测试调用；七语言提示与关于摘要同步。最终 cargo check --tests --offline 通过（8.82 秒），新增／调整用例未执行，未生成 EXE。悬停提示、主页入口及一曲书屋／七猫实际书籍列表仍待运行验证。沿用 1.4.9，未发布。
## 一曲书屋／七猫及分类地址悬停测试包（2026-12-16）

- 经用户明确授权，重新检查程序进程与固定 EXE 均无占用后，一曲书屋／七猫与分类地址悬停测试版 Release 编译通过（126.06 秒，474 条警告）。固定产物 target/release/unity_yaml_viewer.exe，文件／产品版本均 1.4.9，Windows x64，54241280 字节，SHA-256：2759A1C5FD3130F91B812526ACA748AC4C5C8389096A8816BE7500DBE0A06B70。相邻 .exe.sha256 与 target/v1.4.9-build-verification.json 已更新并读回核对。沿用本轮已通过的编译检查，新增／调整用例未执行；一曲书屋和七猫书籍列表、响应头重试、分类地址悬停、主页入口及相关界面待用户运行验证，未宣称站点获取已解决。未生成版本号副本，未发布。

- 用户确认最新测试包中七猫可以获取书籍：截图主页已加载 134 本、种田经商分类已加载 15 本，记录为主页／该分类首屏列表用户实测通过；部分封面仍为站点或本地占位图，不据此标记封面全部成功，未确认详情、正文或分页。对应测试包 SHA-256：2759A1C5FD3130F91B812526ACA748AC4C5C8389096A8816BE7500DBE0A06B70。
- 一曲书屋仍无书籍，分类悬停提示尚未解析到分类地址，保持未解决状态，不标记源级证书例外及实际导航链路通过。用户计划自行通过添加网站入口，以 www 桌面主页新增独立无规则站点进行对照测试；不代替用户添加或修改工程。提醒新站点证书例外独立默认关闭，需用户自行开启。此次仅维护测试反馈，未修改程序、未编译或执行用例，未发布。
## 通用分类范围与真实请求诊断（待授权执行）

- 用户明确自动分类发现目标应同时覆盖直接添加的网站与已有导入书源，不能局限于单站补丁。保持普通网站优先实时导航、配置规则作为回退，专用内置入口保留；不将导航发现等同于完整目录／正文／动态站点均已支持。
- 用户质疑前述获取分类证据：此前命令行抓取能看到导航，不代表应用请求、证书处理和解析流程成功；已明确更正验证结论，一曲书库仍未解决。使用应用 User-Agent 的 www／m 抓取均返回 200，二者页面含实际 nav 结构，且玄幻奇幻与玄幻魔法存在桌面／移动名称差异。新增有限的常见顶层分类别名匹配，仅在目标站唯一匹配时使用，歧义继续拒绝。
- 新增默认忽略的 live_yiqu_navigation_and_category_books 真实诊断用例：明确传入 UYV_READING_PROJECT，读取其已保存证书偏好，沿生产 source_client、response_data、public_page、navigation、categories、category_listing 流程验证桌面主页导航与分类书籍，打印响应体大小、类型、最终 URL 及解析数量，不打印请求头／Cookie／响应正文。该用例需要单独编译测试 EXE 及联网，尚未执行。新增桌面／移动分类别名及歧义用例。cargo check --tests --offline 通过（8.60 秒），不代表真实请求通过；未生成 EXE，沿用 1.4.9，未发布。
## 一曲书库真实诊断通过与 ALPN 根因修复

- 用户明确授权并确认关程序后，重新检查主程序进程与固定 EXE 空闲，编译并运行一曲书库真实诊断。首次测试程序编译 Cargo 报告 1 分 59 秒，执行 0.09 秒因网络沙箱 os error 10013 失败；联网重跑复用构建（0.63 秒检查），执行 0.73 秒真实复现 hyper runtime 崩溃：http2 feature is not enabled。根因是源级过期证书自定义 TLS 配置手动宣告 h2，但 Cargo 的 reqwest 关闭默认特性且未启用 http2。崩溃发生在导航解析之前；此前把主要排查集中到导航和分类 URL 的判断不完整。
- 修正自定义 TLS ALPN 仅宣告实际支持的 http/1.1，域名、证书链、签名校验及过期例外范围不变。修正后第二轮测试程序编译报告 1 分 52 秒，执行 5.18 秒已确认桌面主页 12 个导航、应用 13 个分类，但诊断用例仅接受玄幻奇幻名称而失败；生产并发返回的移动站名称是玄幻魔法，属于诊断断言错误，已修正为接受这两种实际名称。
- 最终测试程序编译 Cargo 报告 1 分 54 秒，用例执行 14.90 秒，命令合计 131.14 秒。真实联网诊断 1 项通过，1247 项过滤未执行：生产客户端收到 www 首页 46640 字节，识别 12 个导航；应用分类发现 13 项（含主页），选中移动站玄幻魔法实际 /sort/1_1/ 后识别 20 本书。这是实际应用函数链路验证，不是只用 curl 或手写 HTML；未单独验证桌面分类书籍、全部分类、详情、正文或 GUI。证据见 target/reading-live-yiqu-final.log 与 target/reading-live-yiqu-verification.json。
- 本轮仅构建诊断测试 EXE，固定主程序未重建，SHA-256 仍为 2759A1C5FD3130F91B812526ACA748AC4C5C8389096A8816BE7500DBE0A06B70；现有主程序不包含本次 ALPN 修复。待用户授权更新测试包并做界面验证，未发布。

## 一曲书库 ALPN 修复主程序测试包（2026-12-16）

- 经用户明确授权，重新检查程序进程与固定 EXE 均无占用后，一曲书库证书例外 ALPN 崩溃修复主程序 Release 编译通过（129.76 秒，474 条警告）。固定产物 target/release/unity_yaml_viewer.exe，文件／产品版本均 1.4.9，Windows x64，54339072 字节，SHA-256：E36A8716C7F34068A70C786CD18617577C2689593BA39B496950B5908A5F9AF6。相邻 .exe.sha256 与 target/v1.4.9-build-verification.json 已更新并读回核对。沿用已通过的真实诊断（测试程序编译 1 分 54 秒，用例执行 14.90 秒，桌面导航 12、应用分类 13 含主页、分类书籍 20），不因主程序构建重复执行；该局部验证不代表全量通过。界面分类、列表、切换及地址悬停仍待用户实测。未生成版本号副本，未发布。

- 用户确认最新 ALPN 修复主程序已能获取一曲书库内容，截图显示新书分类已加载 20 本。记录一曲书库该分类首屏书籍列表用户实测通过；对应主程序 SHA-256：E36A8716C7F34068A70C786CD18617577C2689593BA39B496950B5908A5F9AF6。截图封面为占位图，不标记封面获取通过；分类地址悬停、其他分类、详情、目录、正文及分页未获单独确认，不扩展为全量通过。当前保持 1.4.9，未重新编译，未发布。
- 用户补充确认七猫封面均可以获取到，七猫封面获取标记为用户实测通过，补充此前仅确认主页／分类书籍列表的验证范围。此前截图中的占位状态不再作为七猫封面未通过的最终结论；不扩展为其他书源封面、全部详情／正文或全量测试通过。一曲书库封面仍待单独验证。本次仅更新反馈记录，版本保持 1.4.9，未编译，未发布。
## 无规则静态阅读与七猫阅读页目录识别（待构建与运行验证）

- 用户反馈直接添加的一曲书库书籍试读提示未提供章节目录规则，并指出详情网页链接 www /book/98104/ 为 404。实际抓取确认移动 m /book/98104/ 返回 200，含章节目录到 /98/98104/；www /98/98104/ 返回 200。修正书籍详情网页浏览保留实际书籍 URL，不再把移动路径直接改成 www；自动详情识别可补元数据、封面地址并跟随页面中明确的同书目录入口，不凭分类成功宣称目录已支持。
- 增加无规则／缺少规则时的常见静态详情、目录和正文识别。目录只接收同站、同数字书籍标识的数字 .html 章节链接，区分最新章节与全部／正文区域，去重，拒绝其他书籍与外域，最多 80 个目录页面及 20000 条；只收集站点公开提供的链接，不制造无链接章节，不能保证包含完整出版章节。正文仅提取已知阅读容器，区分下一页与下一章，最多 20 页、2 MiB，保留取消及请求超时重试；私人字体字符拒绝直接当可读正文。该能力仍不代表任意站点、登录或付费章节可读。
- 用户说明七猫需先进入开始阅读才有动态目录。详情 HTML 中可识别同书首章地址后，复用 WebView2 加载公开阅读页、打开目录，仅在匹配章节数量与页面公开声明一致时接受全目录，记录可识别的 VIP／锁定标记。不解析隐藏付费内容或绕过限制；若完整目录未获验证，仅通过既有独立首章试读回退，不把首章伪装成完整目录。动态脚本与皇冠标记识别尚未实机验证，不标记已通过。
- 新增静态目录最新／正文顺序、跨书／外域拒绝用例及默认忽略的真实详情→目录→正文诊断用例。最终 cargo check --tests --offline 通过（8.59 秒），qimao_catalog.js 的 node --check 语法检查通过。新增用例未执行，未生成 EXE；一曲书库自动目录／正文、七猫完整动态目录／受限标记与试读、详情实际网页入口仍待运行验证。截图仅证明分类首屏与移动地址提示可见，不扩展为阅读能力通过。沿用 1.4.9，未发布。
## 无规则阅读与七猫目录测试包（2026-12-16）

- 经用户明确授权，重新检查程序进程与固定 EXE 均无占用后，无规则静态阅读与七猫阅读页目录测试版 Release 编译通过（128.62 秒，475 条警告）。固定产物 target/release/unity_yaml_viewer.exe，文件／产品版本均 1.4.9，Windows x64，54693376 字节，SHA-256：6B4D484067B93D4553AE991E992E495DDC2F806A625BF1DCD0431D68AF4BEB5F。相邻 .exe.sha256 与 target/v1.4.9-build-verification.json 已更新并读回核对。沿用本轮已通过的编译检查和脚本语法检查，新增用例未执行；一曲书库自动详情、目录、正文、七猫动态全目录与受限标记／首章试读、详情网页地址待运行验证，不能将本次编译描述为功能实测通过。未生成版本号副本，未发布。

## 详情实际获取地址与一曲书库阅读反馈

- 用户要求详情网页入口显示实际获取地址：原始书籍 URL 与实际成功响应 URL 现分开记录。Book 新增默认空的 fetched_url，普通规则详情和自动详情仅在解析成功返回时记录 final_url（含真实重定向），不再覆盖原书籍标识 URL。详情网页浏览及悬停优先使用该字段，未记录实际响应的历史记录使用原始书籍链接并明确提示尚无实际获取地址，不通过补 www 或替换 m 推导地址。旧缓存缺字段可正常读取，地址修改未包含在当前用户运行的 EXE 中。
- 用户指出 www /14/14632/，独立核对该具体页面实际返回 200，因此不能仅凭 www 形式认定拼接错误；后续以实际成功响应字段为证据，不作域名外观推断。七语言提示同步。cargo check --tests --offline 通过（11.47 秒），未执行用例，未生成 EXE；新字段持久化与实际地址悬停待运行验证。
- 用户随后确认当前已交付无规则阅读测试包可以获取一曲书库某本书内容，截图显示《可是，我想你》32 条目录及试读内容，记录该书目录和内容获取为用户实测通过。对应主程序 SHA-256：6B4D484067B93D4553AE991E992E495DDC2F806A625BF1DCD0431D68AF4BEB5F。未单独确认章节切换、全部书籍、封面或七猫完整动态目录，不扩展验证范围。沿用 1.4.9，未发布。
## 源级访问模式、独立子站边界与黑岩适配（待构建实测）

- 用户要求默认自动、异常时可按源选择 www 桌面站／无 www（裸域）／m 移动站。已在书源与分类间加入独立模式选择，默认自动，按源 URL 自动保存；自动保留三路并发，固定模式只提交一个候选，切换取消当前加载、清理该源导航缓存并重载。主页链接与分类地址提示跟随选中模式；本地已缓存内容不自动重新下载，已运行后台任务仍保留启动时配置。
- 提前分析并补充边界：固定模式禁止跨主机重定向及 HTTPS→HTTP 降级；带私有头、签名、POST 或特殊请求不安全时明确提示使用自动，不偷偷改写地址或回退另一主机。脚本 Java HTTP 同样检查目标是否符合固定主机；固定模式不保证 API 型书源可用。候选传输线程增加 panic 捕获并返回错误，避免无提示 0 本。设置保存失败时恢复原选择、保留错误，不启动按旧设置读取的新任务。默认移动浏览器标识用于移动公共导航；源自定义标识保留。
- 用户指出 jw.laikan.com 是独立子站，只应访问配置地址，且提供 /index 页面。只读核对工程原字段为 https://jw.laikan.com/。修正候选域名推导：独立子站不生成 www.jw... 或 m.jw...；模式控件对不适合切换的子站禁用并提示只用原地址，过期证书例外也仅限该主机。使用保守标签与常见多级后缀策略，不声称具备完整 Public Suffix List 识别；未知复杂域名不扩展。添加网站及导航探测保留输入路径、查询与片段，不再自动改根主页；已有用户工程未被改写。
- 独立请求 https://jw.laikan.com/index 返回 200，但正文只有 id=app 与 JavaScript 引用，无静态导航。域名／入口修正不等于此动态站点获取通过；通用首页 JavaScript 渲染仍未实现。本次也未忽略域名不匹配错误，允许过期证书不会放行错误主机名。
- 用户同时反馈黑岩列表标题混入图片属性，以及 JSON 正文规则在 HTML 上报选择器错误。实际首页含图片标签外的 width/height/alt 残片，现优先取有效图片标题及后续同书纯文本标题，保留封面去重。黑岩公开首章接口 /ajax/chapter/content/11358490 返回 JSON，free=true；独立试读回退的公开网页在明确 $.chapter.htmlContent 规则下改回其既有接口形式，仅限该域的 HTTPS、数字书籍／章节路径且无查询凭据，非免费标记拒绝当公开正文。未宣称应用内已验证读取成功。
- 新增模式候选数量／默认与无效值回退、独立子站与 /index 保留、传输 panic 上报、畸形图片标题用例。最终 cargo check --tests --offline 通过（8.10 秒），新增用例未执行、未生成新 EXE。七语言文案同步，模式切换及保存失败、特殊域名、重定向、黑岩实际书名和正文仍待运行验证。当前保持 1.4.9，未发布。
- 七猫首章入口修正：用户截图确认 /shuku/1879266-17294904110001/ 为首章，原逻辑错误采用详情静态最新章 /1879266-1793959032/。改为只解析公开详情数据的 continue_read_url 字符串，以 JSON 解码转义并校验同书籍、同站点范围、数字章节路径及无查询片段；不再将任意章节链接作为首章。已有本地真实页面数据确认入口与截图一致，阅读页包含 chapter-detail-article。增加最新章干扰、异站及异书入口回归用例，cargo check --tests --offline 通过（8.28 秒），仅编译检查，未执行用例、未生成 EXE，动态目录及实际首章读取待用户运行验证。

- 本轮用户明确授权后检查主程序进程与固定 EXE 均未占用，cargo build --release --offline 成功，Cargo 报告 1 分 52 秒，479 条警告。固定产物 target/release/unity_yaml_viewer.exe，产品版本 1.4.9，大小 54359040 字节，SHA-256 F0E85CA444621970EF7C63CE40182123B8F4430F5F7213906B60707833358C5A；已更新相邻校验文件及 target/v1.4.9-build-verification.json。包含上述访问模式、独立子站、实际地址、黑岩及七猫入口修正。此前 cargo check --tests 用时 8.28 秒；本轮未运行用例、未运行主程序、未执行全量测试，待用户测试，未发布。

- 用户对当前 1.4.9 测试包（SHA-256 F0E85CA444621970EF7C63CE40182123B8F4430F5F7213906B60707833358C5A）反馈七猫也可以获取，截图显示《封总，太太想跟你离婚很久了》正确首章正文，确认首章入口修正及独立试读成功。截图未显示章节数量，完整动态目录与章节切换仍未确认。用户另确认一曲书库《可是，我想你》32 章目录与正文在此包继续可用，记为回归确认；封面缺失仍未解决。不因单本试读成功扩大为书源全部功能通过。本轮仅更新验证记录，不重新编译、不升级版本。
- 用户明确暂不处理 laikan／锦文小说网，后续不继续为其补充通用首页 JavaScript 渲染或专项适配。已有独立子域名不叠加 www／m、保留配置入口路径的通用修正继续保留；该站获取未验证通过，标记为暂缓，不影响已确认的一曲书库与七猫首章结果。本轮仅更新范围记录，不编译。
## 详情无目录时跟随阅读入口（2026-12-17，待运行验证）

- 用户要求已有导入源与自动添加源在详情页未找到目录时，继续进入明确的开始阅读入口，再解析阅读页或其目录链接。普通导入目录规则返回未解析到目录后新增自动目录回退；自动识别优先当前页目录，其次目录链接，再跟随唯一明确的开始阅读入口。限定同书籍与站点范围，保存独立试读入口；已访问地址与最多 80 步限制避免循环。目录返回已访问且无法识别的详情页时明确失败，不将首章当成完整目录。保留七猫已确认的专用入口处理，不继续适配 laikan。
- 只读核对用户提供 http://m.idingdiange.com/147/147191/ 返回 200：页面实际含最新章节预览与正文两个 .intro / ul.chapter 分区、开始阅读及 index_2.html 目录分页。阅读页 /66388268.html 返回 200，目录链接回到详情页，正文下一页是 /66388268_2.html。因此本站并非只有进入阅读才存在目录，也需要修正详情静态分区识别。自动目录新增该移动布局，过滤最新章节，沿目录下一页读取。已有明确 HTTP 入口允许在同协议内跟随，不强行转换 HTTPS。
- 导入正文规则没有配置 nextContentUrl 时，补充显式下一页指向同一数字章号 _数字.html 的分页识别；不会把下一章拼入当前章，不推导请求地址。现有非空规则继续优先。静态规则回退不绕过权限、付费或脚本限制；通用任意 JavaScript 阅读按钮不在本次实现范围。
- 新增移动目录过滤／分页、HTTP 阅读入口及正文同章分页与异站／异章拒绝用例。cargo check --tests --offline 最终通过（7.53 秒），仅编译检查，用例未执行、未编译 EXE、未运行应用；全目录数量、顺序、试读和章节切换待授权构建及用户验证。版本保持 1.4.9。
## 潇湘推荐项误作目录与黑岩阅读入口纠正（2026-12-17，待运行验证）

- 用户反馈潇湘书院《穿书，灭世半妖的假千金妻》已加载 6 章但正文失败，且浏览器无需登录。核对公开详情 /book/37567264603918507 与首章 /chapter/37567264603918507/100856820364540981 均返回 200，首章仍含 main#content（正文 HTML 3249 字符），并非容器改变；已更正排查中的初步判断。用户缓存中的 6 条实际是《簪星》等其他书详情地址，根因是 .profile-main li 在作品介绍页匹配了推荐书。
- 通用导入目录解析在宽泛列表规则之前，先跟随唯一明确的目录／作品目录链接；潇湘实际公开目录为 /chapterlist/37567264603918507。统一识别 /chapter/书号/章号 所属书籍，潇湘目录拒收 /book 推荐链接与其他书章节。无规则目录同样支持 profile-main 中真实的数字章节路径，不接收推荐书。已有潇湘错误目录缓存，在详情试读和开始阅读入口不再复用，重新取目录；未删除用户外部工程或缓存文件。
- 用户另反馈黑岩《我在大唐卖烧烤》仍报 $.chapter.htmlContent 用于 HTML。真实详情的开始阅读与目录都指向 /chapter/139053，原先将目录页误作为独立试读页。新目录入口流程先进入该目录页（公开 HTML 有 5184 条 chapter 行），再使用既有章节 URL 到 a.heiyan.com/ajax/chapter/content/章号 的转换规则。只读首章接口 /11230357 返回 200，free=true，正文 HTML 3152 字符；先前另一本书接口成功不代表此流程已通过。保留对受限正文的检查，不绕过订阅。
- 新增目录入口与推荐项拒收、同书现代章节路径、黑岩章节规则映射用例。cargo check --tests --offline 最终通过（7.51 秒）；用例未执行、未生成新 EXE、未运行应用，目录数量顺序、错误缓存恢复和实际正文仍待验证。保留本轮丁丁小说及通用阅读入口修改，laikan 继续暂缓，版本 1.4.9 不变。
## 移动上下文请求头导致桌面候选未尝试（2026-12-17）

- 用户截图显示笔趣阁14《玄鉴仙族》在浏览器桌面页可打开，程序报 HTTP 403 浏览器验证。核对源为 http://m.iinbqg.com/，带 Origin、Referer、Android Client Hints、x-requested-with 应用标识；旧公共路由过滤器将这些上下文头全部当成私有头，直接单路读取移动站，未提交桌面候选。本轮未发现并发竞速因单路 403 提前结束的逻辑，公共候选本已逐条等待解析成功。
- 将浏览器／应用上下文头与授权头区分：无正文的公开 GET 可携带上述有限上下文名称参与候选选择；桌面路径及跨 origin 路径移除这些上下文头，桌面沿用桌面 UA，原移动路径保留自定义移动 UA 与上下文。Cookie、Authorization、自定义密钥／签名头、POST 和签名 URL 等仍不能扩展路由，不向其他主机复制凭据。固定模式仍只尝试选定路径。
- 独立读取用户浏览器裸域 http://iinbqg.com/144/144344/ 实际返回 403、Just a moment 验证页面。因此本轮只能确认请求候选遗漏已修正，不能因用户浏览器可访问便宣称普通 HTTP 获取已通过。未接管用户浏览器、未提取登录或验证 Cookie，也未实现浏览器验证绕过。单路错误补充主机和真实请求地址，保留受限正文／字体／取消错误的终止语义。
- 新增上下文头可参与公共候选、桌面移除头／移动保留头、授权头仍禁止扩展的用例。cargo check --tests --offline 最终通过（7.03 秒），仅编译检查，未执行用例、未生成新 EXE；此站目录及正文待运行验证。此前丁丁、潇湘、黑岩等修改仍包含在本轮待构建源码中。
- 2026-12-17 用户明确关闭程序并授权编译四站测试包，编译前重新确认主程序进程与固定 EXE 均空闲。cargo build --release --offline 成功，Cargo 报告 2 分 16 秒，命令计时 136.75 秒，479 条警告；未重复执行此前通过的 cargo check --tests（最终 7.03 秒），本轮用例未执行。固定 EXE 产品版本 1.4.9，大小 54130176 字节，SHA-256 DCDA5ECDC4474A91B15A753AF8A1ACDDF8622E2A7B051A80D9A69C5861117D3B；相邻校验文件及 target/v1.4.9-build-verification.json 已更新。包含丁丁移动目录／正文分页、通用开始阅读与作品目录入口、潇湘推荐项过滤及错误目录重取、黑岩目录入口、笔趣阁14移动上下文头公共路径修正。未运行主程序、未全量验证，四站实际结果待用户测试；笔趣阁14 CLI 仍收到验证页，不宣称已可获取。版本保持 1.4.9，未发布。

- 用户新截图确认笔趣阁14已尝试三路，但移动目录 /144_144344/ 被原样套到桌面域名导致 404。对 iinbqg.com 家族的纯数字书籍根目录增加限定路径适配：桌面 /分组/书号/，移动 /分组_书号/；不推广到其他网站，不猜测章节路径。移动站 HTTP 403 仍未解决。未生成新 EXE，实际获取待运行验证。

- 用户反馈当前测试包中潇湘书院可以获取，确认本轮作品目录入口／推荐项误作章节修正后的用户测试结果为通过。用户未单独说明完整目录、章节切换或全部书籍情况，不扩大验证范围。此反馈对应上一轮已交付 EXE（SHA-256 DCDA5ECDC4474A91B15A753AF8A1ACDDF8622E2A7B051A80D9A69C5861117D3B），不包含随后尚未构建的笔趣阁14目录路径修正。本轮仅更新验证记录，不编译。

- 用户指出笔趣阁14域名限定路径转换不通用，已撤回尚未构建的该特殊处理；此前版本记录中的路径适配条目视为已撤回，不代表当前能力。跨站实际地址发现仍待完善，不能只换域名或推导分隔符。用户反馈黑岩新包三路目录均失败，按程序桌面标识独立请求目录仍返回 200，尚不能据此认定应用链路通过；准备 ignored 的 live_heiyan_directory_flow 定向诊断，记录真实详情／目录地址、匹配行数、首章地址与正文字数。未执行诊断、未生成 EXE，等待用户依工程要求明确授权。

## 黑岩真实诊断及硬编码审查（2026-12-17）

- 用户明确关闭程序并授权编译、运行黑岩诊断。占用检查通过。首次测试程序编译 2 分 46 秒，执行 0.02 秒被沙箱网络 os error 10013 拒绝；授权范围内重跑联网诊断。对照文件与独立请求都能匹配 5184 行，但真实目录竞速先收到裸域登录页和移动 w2 页面，移动页面空章节却当作成功，终止竞速，桌面结果未等到；随后通用回退覆盖了最初错误。此前关于需要登录的可能性未被证实，确切根因是通用空结果判定。
- 在导入目录解析器内统一拒绝章节为空且无后续入口的结果，让竞速继续等待其他候选；不新增黑岩域名判断。允许明确目录入口返回空列表加后续地址。修正后的真实诊断通过：桌面匹配 5184 条目录，第一章按源内既有 chapterUrl 规则得到 https://a.heiyan.com/ajax/chapter/content/11230357，正文 2577 字符。最终测试程序增量编译 20.08 秒，用例执行 17.42 秒，1 个定向用例通过；不代表全部章节、全量测试或主程序界面验证。日志 target/heiyan-diagnostic-fixed.log；本轮未编译 Release 主程序，固定 EXE 仍为上一轮测试包。
- 其他诊断编译／执行记录：初次允许联网复用构建 0.79 秒／执行 6.41 秒失败；请求差异对照 38.75 秒／13.82 秒失败；路由错误记录 20.71 秒／14.45 秒失败；目录推进记录 19.70 秒／13.62 秒失败。最终成功后不继续重复测试。
- 应用户要求检查站点硬编码。仍有笔趣阁6与九九站旧 URL 转换、部分源固定分类表、潇湘目录 URL 限定、七猫首章数据字段与动态目录、黑岩 JSON 接口回退、番茄／QQ 等公开页面专用处理。部分带站点名称的 yanqing/bqg 函数实际按页面结构触发，不能仅凭命名认为域名硬编码。笔趣阁14新增域名路径转换已撤回，不在当前源码能力内。
- 后续通用化优先级：实际导航与书籍／目录链接发现（替代路径推导）、目录区域及同书链接校验（替代推荐项误收的单站补丁）、明确正文分页识别（区分下一章）、声明式站点规则（隔离确需保留的 API／动态字段）。本轮实际落实的是空目录竞速修正；其余为审查结论和后续工作，不宣称已全部重构。保留用户已确认的七猫和潇湘行为，避免未经验证的大范围删除适配。laikan 继续暂缓。
## 通用解析整理与定向回归（2026-12-17）

- 应用户要求，在保留已正常源专用规则的前提下完成一批通用化：自动详情与导入详情共用唯一明确目录入口识别，导入 tocUrl 有有效结果时仍优先使用；识别作品目录、返回目录、查看更多章节等常见标签和末尾省略号，不跟随有歧义、异书、JavaScript 或最新章节链接。书籍关联支持 /book/、/chapter/、/chapterlist/ 明确结构的数字或文字书号，不通过猜分隔符生成请求地址。
- 去掉目录项校验中对 xxsy 域名的限定：按已知详情／目录 URL 与章节 URL 的关系拒收推荐书和其他书章节；未知或 API 型 URL 继续交由导入规则处理，避免泛化导致接口失效。原有错误目录缓存检查复用此校验。七猫字段与动态目录、黑岩 JSON 接口、番茄／QQ 等专用内容处理保留；笔趣阁6／九九旧地址兼容尚保留，未宣称任意地址转换已实现通用定位。
- 固定分类兼容表从 Rust 域名分支整理为 src/reading/engine/static_categories.json 的独立声明规则，加载器按主机查表，保持原分类名称、顺序、分页地址和 builtin 语义。此项是隔离确需保留的回退规则，不把固定地址改名后宣称自动发现。普通网站已有实时导航优先流程保留，本轮不强制改变已正常内置源的取分类顺序。
- 定向回归发现一处既有通用封面缺口：书名锚点在前、同书无 alt 封面锚点在后，后者此前因标题为空跳过。现从已识别同书项复用标题并合并封面；不依赖一曲域名。另两条用例仍断言没有主页，按用户早已要求的主页首项更新断言，保留原分类与逗号解析检查。
- 用户明确允许编译运行本轮定向回归。构建前重新检查主程序和固定 Release EXE 空闲。首次测试程序编译 46.95 秒；回归 30 项通过、3 项失败、2 项联网用例忽略，用例进程合计 2.93 秒。修正封面与旧断言后，测试程序增量编译 35.95 秒，33 项静态定向用例全部通过、2 项联网用例默认忽略，执行合计 2.94 秒。覆盖自动目录／同书关系、丁丁分页布局、七猫首章入口、一曲链接与封面合并、潇湘推荐过滤、黑岩 URL 规则、动态目录验证、旧模板及移动头隔离，日志 target/reading-general-regression.log。
- 随后明确执行两个联网用例：黑岩 live_heiyan_directory_flow 通过，5184 条目录、首章 2577 字符，执行 15.61 秒；详情阶段直接识别 /chapter/139053。一曲 live_yiqu_automatic_details_catalog_and_body 通过，25 条公开可链接章节与首章 1099 字符，执行 5.43 秒；不据此宣称全部目录或全部书籍可用。对应 target/reading-general-live-heiyan.log 与 target/reading-general-live-yiqu.log。
- 本轮共 35 项定向用例通过，不代表全量验证。未运行主程序界面、未编译 Release 主程序，target/release/unity_yaml_viewer.exe 仍是上一轮测试包；版本保持 1.4.9，未发布。七猫完整动态目录、各站全部章节、所有封面及复杂跨站地址自动定位均未扩大验证结论。
- 用户明确关闭程序并授权编译主程序，重新检查进程与固定 EXE 空闲后 cargo build --release --offline 成功；Cargo 报告 2 分 17 秒，命令计时 137.99 秒，479 条警告。固定 EXE 产品版本 1.4.9，大小 54498816 字节，SHA-256 85AF69B42081C60EB158E380D1FED0DA09BC82897544989F3C5D1CF83150BDB3；相邻校验文件及 target/v1.4.9-build-verification.json 已更新。包含本轮通用解析整理、同书封面合并和黑岩空目录竞速修复；不包含已撤回的笔趣阁14分隔符转换特例。此前35项定向回归通过，本轮未重复运行相同用例；未运行主程序界面、未执行全量测试，等待用户实测，版本1.4.9不变，未发布。

- 用户确认当前1.4.9主程序测试包中黑岩阅读已能获取目录和正文，记录为应用内用户实测通过，对应 EXE SHA-256 85AF69B42081C60EB158E380D1FED0DA09BC82897544989F3C5D1CF83150BDB3。确认覆盖目录与正文获取，未单独确认章节切换、全部书籍或付费章节，不扩大验证范围。本轮仅更新验证记录，不编译、不修改版本号。

- 用户新反馈笔趣阁6目录分页 TLS handshake eof，以及笔趣阁14桌面可打开但详情规则匹配失败。核对后，笔趣阁14配置要求移动版“查看更多章节”链接，桌面详情没有该链接时旧逻辑会直接拒绝，即使页内已有完整目录。补充通用结构证明：导入 tocUrl 无匹配且通用目录识别确认当前页有同书有效章节时，以实际响应地址作为目录地址；仅有推荐链接、空目录或外书章节不接受，不新增域名路径改写。新增页内目录、无目录入口及推荐／异书拒绝用例，cargo check --tests --offline 通过（9.67秒），新增用例未执行、未生成EXE，笔趣阁14实际读取待验证。
- 独立读取用户提供 http://www.iinbqg.com/130/130978/ 返回403，故尚未取得用户浏览器该次桌面HTML，不能宣称此站已修好。https://www.bbiquge.net/book/wx/list2.html 独立 curl 请求同样出现 schannel TLS 握手失败，未取得页面；当前已存在一次TLS1.2兼容尝试，本轮不增加HTTP降级、不绕过证书校验，不把此连接失败描述为目录解析修复。需要连接恢复后再核验目录分页。版本保持1.4.9。
- 用户反馈玄幻阁网1首页空白。核对工程真实入口 http://wap.xuanyge.org/ 实际成功跳转到 http://wap.xuanhuange.info/（200），公开首页包含 /info-220996/ 等书籍链接及分类／排行入口，不需新域名特例。原 public_landing 仅接受跨域 HTTPS，且 auto_listing／category_listing 用旧域名拒绝真实新站，导致首页已打开仍报未匹配。
- 通用接纳规则补充原入口本为 HTTP 的公开跨域响应；HTTPS 原入口不接纳 HTTP 落地，携带 Cookie 等私有头的跨域落地继续拒绝。自动首页和分类列表使用相同接纳规则，从实际响应的 origin 解析链接，成功读取书籍后记住实际落地，保留原源标识及分源设置。未按玄幻阁域名增加分支，未改写用户工程。
- 新增 HTTP 跨域落地、同源身份保留、HTTPS 降级拒绝及私有头拒绝的用例。本轮仅 cargo check --tests，未编译或执行测试程序、未编译 Release，应用效果待验证。笔趣阁14页内目录修正亦仍待构建，笔趣阁6 TLS 错误未解决。
- 用户截图确认笔趣阁19《第九特区》首章共3页，真实地址为 28968186.html、28968186_2.html、28968186_3.html，程序错误请求28968186_2_2.html。源 nextContentUrl 脚本本来一次枚举所有后续分页，但 Node.url 只取数组字符串化后的首行，第二页又重跑脚本，在已带_2的 baseUrl 上重复追加分页后缀。非HTTP相对地址 join 错误，而是数组分页规则语义丢失。
- 通用修正：正文 nextContentUrl 保留数组语义与多行地址，成功解析后按当页 base 一次解析为后续页队列，依次读取；即便数组仅1项也不在子页重新执行，空数组明确终止。普通单链接规则继续逐页求值。保留最多20页、2MiB、循环检查及已知下一章停止条件，不按域名或后缀进行替换；读取失败不当完整章节返回。新增单元素／多元素／空数组与标量区分用例，未执行、未生成EXE，仅编译检查。
- 独立请求用户首章页面本次返回403，未取得公开HTML，以上真实页号关系依据用户连续截图与已读取源规则确定；不宣称该书应用内已修复通过。旧源标识 m.xinbqg.info 与当前实际 m.iinbqg.com 的关系继续按真实请求处理，不改写用户书源工程。版本1.4.9保持，等待构建测试。
- 用户明确关闭程序并授权编译笔趣阁14／19及玄幻阁网1测试包，重新检查进程与固定 EXE 空闲后 cargo build --release --offline 成功，Cargo 报告2分18秒，命令计时138.42秒，479条警告。固定 EXE 产品版本1.4.9，大小54696960字节，SHA-256 CE89F1DE92EF4D47B3479EE30DBCF33796AF59F453F7D1555EFC59C0994B480F；相邻校验文件及 target/v1.4.9-build-verification.json 已更新。包含页内有效目录入口、公开HTTP旧站跨域落地、正文数组分页队列三项通用修正。此前对应cargo check --tests通过，新增用例本轮未执行，未重复编译检查、未运行主程序或全量测试；等待用户实际测试，不把此前35项回归结果扩展为本轮新增功能通过。笔趣阁6 TLS问题仍未解决，版本保持1.4.9，未发布。

- 用户确认当前1.4.9测试包中笔趣阁19已能获取正文，分页也正常，记录正文获取及同章分页为应用内用户实测通过，对应EXE SHA-256 CE89F1DE92EF4D47B3479EE30DBCF33796AF59F453F7D1555EFC59C0994B480F。确认支持本次正文数组分页队列修正；不扩展为全部书籍、章节切换或其他待测书源通过。本轮仅更新验证记录，不编译、不升级版本。

- 用户反馈笔趣阁14也可以了，记录当前1.4.9测试包中该源本次获取测试通过，对应EXE SHA-256 CE89F1DE92EF4D47B3479EE30DBCF33796AF59F453F7D1555EFC59C0994B480F。用户未单独说明全部目录、分页、章节切换或其他书籍情况，不扩大验证范围。该结果来自通用页内目录识别等修改，不包含已撤回的域名路径分隔符特例。本轮仅更新验证记录，不编译、不升级版本。

- 用户反馈笔趣阁6也可以了，记录当前1.4.9测试包中该源本次获取恢复正常，对应EXE SHA-256 CE89F1DE92EF4D47B3479EE30DBCF33796AF59F453F7D1555EFC59C0994B480F。此前独立请求曾复现TLS握手失败，本轮未新增该站TLS专项修复，因此记录为连接已不再阻塞本次用户测试，不将恢复归因于未实现的网络修正。用户未单独说明全部目录、分页和章节切换，不扩大验证范围。玄幻阁网1仍待用户反馈。本轮仅更新验证记录，不编译、不升级版本。

- 用户反馈玄幻阁网1也可以了，记录当前1.4.9测试包中旧HTTP入口跨域跳转后的本次获取测试通过，对应EXE SHA-256 CE89F1DE92EF4D47B3479EE30DBCF33796AF59F453F7D1555EFC59C0994B480F。确认通用实际落地识别在本次应用内测试生效，不扩大为全部分类、目录、正文和章节切换均已逐项验证。至此用户已反馈笔趣阁14、笔趣阁19（正文及分页）、笔趣阁6和玄幻阁网1本次测试可用；各源验证范围仍按原反馈保留。本轮仅更新验证记录，不编译、不升级版本。

- 用户反馈玄幻阁吧2某书详情已打开但目录失败，并提供实际目录 http://wap.xuanhuange.info/wapbook-220096/。只读详情 http://wap.xuanhuange.info/info-220096/ 返回200，真实锚点为“查看目录” /wapbook-220096/、“开始阅读” /wapbook-220096-75351320/。实际源标识仍是 http://www.xuankuks.com。标签“查看目录”本已支持，缺陷是同书校验不识别 info-书号 与 wapbook-书号 的关联。
- 通用扩展明确的 info/bookinfo/book/novel/wapbook 数字前缀 URL 结构，按书号关联详情、目录及带章号的阅读链接；只识别结构并跟随真实链接，不生成请求地址、不添加玄幻阁域名分支。同书目录解析接受实际观察到的 wapbook-书号-章号 章节形态，继续拒绝其他书号。新增相应入口、异书拒绝和目录行用例。
- cargo check --tests --offline 通过（9.40秒），新增用例未执行，未生成EXE。实际目录独立请求本次连接超时，未取得其HTML，因此章节容器、目录分页完整性及实际正文未验证，不宣称已修复通过。版本仍1.4.9。
- 用户反馈玄幻文学1会跳向m.xhwx8.com。实际工程为https://m.xhwx3.com，含Referer与移动UA；独立按实际HTTPS入口请求返回200并落到https://m.xhwx8.com/，首页有/book/73562.html等真实链接。public_headers此前拒绝Referer导致跨域落地不被接纳；现复用已有route_context_header判断，允许不承载授权的浏览器上下文参与公开迁移识别。公开探测仍只自行设置UA，不向新域名转发旧Referer、Cookie或授权头。新增上下文可接纳／Cookie及密钥不可接纳用例；cargo check --tests通过（8.02秒），用例未执行、未构建EXE。
- 用户另反馈玄幻文学2榜单标题、作者及正文有误。实际桌面首页整张排行卡是一个链接，内含数字序号、.bookName、.bookType、.bookAuthor，旧auto_books直接收集全锚点文本，造成标题多行且作者为空。现优先明确书名子元素或有效title属性，过滤最新章节性质title，增加独立作者子元素识别；不靠删任意数字避免破坏数字开头的书名。
- 详情侧在导入书名规则无结果时，从当前响应的书籍元数据或唯一h1补正列表带来的标题；通用作者元数据补充meta name=author，不覆盖有效源规则值。实际移动详情有OG元数据，桌面详情只有name=author和单一书名h1；均已只读取得200页面核对，不按域名分支。
- 实际桌面首章包含#content外层导航和#htmlContent内层正文，移动为#nr1。原移动正文规则在桌面无匹配时落入#content，混入面包屑、书名、翻页按钮。仅在原规则为空的兼容回退中，优先更具体的#htmlContent，再保留原#content；原规则成功时不替换。
- 在线书籍点击“重新加载试读”现明确跳过正文缓存重新请求，正常打开仍复用缓存，本地导入TXT仍从本地读；不删除用户缓存。该行为用于验证新规则而不是重读已有错误正文。新增排行卡标题／作者分离、窄正文容器、meta作者以及刷新跳过旧缓存用例。
- 最终cargo check --tests --offline通过（7.83秒），仅编译检查，用例未执行、未生成EXE、未运行主程序；字段纠正、在线刷新与两源完整目录／正文待运行验证。版本保持1.4.9，未发布。
- 用户明确关闭程序并授权编译玄幻阁吧2／玄幻文学1／玄幻文学2测试包，重新检查进程及固定EXE空闲后cargo build --release --offline成功；Cargo报告2分09秒，命令计时129.97秒，479条警告。固定EXE产品版本1.4.9，大小54600192字节，SHA-256 F8D5EA32B93C1831BD04AF3368C58FA4832CBAC59EF92E6A7C9B7B992DEC61D5；相邻校验文件及target/v1.4.9-build-verification.json已更新。包含info/wapbook目录关联、带浏览器上下文的公开跨域识别、排行书名作者拆分、详情字段补全、正文容器与在线试读重新加载修正。此前cargo check --tests通过，新增用例未执行，本轮未重复相同检查、未运行主程序界面或全量测试，实际效果待用户验证，版本1.4.9不变，未发布。

- 用户反馈玄幻阁吧2已得到40条目录但首项公告正文失败。只读缓存检查同书另有1582条目录，均从作品相关公告开头，后续存在“第一章 百世书”等正文。当前不能仅凭40条判断站点只有40章，不能按URL数字随意排序或删除公告。目录／正文HTTP独立请求均连接超时，HTTPS证书不受信任而被拒绝，未绕过校验；正文容器、分卷及目录续页仍待取得实际HTML诊断，未实现新修复、未宣称通过。
- 用户另反馈点击部分源间歇“拒绝访问(os error 5)”，随后可恢复，且TVBox1.4.8也曾发生。Microsoft Win32定义5为ERROR_ACCESS_DENIED，不是HTTP403；暂未取得具体失败操作路径，不能认定必然为权限、占用或杀毒。源码显示阅读自动保存主要写uybk-cache/library.json，TVBox工程和其他缓存也使用临时文件原位替换；不是uybk与utv直接互锁同一文件。现有临时文件含PID和纳秒后缀，未发现固定同名临时文件必然冲突的证据。
- 本轮补充定位信息，未盲目加重试、全局写锁或改变权限：阅读缓存创建目录／创建临时文件／写入同步错误附路径；Windows公共MoveFileExW失败附源和目标路径；TVBox工程保存附工程路径；Node版本探测、阅读脚本启动及TVBox运行脚本写入／Node启动错误附操作和路径。原OS错误保留，下一次可区分缓存写入、工程替换或组件启动。未写入外部用户工程、未调整杀毒与系统设置。
- cargo check --tests --offline通过（9.72秒），仅编译检查，未执行回归用例、未生成新EXE；间歇拒绝访问的根因仍待新诊断信息，不将错误信息增强描述为已解决冲突。版本保持1.4.9。
- 用户质疑再次出现_2_2是否是硬编码。核对玄幻阁子规则：nextTocUrl为脚本，读取总页数后用baseUrl一次枚举所有_2/、_3/等目录页；nextContentUrl则是实际下一页锚点。上次修正仅用于正文nextContentUrl，遗漏目录nextTocUrl，这是覆盖范围不足，并非域名限定或把_2_2强行替换为_2的修复。
- 正文与目录现共用page_links解析器，保留数组／多行列表语义。目录从成功候选返回的分页列表一次建立绝对URL队列，只依次消费，不在子页重跑枚举脚本；只有取到单一下一页链接的规则继续逐页求值。队列在候选解析成功后建立，避免失败候选污染下一路状态。脚本目录沿用160页上限，其他旧单链／选项规则保留兼容；不生成站点分隔符特例，不改用户工程。
- 新增完整本地HTTP目录回归用例，模拟脚本返回单元素分页数组，断言只请求/wapbook-220807/与/wapbook-220807_2/，目录含两页且不出现_2_2。该用例需Node组件，尚未执行。cargo check --tests --offline最终通过（8.26秒），未编译测试EXE或Release。玄幻阁吧2正文容器与公告分卷仍未取得HTML确认，未宣称本次分页修正能解决其全部问题。版本仍1.4.9。
- 用户明确关闭程序并授权编译玄幻阁子目录分页测试包，重新检查主程序与固定EXE空闲后cargo build --release --offline成功；Cargo报告2分20秒，命令计时140.56秒，479条警告。固定EXE产品版本1.4.9，大小54601216字节，SHA-256 B585E240D3449238DE7B52B180453F896A7CB4BA51B17E7CC35A432F8FED1E3C；相邻校验文件及target/v1.4.9-build-verification.json已更新。包含目录／正文共享分页列表解析与目录队列修正，以及本地保存／替换／Node启动错误的操作路径补充。此前cargo check --tests通过（最终8.26秒），新增用例未执行，本轮未重复相同检查、未运行主程序或全量测试；目录分页待用户实测。玄幻阁吧2正文容器与公告分卷、间歇拒绝访问根因仍未确认，不标记已解决；版本1.4.9保持，未发布。

## 重复翻页链接与同模板正文修正及回归（2026-12-17）

- 用户新包在玄幻阁子《从婴儿开始入道》取得807章后报正文分页循环。实际只读首章 /wapbook-203400-67563532/ 返回200，页首／页尾各一处下一页均指向 /wapbook-203400-67563532_2/，正文为#nr1。上一版page_links将重复的标量链接误判为多页枚举，重复读取同页后触发循环。现先按地址去重，再判断唯一数量；保留显式数组语义（即便只有一项），重复的单步导航继续逐页求值，不取消真正循环检测。
- 取得真实目录 /wapbook-220096/ 后确认 .chapter 及实际下一页 /wapbook-220096_2/。扩展明确数字书号结构的目录／章节子页关联，识别目录书号_页码与阅读书号-章号_页码；同章分页仍只跟随实际下一页链接，不生成URL、不接收其他书号／章号。此前自动目录可能止于40条的结构缺口由此补充，原站公告和分卷顺序不删除、不数字重排。
- 提取通用body_fragment供自动正文与导入规则无匹配时共用，优先窄容器#htmlContent、#nr_content、#nr1、#chaptercontent等再用外层#content，补充本次已观察到的移动模板。仅原导入正文无结果时回退，原有专用正文规则成功则保留；未新增域名判断。
- 在线重新加载试读同时刷新目录和正文，避免复用先前缓存的40条目录。普通打开仍复用缓存，本地TXT不重新联网。目录更新保留收藏、隐藏状态和阅读段落，并按章节URL映射当前阅读位置；新列表变短、或已有阅读进度找不到原章节时不覆盖旧目录。章节文件以URL哈希命名，刷新不删除已有缓存。
- 用户明确授权本轮定向回归；编译前重新确认主程序与固定EXE空闲。普通Windows沙箱启动器曾连续报CreateProcessWithLogonW 32，导致诊断命令无法启动；低风险检查及已授权测试改用允许的提升执行完成，不修改系统权限。该工具启动器共享冲突不等于已定位应用os error 5根因，后者仍待带路径的实际报错。
- 测试程序构建：首次53.96秒；加入真实斜杠页码边界后34.44秒。43项静态／本地HTTP定向回归通过，执行合计7.92秒，2项联网用例默认忽略。覆盖目录数组只执行一次、正文重复上下导航时正确读取3页、下一章不拼接、窄容器、书号关联及已有规则兼容。日志target/reading-navigation-regression.log。
- 新增并明确运行联网用例live_public_duplicate_navigation_and_body，测试程序增量编译27.67秒，用例执行1.25秒，实际公开首章经原规则无匹配后的#nr1回退及去重分页，正文3467字符，测试通过。日志target/reading-duplicate-live.log；未输出正文原文、不据此宣称全部书籍可用。
- 目录缓存保护实现后测试程序编译52.50秒。先前命名空间过滤误匹配0项，不计作通过；按实际函数名执行3项目录刷新／正文缓存／进度用例通过，执行合计1.81秒。日志target/reading-preview-refresh-regression.log。引擎逻辑未再变化，43项不重复执行。
- 本轮共47项定向验证通过（43+1联网+3缓存进度），未全量测试、未运行主程序界面、未编译Release主程序；固定EXE仍为B585E240D3449238DE7B52B180453F896A7CB4BA51B17E7CC35A432F8FED1E3C版本。玄幻阁吧2完整目录／公告分卷的应用内结果待用户验证，不能把本轮用例通过描述为该源所有功能完成。版本保持1.4.9，未发布。
- 用户明确授权编译主程序，重新确认进程与固定EXE空闲后cargo build --release --offline成功，Cargo报告2分03秒，命令计时124.05秒，479条警告。普通沙箱启动器仍存在共享冲突，授权范围内使用提升构建，不改变产品权限。固定EXE产品版本1.4.9，大小54162944字节，SHA-256 4414302AF743ACE945C4F083F92C7D5F38F5AB41C91E5A6D4C91711F52F9B079；相邻校验文件及target/v1.4.9-build-verification.json已更新。包含重复翻页链接去重、目录／正文斜杠子页、通用正文容器与重载目录／正文及收藏进度保护。此前47项定向验证通过，本次未重复同源码用例；未运行主程序界面、未全量测试，待用户实测。版本1.4.9保持，未发布。

## 已枚举目录页有界预取与性能对照（2026-12-17）

- 用户确认玄幻阁子《夜无疆》已可获取，但界面完整流程耗时约20秒。记录本次获取为用户实测成功，不扩展为所有书籍全部功能。核对目录910条、实际第一页显示第1/23页，单独curl该页200、约0.395秒；现有流程串行完成所有目录后才取试读，存在累计等待，不能仅凭总时间将20秒全部归于某一种请求。
- 增加独立catalog_prefetch模块，只对已枚举的同源公开目录URL，每批最多3页下载预取，按原页序在原调用线程解析。复用PageRace传输线程、脚本上下文快照及全局12个传输槽，不在线程里解析页面或执行源规则。最多缓存3页（每页仍受8MiB限制）；失败仍返回错误，不把部分目录当成功。取消沿用现有逻辑，在途阻塞请求仍受原超时限制。
- 适用条件保守：自动模式、同origin、无查询/片段/凭据的HTTP(S)纯GET公开请求、原流程无需多主机竞速。Cookie、Authorization、签名头、特殊请求、固定模式、多路径请求或未枚举下一页保持原串行／竞速行为，不改变地址，不预猜目录页。不是特定域名优化。已知目录地址建立请求仍在原调用线程执行，解析顺序、去重、章节上限和持久化流程不改。
- 新增并发屏障测试（3个请求到齐才返回）、逆序响应仍按目录交付、取消与释放标志、私有/跨源/带参数/多路径请求拒绝预取，以及完整5页目录整合（1页→3页同时→末页）验证，确保页序一致且数组只执行一次。
- 用户关闭程序并明确授权本轮测试与同书性能对照；编译前检查主程序及固定EXE空闲。测试程序首次编译45.38秒。初轮定向回归执行10.45秒，48项通过、1项整合失败，原因是Windows测试监听非阻塞状态被接受的socket继承，测试读取报10035；显式恢复接受socket为阻塞模式后，测试程序增量编译26.28秒，整合用例执行1.37秒通过。受夹具修改影响的另外4项复验通过，进程执行合计6.73秒。其余同源码已通过用例不重复运行。
- 本轮49项不同静态/本地HTTP定向用例均已通过。随后执行明确ignored的真实23页性能对照live_catalog_prefetch_comparison：同一本书串行10.589秒，3页预取4.115秒（目录阶段减少约61.1%，约2.57倍）；两次均910条，逐条地址及顺序严格相同，用例执行14.70秒通过。此为单次目录阶段实测，不代表界面20秒全流程必然缩至4秒，也不保证所有网络下相同比例。日志target/reading-prefetch-live-comparison.log。
- 合计50项定向验证通过（49静态/本地+1真实性能对照），未全量验证、未运行主程序界面、未编译Release主程序。固定EXE仍为4414302AF743ACE945C4F083F92C7D5F38F5AB41C91E5A6D4C91711F52F9B079旧测试包；新优化待用户授权构建与界面实测。版本仍1.4.9，未发布。
- 用户明确授权编译目录预取优化主程序，重新检查主程序与固定EXE空闲后cargo build --release --offline成功；Cargo报告1分53秒，命令计时113.39秒，479条警告。固定EXE产品版本1.4.9，大小54586880字节，SHA-256 9924BC24E2ABA88617A26FDC93D201631D0B5EF72083F6EB3C30099AB0C88602；相邻校验文件及target/v1.4.9-build-verification.json已更新。包含最多3页公开目录预取、原顺序解析及原有请求兼容边界。此前50项定向验证通过，本轮未重复同源码用例；实际910章目录对照为10.589秒降至4.115秒，不代表界面全流程耗时。未运行主程序界面、未全量测试，等待用户实测；版本1.4.9保持，未发布。
