# Unity YAML Viewer

**不打开 Unity，也能查看资源、编辑属性和预览材质。**  
Inspect Unity assets, edit properties and preview materials without opening Unity.

[中文](#中文) · [English](#english) · [下载 Windows x64 / Download](https://github.com/EkyoZZ/UnityYAMLViewer/releases/latest)

## 中文

### 已支持

**Unity 相关**

- **资源查看与编辑**：浏览 Prefab、Scene、Asset 的层级和引用，预览 Prefab 动画，编辑已识别属性并校验、保存与撤销修改。
- **材质与场景预览**：查看材质、Shader、场景、模型、Spine（自动识别 3.8 和 4.2）和部分粒子效果，支持粒子播放控制与时间回放、兼容 UI 图片材质的 UV 动画与扰动、网格材质 UV 动画与顶点色，以及正交／旋转预览视角。独立 FBX 按模型记住贴图设置和动作列表，支持后加子骨骼播放旧动作。 Model 和 Image 共用贴图图层与撤销记录，引用同一贴图的材质槽共享编辑，不同贴图独立编辑，可加载带 UV 的 FBX / OBJ，支持透明与单双面预览、模型线框、UV 边界预览与 UV 图层及二维与模型分屏编辑，保存分层 PSD 或导出 PNG、TGA。
- **目录与图片浏览**：支持多根目录、文件名搜索、目录树与独立瀑布流浏览，按需加载图片、PSD／PSB、Prefab及本地视频缩略图，支持视频悬停短预览、可见GIF和粒子动画；支持文件夹卡片进入及目录树联动，可递归浏览并自动恢复目录。
- **动画优化**：预览与对比受支持的 FBX／`.anim` 减键，支持原位替换或另存，界面原位保存后自动刷新已载动作。可在界面或 CLI 批量处理文件与目录，生成逐 Clip 减键及文件大小报告。
- **序列与精灵图集**：拆分或合成序列，制作支持矩形和多边形排布的 `.uyatlas` 工程，可查看精灵轮廓，开启凹多边形后会简化轮廓近点，并可将小图排进凹口。导出 PNG 时可设置透明像素的颜色处理，并生成 Unity TexturePacker Importer 使用的 `.tpsheet`。
- **图片工具**：支持通道查看、PNG／TGA Alpha Bleed、TGA／JPG 描述信息安全清除、九宫格、Sprite Border、去底色、多格式导出和 PNG 批量优化。
- **Image 与绘 Tile**：支持调整画布尺寸、分层绘制、像素标尺、辅助线及矢量路径编辑。Image 可缩放图像并原位保存，分层 PSD 可保留受支持的样式、横排文字、复合矢量形状和智能对象。

**附加工具**

- **小说阅读**：用 `.uybk` 管理书源、订阅和书架，可直接添加网站并识别分类、搜索与试读，也可导入本地 TXT。支持阅读进度、缓存与 TXT 导出、后台下载管理，以及可选的 Kokoro／Qwen3-TTS 离线朗读。
- **文档阅读与编辑**：文本和代码高亮；Markdown／RTF 原生直读，支持常用 HTML 与富文本。Windows RTF 支持独立编辑、图片和表格。
- **文件与表格预览**：预览 PDF、办公文档及常见图片，图片预览共用缩放模式和通道选择。可编辑 CSV／TSV／PSV，或只读查看 XLS／XLSX／ODS，支持查找复制与固定行列编号。
- **音视频工具**：多文件编辑、转码与队列／合并导出，支持可恢复进度的页签／可选置顶的多个独立画中画窗口（视频等比缩放）／全屏播放、视频倍速与逐帧查看、播放列表、多音轨与字幕、单个音乐页签跨页签持续播放与后台切歌、网络音乐断线续播、网络音频无转码缓存及本地同名／来源LRC同步歌词及波形切换、音乐悬窗歌词调色和支持左右滚动、上下滚动、鼠标穿透和播放控制的独立桌面歌词条、内嵌／外部音轨波形与试听、独立字幕预览、透明视频 GPU 播放及编辑预览、序列输出、画面比例和可续编／打包的工程。字幕支持生成与语言匹配、中英日韩离线／实时翻译及缓存回放、独立播放叠加及统一或原生 ASS 显示、ASS／SSA／SRT／WebVTT 编辑与字幕转换，以及内嵌字幕原格式提取、MKV 样式保留和画面烧录。
- **录屏**：Windows 支持屏幕、区域和摄像头录制，以及带实时预览的摄像头画中画。可录制系统声音、麦克风或两者混音，成品自动保存为 MKV／MP4。
- **网络视频**：支持多源频道列表、HLS 预取、音视频分轨或合并缓存、TVBox 歌单并行缓存与按曲续传、自动续播以及网页视频提取与下载。TVBox 影视工程支持 CatPaw JS（ZIP）与 CMS（JSON）订阅的导入、导出和合并浏览，优先使用缓存，可定时或手动更新。支持 HEIC／HEIF（HEVC）封面、分类筛选、跨站搜索、选集换线、跳过片头片尾和本地订阅服务故障恢复。
- **四方连续图**：提取最小循环、错位排列图案，在矩形、菱形或六边形 Tile 上分层绘制并回绕边缘。可将单张矩形或菱形图拆成独立格子、逐格或合并导出 PNG，也可保存含图层和素材库的工程，另提供独立 PS 插件。
- **错误诊断**：共用日志记录 TVBox 联网故障与恢复结果、录屏问题、后台任务失败和运行时错误。
- **日常与组件管理**：多页签、最近记录、关闭到系统托盘与音乐控制、文件定位与关联、深浅主题、七语言、界面与文本中的系统彩色 emoji 和在线更新；按需安装组件，识别运行库可选 CPU／GPU 或同时保留，支持检测与手动路径。

### TVBox 功能免责声明

- 本项目的 **TVBox 功能仅提供订阅读取与媒体播放能力**，不内置影视内容，不提供第三方视频资源的托管或分发服务。
- 影视内容来自 **使用者自行添加的第三方配置订阅或播放地址**。软件根据配置请求对应资源，类似浏览器访问使用者输入的网址。
- 第三方订阅、站点及接口可能随时失效或变更。项目维护者**不对其可用性、内容准确性及授权合法性作出保证**。
- 请将相关功能用于学习交流及合法内容播放，遵守所在地区的法律法规，并通过官方渠道观看正版内容。使用者应自行确认所添加来源及所访问内容的授权情况。
- 本地缓存或下载由使用者主动操作，仅限依法获得授权的用途。请勿利用本项目侵犯他人权益；因违规使用产生的责任由使用者自行承担。

### 书源阅读功能免责声明

- 本项目仅提供阅读和本地缓存等工具功能，**不内置或提供书源、书源订阅或小说内容**，也不托管或分发第三方作品。
- 在线书籍来自**用户自行添加的第三方书源**。书源及其内容可能随时变更或失效，项目维护者不保证其可用性、准确性或授权状态。
- 请在阅读、缓存、下载或导出 TXT 前确认相关授权，遵守所在地法律法规及来源网站的使用条款。请勿未经授权复制或传播作品。

### 快速开始

1. 下载 Windows x64 程序并运行，拖入文件或目录。
2. Unity 资源尽量保留在原工程目录中，便于解析引用。
3. 选择对象查看属性，需要修改时启用编辑模式。

[使用指南](docs/user-guide.md#中文) · [详细功能与限制](docs/feature-reference.md#中文) · [命令行参考](docs/command-line.md)

### 待支持与当前限制

- Unity 二进制序列化、未知属性编辑、节点连线编辑和 Shader 生成尚不支持；场景等预览不能完整替代 Unity 渲染。
- PDF／Office 内置编辑、自由多轨剪辑、加密文档、宏格式和苹果办公格式尚不支持。办公文档可在 LibreOffice 中编辑，表格预览不重算公式或还原完整样式。
- Word／演示文档预览需要 LibreOffice 和 PDFium；媒体处理、网页提取分别需要 FFmpeg、yt-dlp。组播频道需要线路提供对应信号；浏览器助手不传 Cookie，部分站点或受保护视频无法播放。CatPaw 影视订阅需要 Node.js，网页嗅探需要 Microsoft Edge WebView2 Runtime；暂不支持安卓 JAR 和普通 JS Spider，解析不保证所有线路可用。
- PSB仅支持合成图只读预览；分层 PSD 编辑限于 8 位 RGB 像素层、组、基本蒙版与受支持的横排文字，智能对象支持移动、图层属性和栅格化，内部内容只读。只能读取合成图的智能对象文档可导出为普通图片。目录和图片浏览、ICO 兼容范围有限；图片去水印未开放，连续图不自动修补接缝；高度 Tile 暂仅支持旧工程只读预览。
- 可从首页或跳转后的站点识别分类。部分动态目录需要 WebView2，要求浏览器验证的页面可能只能在浏览器中查看。部分小说书源脚本需要 Node.js，仅兼容部分 Java 接口。暂不支持站点登录、漫画和 TXT 以外的阅读导出，订阅章节或使用专用字体的内容可能需要在官网阅读。
- 原位覆盖会修改源文件，撤销不是永久备份；九宫格替换前请预览或使用 `--dry-run`。

## English

### Supported features

**Unity features**

- **Asset browsing and editing**: Inspect Prefab, Scene and Asset hierarchies and references, preview Prefab animations, and edit recognized properties with validation, saving and undo.
- **Materials and scenes**: View materials, shaders, scenes, models, Spine (automatic 3.8 and 4.2 detection) and supported particle effects with playback controls, time scrubbing, UV animation and distortion for compatible UI Image materials, and UV animation and vertex colors for supported mesh materials, and fixed orthographic or rotatable preview views. Standalone FBX previews remember texture settings and motion lists per model, and play older clips on skeletons with added child bones. Model and Image share texture layers and undo history, with shared editing for material slots referencing the same texture and independent editing for different textures, loading FBX / OBJ models with UVs, transparent/opaque and single/double-sided previews, model wireframes, UV border previews and UV layers, side-by-side 2D and model editing, layered PSD saves, and PNG or TGA export.
- **Folders and images**: Browse multiple roots with filename search, folder trees and masonry, lazy image, PSD/PSB, Prefab and local video thumbnails, video hover previews and visible GIF/particle animation; enter folder cards with linked tree navigation, include subfolders and restore folder state.
- **Animation optimization**: Preview and compare supported FBX/`.anim` keyframe reduction, with in-place replacement or export, refreshing loaded actions after GUI replacements. Process files and directories in batches through the GUI or CLI with per-Clip keyframe and file-size reports.
- **Sequences and sprite atlases**: Split or combine frames, pack sprites into `.uyatlas` projects using rectangles or polygons, and inspect sprite outlines. Concave packing simplifies closely spaced corners and fits smaller sprites into notches. PNG export includes transparent pixel handling and optional `.tpsheet` metadata for TexturePacker Importer for Unity.
- **Image tools**: Inspect channels, apply PNG/TGA Alpha Bleed, safely clear TGA/JPG descriptions, use nine-slice and Sprite Border, remove backgrounds, export in multiple formats and optimize PNGs in batches.
- **Image and Tile editors**: Resize canvases, draw in layers, use pixel rulers and guides, and edit vector paths. Image can resample and save images in place, and preserve supported styles, horizontal type, compound vector shapes and smart objects in layered PSDs.

**Additional tools**

- **Novel reading**: Manage sources, subscriptions and a bookshelf in `.uybk` projects; add websites for category discovery, search and previews, or import local TXT files. Supports reading progress, caching and TXT export, background downloads, and optional Kokoro or Qwen3-TTS offline narration.
- **Documents**: Highlight text and code; read Markdown/RTF directly with common HTML and rich-text support. Edit RTF with images and tables on Windows.
- **Files and tables**: Preview PDFs, Office documents and common images with shared image scale modes and channel selections. Edit CSV/TSV/PSV or read XLS/XLSX/ODS, with search, copy and fixed row/column coordinates.
- **Audio and video**: Edit and transcode multiple files, export queues or merged media, and use resumable tabbed, multiple independent, optionally always-on-top picture-in-picture windows with aspect-preserving video resizing or fullscreen playback, video speed control and frame stepping, playlists, multiple tracks, subtitles, continuous playback and background track changes for one music tab, automatic music reconnection, lossless network audio caching and local sidecar/source-provided synchronized LRC lyrics and waveform switching, customizable lyrics in the floating music player and a desktop lyrics bar with horizontal and vertical scrolling plus click-through on Windows, embedded/external audio waveforms with track switching and independent subtitle previews, GPU playback/editor previews including transparency, image sequences, display ratios and resumable or shareable projects. Subtitles support generation and language matching, offline/live translation among Chinese, English, Japanese and Korean, cached replay, independent playback overlays and unified or native ASS display, ASS/SSA/SRT/WebVTT editing, subtitle conversion, extraction in the embedded track's original format, style retention in MKV and burn-in.
- **Screen recording**: On Windows, record screens, regions or a webcam, with live picture-in-picture preview. Recordings save automatically as MKV/MP4 with optional system audio, microphone audio or a mix of both.
- **Online video**: Browse multi-source channel lists, prefetch HLS, cache TVBox playlists in parallel with per-track resume and save audio and video tracks separately or together, resume playback automatically and extract or download web videos. TVBox projects import, export and combine CatPaw JS (ZIP) and CMS (JSON) subscriptions with cache-first loading, scheduled or manual refresh, HEIC/HEIF (HEVC) posters, category filters, cross-site search, episode and stream selection, intro and outro skipping and local subscription service recovery.
- **Seamless repeats**: Extract repeat units, offset motifs, and paint layered rectangular, diamond or hexagonal tiles with edge wrapping. Split a rectangular or diamond image into editable cells, export individual cells or the assembled PNG, or save layers and materials together in a project. A standalone Photoshop plugin is also available.
- **Diagnostics**: Shared logs record TVBox connection failures and recovery results, screen recording issues, failed background tasks and runtime errors.
- **Everyday tools and components**: Tabs, recent files, close-to-tray and music controls, file locations and associations, light/dark themes, seven languages, system color emoji in UI and text, and updates; install components on demand, keep CPU/GPU recognition runtimes separately or together, and use detection or manual paths.

### TVBox feature disclaimer

- The project's **TVBox features only provide subscription reading and media playback**. They do not include film or television content or provide hosting or distribution services for third-party video resources.
- Content comes from **third-party configuration subscriptions or playback URLs added by users themselves**. The software requests resources specified in those configurations, much like a browser visits a URL entered by its user.
- Third-party subscriptions, sites and interfaces may change or become unavailable at any time. The maintainers **make no guarantees regarding their availability, the accuracy of their content, or the legality of their licensing**.
- Use these features for learning, discussion and lawful content playback, comply with applicable local laws and regulations, and watch licensed content through official channels. Users should verify that the sources they add and the content they access are appropriately authorized.
- Local caching or downloading is initiated by users and is limited to legally authorized purposes. Do not use this project to infringe others' rights; users bear responsibility for the consequences of unlawful use.

### Book source disclaimer

- This project provides tools for reading and local caching. It **does not bundle or supply book sources, source subscriptions, or novels**, and does not host or distribute third-party works.
- Online books come from **third-party sources added by users**. Sources and their content may change or become unavailable at any time. The maintainers do not guarantee their availability, accuracy, or licensing status.
- Before reading, caching, downloading, or exporting books as TXT, check that you have the necessary permissions. Follow local laws and the source website’s terms of use. Do not copy or share works without authorization.

### Quick start

1. Download and run the Windows x64 app, then drop in files or folders.
2. Keep Unity assets inside their original project to resolve references.
3. Select an object to inspect properties; enable Edit Mode to make changes.

[User guide](docs/user-guide.md#english) · [Detailed features and limitations](docs/feature-reference.md#english) · [CLI reference](docs/command-line.md)

### Pending support and limitations

- Categories can be inferred from homepages, including after redirects. Some dynamic chapter lists require WebView2. Pages requiring browser verification may only work in a browser. Some novel source scripts require Node.js and only a subset of Java APIs is supported. Site login, comics and exports other than TXT remain unsupported. Subscription chapters and custom web fonts may require reading on the official site.

- Unity binary serialization, editing unknown properties, node connections and Shader generation are unsupported. Previews do not fully reproduce Unity rendering.
- Built-in PDF/Office editing, free multitrack editing, encrypted documents, macro formats and Apple office formats are unsupported. Office files can open in LibreOffice; spreadsheet previews do not recalculate formulas or reproduce full formatting.
- Word/presentation previews require LibreOffice and PDFium; media processing and webpage extraction require FFmpeg and yt-dlp respectively. Multicast channels require a network carrying those streams. The browser assistant does not transfer cookies; some sites or protected videos may not play. CatPaw subscriptions require Node.js and webpage sniffing requires Microsoft Edge WebView2 Runtime. Android JAR and ordinary JS spiders are unsupported; resolving cannot guarantee every source works.
- PSB supports read-only composite preview; layered PSD editing covers 8-bit RGB pixel layers, groups, basic masks and supported horizontal type. Smart objects support movement, layer properties and rasterization. Their contents are read-only. Smart-object documents opened as a composite can be exported as flat images. Folder/image browsing and ICO compatibility have limits. Image watermark removal is unavailable; repeat tools do not repair seams automatically. Existing raised Tile projects are read-only.
- In-place replacement changes source files; undo is not a permanent backup. Preview nine-slice replacements first or use `--dry-run`.

## 源码构建 / Build from source

安装稳定版 [Rust](https://www.rust-lang.org/tools/install) 后运行 / Install stable Rust, then run:

```powershell
cargo run --release
```

Windows 产物 / Output: `target/release/unity_yaml_viewer.exe`。编译检查 / Compile check: `cargo check`。

## License

[MIT](LICENSE)
