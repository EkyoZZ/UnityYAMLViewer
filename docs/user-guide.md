# Unity YAML Viewer 使用指南 / User Guide

[返回首页 / Back to README](../README.md) · [中文](#中文) | [English](#english)

[详细功能与限制 / Feature reference](feature-reference.md) · [命令行参考 / CLI reference](command-line.md)

---

## 中文

### 影视工程（.utv，兼容 .utvbox）

新建工程默认使用 `.utv`；旧 `.utvbox` 仍可直接打开并按原路径保存，不会自动改名。两者使用相同工程格式，也可手动将旧文件后缀改为 `.utv`。

1. 选择“文件 → 新建TvBox”，保存 `.utv` 文件；保存后自动进入独立影视页签。已有同名文件不会被新建操作覆盖。
2. 在“设置”中按类型添加来源：CatPaw JS 可填网址或本地入口文件；CMS / JSON 可填单个 JSON CMS 采集接口、包含 `sites` 的多站点 JSON 地址，或本地 JSON 文件。填写自定义名称，使用启用开关即时管理，修改自动保存，无需确定或应用。CatPaw 需要 Node.js 22+；纯 CMS 不需要 Node.js。
3. 启用来源的站点合并到统一列表，可在“设置 → 站点管理”筛选并启用／禁用，影视页按站点浏览或跨站搜索。选择分类、影片详情、播放线路与集数后播放；“源配置中心”保留在 CatPaw 来源卡片内，供账号等高级源侧配置使用，基本启用操作无需打开网页。
4. 收藏与观看历史合并到“过刻”，内部依次显示“观看历史（数量）／收藏（数量）”页签。首次默认观看历史，手动选择后自动保存并在重开工程时恢复。点击收藏或历史条目直接打开播放页，列表保持不变，续播上次观看的集数和已保存进度；已有对应影片的播放页签时仅激活该页签，保留当前进度和播放／暂停状态；旧记录没有秒数时从该集开头播放。播放中约每 5 秒保存一次进度，暂停时补存。数据和浏览状态自动保存。海报优先加载当前可见行并预取下一行，按行短暂等待后显示，单张慢图不会长期阻塞；细节与缓存限制见下方说明。
5. 在“设置默认打开程序…”中关联 `.utv`／`.utvbox` 后，双击工程即可进入本程序的影视页签；程序已运行时交给现有实例处理。也支持拖入、文件打开与最近记录。

CatPaw 接入 Node 服务协议，不执行导航网页中的 JavaScript 来发现链接。CMS 支持返回 JSON 的采集接口，以及多站点 `sites` JSON 中兼容的 CMS 条目；不兼容条目会提示略过，不执行 JAR／DEX、普通 JS Spider 或加密 TVBox 配置，不保证所有站点或播放线路可用。

Node.js 从官方发行包下载并核对 SHA-256，保留许可文件；远程订阅脚本与伴随配置核对各自的 MD5，本地文件在提供旁文件时核对 MD5。组件、脚本缓存和源侧数据存放在独立组件目录，工程文件不包含 Node.js 或脚本本体。缓存损坏时拒绝执行；移动工程或更改输入订阅地址后会使用新的本地缓存目录。关闭或刷新工程时，已打开的播放页签继续持有所需服务，最后一个使用者关闭后结束进程。每部剧按“站点＋剧集 ID”独立保存跳过片头／片尾秒数，数字网格默认显示编号，可切换名称；播放页提供同一剧集页签、上一集／下一集及结束自动连播，时长已知且设置有效时跳过片头片尾，也可用当前时间设置。设置即时生效并自动保存。历史按实际开始播放的时间移到最前，同剧不同站点独立保留；每张历史卡片顶部显示站点，右上角 × 删除该条历史，保留收藏和跳过设置。剧集显示“上次看到第…集”，暂不恢复精确播放秒数。影片搜索同时查询支持搜索的站点，当前站点优先，并发返回结果；左侧可选择全部或按站点筛选，海报顶部显示来源。筛选及滚动不丢失其他站点结果。搜索框聚焦时下方自动展示建议面板：历史搜索及源提供的热搜／热门分类影片均为按文字长度自适应并自动换行的按钮，点击即填入搜索；搜索历史按最近使用排序并保存最多 20 条。无法获取的热门分组隐藏，不额外接入第三方榜单。


**Unity YAML Viewer** 是一个面向 Unity 文本序列化资源的桌面工具。它将 `.prefab`、`.unity`、`.asset` 等 YAML 文件解析为更易理解的层级和 Inspector 视图，帮助你在不打开 Unity 编辑器时检查资源内容。

项目现已支持**属性编辑**：通过 Inspector 控件修改已识别的值，确认保存后写回原文件。类型校验、引用保护和精确片段写回帮助减少手动编辑 YAML 时的缩进、引用或格式损坏问题。

### 已支持

- Vert 同样支持逐步选择标量、向量、输入 / 输出结构体字段及分量。选中值在执行到该步时截取，通过空闲 Varying 传到片元阶段插值显示；原 Vert 后续计算及最终顶点位置继续执行，保留当前平面 / 3D 模型形状。界面标注“Vert 顶点值（插值显示）”，不等同于逐像素重算，也不显示原始顶点数值表。整个输出结构体、多个 / 提前 return、无空闲插值通道或不可解析类型不支持。


- Frag 顺序语句显示为带编号与结果端口的步骤节点；点击可预览该步赋值后的标量 / 向量 / 分量，顶部可切换 A 与最终输出。实际执行原 Shader 该步之前的代码并保留采样、UV、函数调用和时间，不以 CPU 伪造图像。标量为灰度、二维为 RG、三维 / 四维为 RGB；A 灰度独立查看。诊断值使用不透明输出并暂时绕过 Blend，Render State 控件禁用；返回最终输出恢复临时状态覆盖。
- 单步目前限 Frag 直线赋值 / 变量返回（每函数最多 32 条）；未知类型、未初始化声明、分支 / 循环前缀及非标量 / 向量不保证可预览，显示原因。辅助函数快照限可唯一确定的直接阶段调用；尚不支持完整算术节点逆向拆解或节点连线编辑，节点快照不连续实时更新。负数 / 大于 1 的诊断值按当前显示范围裁剪，不自动归一化；标量与四分量结果可查看 A。


- 节点数字输入在回车或切换焦点后提交；鼠标拖动数字 / 滑块时只更新节点显示，释放左键后统一刷新渲染。Property 使用按文件与属性区分的稳定标识，后台加载提示和缩略图变化不打断输入。
- Frag → Render State → Output：独立可拖动渲染状态模块，临时设置 Cull Off / Back、Blend 源 / 目标因子并恢复 Shader 状态；Blend Off 等效于 One / Zero。Lighting、ZWrite、ZTest 展示源码状态，当前不新增固定管线光照或深度渲染，Cull Front 不支持；不写文件。


- 材质节点交互参考 Amplify Shader Editor：数值、颜色、纹理与逐行分量直接在模块内输入，每个 Property 模块可单独重置，不另设节点参数 Inspector；保留低对比网格、深浅主题紧凑节点、类型色条、细连线和橙色选中边框。输出实时画面位于画布中的可拖动预览模块，可从右下角拉伸大小，支持“定位输出”。2D 保留平面与棋盘格 / 纯色背景切换；3D 可选择球体、圆柱体、立方体真实网格，拖动旋转并重置姿态，复用当前材质参数与纹理。完整预览说明集中在菜单。
- 颜色 Property 的 RGB 拾色与逐行 A 输入分开处理；透明度为 0 时仍保留 RGB，查看节点不会改变颜色参数，适用于 Shader 分别使用 RGB / A 的情况。
- 预览面板与 Inspector 随主窗口可用宽度按比例调整，手动拖动分隔线后保持新的比例；窄窗口对两侧保留可用空间。材质节点连线两端水平出线、控制柄随距离与画布缩放变化；Frag 输出端口固定在组框顶部附近，避免源码长度改变出线高度。
- Windows 应用图标包含 16 / 20 / 24 / 32 / 40 / 48 / 64 / 72 / 80 / 96 / 128 / 192 / 256 像素，各档直接使用 assets 中对应尺寸的 PNG，打包时不再缩放或做颜色转换。
- 材质 / Shader 节点预览开启时，可将单张本地 PNG、JPG、JPEG、TGA、BMP 或 WebP 图片拖到可见的 2D 纹理 Property 模块，临时替换纹理并保留 Tiling / Offset，不写回文件。其他落点、多文件拖入仍按普通文件打开；拖放源需提供本地文件路径（Unity 拖放取决于其是否提供该路径）。预览缓存尺寸不支持时跳过缓存继续直接渲染，零像素裁剪区域跳过当前帧。

- Material（`.mat`）和 Shader（`.shader`）使用 Node-based UI（节点式界面）预览，通过统一“预览”按钮展开 / 收起可调宽的独立节点预览面板，遵循自动打开预览设置；Inspector 保留属性 / YAML，Shader 源码单独查看。节点采用 Property 标题、类型色条、端口、贝塞尔连线和网格背景，可拖动标题调整位置；输入直接在节点内编辑，RGBA / XYZW 分量各占一行。Color 声明及可识别的分量 / 颜色运算上下文决定默认颜色视图，float4 / half4 精度不代替语义判断，可手动切换 RGBA / XYZW；可识别的 RGB / A / 单分量访问与赋值显示对应连接，未使用属性不虚构连线。节点输入预览中：材质加载实际输入、Shader 加载 Properties 默认值；可临时调整数值 / 颜色 / 向量、替换 2D 纹理和修改纹理缩放偏移，并重置输入。修改仅保存在当前预览内存中，不写回文件；画布可平移缩放，节点连线表示参数绑定，Vert、Frag 与各辅助函数使用独立 In / 步骤 / Out，步骤可单独拖动，统一分组块按明确成员移动，常见表达式拆为运算节点，不保证完整还原所有 HLSL；已识别的函数调用单独标注。Vertex Input 与 v2f / Varyings 接口分别分组，列出字段、类型和语义；TEXCOORD1/2/3 等插值通道不等同于模型 UV1/2/3，显示声明不代表渲染器已绑定通道。平面预览不包含场景光照、蒙版及自定义顶点流；整数 uniform、非四分量向量 uniform 和镜像纹理采样暂不支持。受限 Built-in 单 CG Pass 使用 GPU 平面 / 预置模型预览；URP / HDRP、多 Pass、复杂宏、无法解析的引用及非 2D 纹理不保证渲染，显示具体原因。`.mat` 需可解析的 Shader GUID 和项目资源索引；缺少材质参数时使用 Shader 默认值，重新载入预览清除临时输入，文件级重载才重读当前文件。

- 独立应用弹窗新开或重新唤醒时恢复主窗口居中位置，并请求显示、取消最小化和前置聚焦；再次点击设置 / 关于入口也会唤醒已有窗口。初始定位完成后仍可手动移动。设置中的预览开关说明限制在右列内换行，长语言文案不覆盖左侧标签。

- 支持 `.m3u8` / `.m3u` 音视频播放列表，默认保存 UTF-8 M3U8；从当前媒体右侧面板按目录全部文件或文件名前缀创建，默认不递归，按自然顺序排列，保存前可预览、排除和排序，名称可修改，同名覆盖需确认。优先保存相对列表位置的路径，跨盘保存绝对路径；M3U 兼容 UTF-8、UTF-16 BOM 及 Windows 当前 ANSI 编码。
- 列表可混合本地媒体与 HTTP / HTTPS、RTP、RTSP 网络频道，读取 `#EXTINF` 参数区之后的显示名称和下一行链接（兼容时长后多一个逗号再写参数的列表，保留分组和台标等属性，不用 tvg-id/tvg-name 替代末尾显示名称）；首次打开含网络条目的列表默认显示名称。“打开 URL”可下载 `.m3u` 列表后打开，不再按纯文本改成 `.txt`。选择频道时复用现有 FFmpeg 播放器，仅连接所选条目；保存和另存为均保留频道名、链接、签名参数、频道属性与文件头参数。网络条目重开或切换从头连接，不恢复上次时间，不提供列表内下载或缓存。列表内允许未知时长的网络流，进度条不填充、不接受拖动，显示已播放时间，“跳过片头片尾”、重置及相关输入/取值按钮均禁用；已保存的跳过设置保留，切换到已知时长媒体后可继续使用。Prev（上一项）按列表顺序返回前一项，第一项时禁用；音频随机模式下点击 Prev 会清空当前随机队列，下一次 Next 重新开始随机选择。
- 每份列表只占一个页签，最近打开只记录列表；当前媒体信息随条目切换，列表播放器和进度独立于普通媒体页签。视频支持紧密编号网格或名称单列，音乐使用名称单列，面板内纵向滚动，滚动条始终靠右内边缘；侧栏仅占媒体画面区域，上方文件信息和底部时间轴保持全宽；标题顶部增加 8 点留白，管理菜单采用随主题着色的 SVG 扳手图标；左侧内容增加 2 点内边距，创建“保存并使用”按钮底部居中、128×36 点。悬浮箭头展开 / 收起、边界拖动调宽，各列表面板最大宽度统一为窗口宽度的三分之一，最小目标宽度 220 点（小窗口随上限收缩）；全屏浮层默认半屏高、垂直居中，上下边缘拖动保持中心并对称改变高度，按列表记住高度。全屏展开列表使用带细主题边框的半透明浮层覆盖画面；背板 45% 不透明度，控件保持清晰，左上 / 左下 30 点圆角、右侧直角贴窗口边缘，拖宽时右缘固定，不挤占视频可用区域或改变视频缩放，底部时间轴保持全宽；鼠标停止活动 1 秒后隐藏全屏箭头与列表，移动后恢复，拖动或输入时保持可见；收起时 SVG 箭头按钮贴媒体区域右边缘、图标居中，不预留列或缩小适应窗口的宽度。窗口和全屏的展开 / 收起箭头仅在媒体画布内鼠标移动时显示，停止 1 秒或移出区域后隐藏，不改变列表状态。前缀创建时可去掉名称前缀，显示名称写入通用 EXTINF 标题，不修改原文件名。
- 列表播放控制栏使用矢量“下一项”按钮替代停止，窗口 / 全屏一致；手动下一项在单曲循环中仍切换到下一条，随机模式使用随机队列，顺序末项暂停。
- 音频列表在当前文件名及大小后显示当前播放模式，收起列表后仍可见；支持顺序（末项暂停）、随机（每轮不重复，持续下一轮）和单曲循环。视频“跳过片头片尾”按每份列表独立设置非负整数秒（单位固定 `s`）；时间输入框为 60×24 点，输入框 / s / 按钮采用 2 点紧凑间距，框后“片头”按钮取当前播放时间，“片尾”按钮取总时长减当前时间，向下取整到秒，未知时长时禁用片尾按钮；复选框后的“重置”将当前列表两项时间同时恢复为 `0`，不改变开关；到总时长减片尾时切到下一集，最后一集暂停并在画面中央显示“已是最后一集”和确定按钮；无效时间或片头片尾覆盖整集时暂停并提示。
- 列表本地记录当前条目、时间和媒体身份，重新打开恢复；手动 / 自动切换从零或片头结束处播放。播放中约每十秒、暂停、切换、关闭和正常退出时保存；目录扫描和定时记录在后台处理。各列表模式、跳过时间和面板偏好独立记忆；清理缓存只删除列表进度，保留列表设置及用户列表文件。列表改名 / 移动不追踪，缺失条目提示并停下，媒体内容修改不使用旧进度。

- “格式支持”和设置中的“文件关联”可进入同一个默认程序弹窗，按分组查询 Windows 当前默认程序。每项“去设置”复制后缀并打开系统默认应用页面，需粘贴搜索并由用户确认；可复制本程序 EXE 路径；启动时在后台更新当前用户下的程序名称、路径、支持后缀与独立文件图标登记，进入系统设置前也会重试，不自动更改默认程序。复合后缀按最后一段处理，共用后缀可能包含不同内容。
- 音视频打开后在媒体信息就绪时自动播放，有记录时从上次位置继续；重复打开已有媒体页签会继续播放，普通页签切换保持暂停行为。关闭页签、切换页签或正常退出时记忆播放位置。记录按路径、大小及修改时间核对，最多 500 项、2 MiB；文件替换、位置无效或已播放完毕时从头开始，网络下载缓存不记录播放位置。
- 设置中的“文件关联”“软件缓存”依次位于“最近打开记录”上方；缓存项以 KB / MB / GB 显示占用并提供文件管理器查看及后台清理，不显示固定说明段落。保留设置、最近文件及页签恢复信息；清除播放记录、可重建项目索引及未使用的网络 / 更新下载。打开中的文件、待安装更新、更新失败备份及未知文件保留，目录链接不跟随；占用或权限错误会提示。下载 / 索引扫描时禁用清理，缓存使用后可重新生成；不清理外部 FFmpeg 或用户资源。

- 音频信息显示采样率、位深、声道和音频流码率；视频的音频信息也显示当前所选音轨码率，切换音轨同步更新（kb/s）；元数据缺失时显示未知，不使用容器总码率替代。波形与底部控制栏保持紧凑间距。
- 音轨菜单读取标题（缺失时读取 handler_name）；常见语言名称与代码按界面语言显示，包含英语、国语、粤语、日语等 18 类语言；未覆盖的标记保留原文，泛中文不推定方言，悬浮查看原始名称和语言标记，便于区分多音轨；不识别实际语音或自动纠正文件标记。

- 工具栏提供可收起的放大镜查找入口，窄窗口自动换行；收起时显示拖入文件提示及格式支持按钮，可打开后缀列表；最近打开支持单项删除及非空时全部清空；删除长名称后框体宽度随列表调整，矢量减号保持右侧对齐。浅色音频电平峰值线使用深灰色配色；悬浮文件页签名称显示完整路径；过长页签名称中间省略，保留末尾两个字符及扩展名。
- 文件菜单的“打开 URL”支持 HTTP / HTTPS 文件直链，后台下载后打开，最大 1 GiB、总超时 5 分钟。返回 HTML/XHTML 网页时先扫描源码中的 HLS 地址（最多读取 3 MB，去重后最多 300 条）；单条直接播放，多条在弹窗下方逐行显示，长地址截断、悬停显示完整地址、右键复制，右侧“打开”按钮播放所选地址并携带来源页 Referer。该扫描不执行网页脚本或监听浏览器请求，不递归外部脚本/iframe，候选地址未预先验证可播放。未发现 HLS，或内置加载无法识别/打开有效文件（含未知类型与 HTTP 请求失败）时，不按站点区分，自动转交 yt-dlp 分析一次，成功后播放首个视频格式及其配套首条音轨，无需先下载或再次点击播放；沿用视频提取中已选择的会话设置。无可用视频、缺少组件或站点访问失败时直接在提取窗口显示相应错误，可调整后重试；不会无限重试或再跳回文件分析。提取已有任务时保留原任务并提示稍后重试；关闭提取窗口取消此次自动播放。普通文件缓存在软件数据目录。最近打开记录原 URL，点击可重新下载打开。网络页签不自动恢复，可在设置中清理未使用的下载缓存。
- 视频直链和具有已知时长的 HLS 点播直接在播放页打开。HLS 支持 HTTP / HTTPS 的 `.m3u8` 及带 `url` 参数的 ZyPlayer 链接，保留签名参数。最近打开可按原链接重开。网络页签不自动恢复。
- 播放页按可用格式显示清晰度和音频选项；同语言的不同编码、码率以及未标注语言的音频均保留可选。播放器只在点击“缓存到本地”后启动后台缓存。缓存时用带线框的“缓存中…51%”文字代替进度条，后接取消按钮且控件组不拆行；处理阶段和取消中显示对应状态。缓存过程中可取消，显示“缓存完毕”后会在原页签切换到本地并隐藏缓存按钮。切换到未缓存的格式会重新显示按钮。分离的画面和音轨分别保存，切换音频时复用同一清晰度的本地画面，缺少的音轨直接在线播放。单路视频和音频无需选择。当前格式已有本地缓存时，播放页显示带下划线的“视频已缓存”链接；分离音频另有“音频已缓存”链接，两个链接放在播放工具栏缩放比例之后，同排显示、空间不足换行。悬停显示完整缓存路径，点击定位所在目录，页面不常驻显示地址。后台缓存完成任务左键定位实际视频缓存文件，右键可返回播放页。缓存被清理后任务显示失效路径；分离视频缓存可能仅含画面，并不等于已合并的成品。
- “打开 URL”和“视频提取”在键盘或右键粘贴时，会将字面的反斜线 u0026 等 Unicode 转义还原一层；保留 %26 等百分号编码、HTML 实体及无效/控制字符转义，不改动手动输入。“文件 → 视频提取”可粘贴网页链接或分享文字。分析后选择格式，点“播放”直接进入同一播放页，优先使用匹配的已下载成品或缓存。蓝色“下载视频”仍由你指定保存路径，按格式输出 MP4、WebM 或 MKV。命中缓存的轨道可直接用于合成，只下载缺失的轨道。视频提取需要 yt-dlp 和 FFmpeg，站点可用格式取决于提取器和访问条件。部分站点格式只能通过下载后播放。暂不支持直播或 DRM。
- 主工具栏设置齿轮左侧的后台任务图标可展开后台任务中心。蓝点表示任务运行中。收到新结果时橙点轻闪两次后常亮，打开面板即清除提醒。同一轮闪烁内的新结果共用一次提醒。面板显示视频缓存、视频提取下载和音视频编辑导出，可取消支持取消的任务，完成后可返回播放页或在资源管理器中定位输出。点击面板外或按 Esc 收起。记录仅在本次运行期间保留。
- Windows 可在“第三方支持 → 网页浏览器HLS嗅探助手”查看安装步骤：点击“安装油猴插件”打开 [Tampermonkey 官网](https://www.tampermonkey.net/) 安装浏览器插件，再点击“安装脚本”打开 [Greasy Fork 脚本页面](https://greasyfork.org/zh-CN/scripts/604041-unityyamlviewer-hls-%E5%97%85%E6%8E%A2%E5%8A%A9%E6%89%8B) 安装；也可使用本地 `scripts/Tampermonkey/UnityYAMLViewer-HLS/UnityYAMLViewer-HLS.user.js`。安装在浏览器完成，软件不检测扩展或脚本安装状态。先正常运行支持该功能的新版软件一次以注册当前用户的 `unityyamlviewer:` 协议，再在 Tampermonkey 中安装脚本。网页面板提供复制地址和“在 UnityYamlViewer 中打开”，浏览器可能要求允许外部应用。已运行时转交当前实例，未运行时启动；仅传媒体地址及来源 Referer，不传 Cookie、不下载/解密视频。登录/DRM/额外请求头、跨域帧/Worker/脚本隔离及长协议地址可能受限。移动程序后重新启动更新注册路径；安装和限制详见脚本同目录 README。
- 网站要求会话时，可开启“使用浏览器会话”并选择浏览器，再重新分析。Windows 登记的浏览器仅作参考。QQ 浏览器等无法直接读取的浏览器可选择只包含目标站点 Cookie 的 Netscape 文本文件。软件使用临时副本，保留原文件。
- YouTube 提取需要 Deno 2.3+ 或 Node.js 22+，可加入 PATH 或放在 yt-dlp 同目录。运行时不会自动安装。遇到“登录验证”时，先在浏览器确认视频可播放，再主动选择“使用浏览器会话”或目标网站的 Cookie 文件并重新分析；安装运行时不能替代登录验证，也不保证解除站点限制。
- RTP／RTSP 地址目前通过播放列表打开，RTP 必须有接收端口；标准 IPv6 地址须放在方括号内，例如 `rtp://[ff15::1234]:5140`、`rtsp://[2001:db8::1]/channel.smil`（仅为格式示例）。组播使用系统默认网络接口，需要线路、路由及防火墙允许对应频道数据；不自动选择网卡或改变网络配置。RTSP 优先尝试 TCP，允许 UDP/组播协商；RTP 使用 UDP 接收。媒体信息读取总超时约 20 秒，超时可重试或切换频道；实际接收和解码取决于 FFmpeg 与源站。需要额外 SDP 描述的动态 RTP 不在本次支持范围。源文件中已经写成省略号的地址不能还原；不要把这些占位地址当作完整频道链接。页签与列表标题还原下载缓存文件名中的一层 URL 编码，实际缓存路径、原始 URL 和签名参数不变；名称列表左对齐。
- 小窗左上角菜单提供置顶开关（默认关闭）及整个窗口的不透明度（20%–100%，默认100%），三个选项修改即时生效并自动保存，下次启动和打开小窗恢复上次选择，设置菜单始终不透明。菜单最后为鼠标穿透开关（Windows、默认关闭，仅开启置顶时可用，未置顶灰色禁用；保留已保存的穿透选择）：开启后只保留左上设置按钮及展开菜单可点击，其余区域穿透；穿透时隐藏标题底条、标题和关闭按钮，只显示左上三横线：单击打开设置，按住拖动移动窗口；全屏暂不穿透。不透明度百分比可拖拽或直接输入。视频可在页签、独立窗口和全屏之间切换，每种模式只显示另外两种模式的入口。点击切入独立窗口后仅自动最小化主窗口一次，之后手动恢复不再干预。小窗首次按视频原始宽高比和屏幕空间设置适中尺寸，之后可自由调整宽高，重绘不会改回。独立窗口仅按原比例适应窗口显示，视频画面随窗口圆角裁切；顶部显示本地文件名、网络视频标题或电视台名称，顶部整行可拖动移动，四边和四角可调整大小。底部播放控件无整块半透明底板；独立窗口仅保留圆角与投影，不显示额外线框；全屏时不显示圆角和投影。全屏与独立窗口控件（含进度条）的底色为 35% 透明，图标和文字保持不透明，X 不绘制独立按钮底框。独立播放时原页签中央显示“已悬浮显示”，不重复渲染视频。鼠标进入小窗移动时显示悬浮控制，停止操作约 1 秒或移出窗口后隐藏；小窗不显示顶部缩放模式。折回箭头继续当前播放并返回对应页签，恢复和聚焦主窗口。右上角 X 仅在非全屏小窗显示，关闭小窗并暂停、保留进度，不唤醒或聚焦主窗口。主窗口已最小化时保持最小化。F11 切换当前窗口全屏；小窗全屏时 Esc 退出全屏，小窗非全屏时 Esc 返回页签。
- 在视频画面右键菜单选择“比例 → 原始 / 16:9 / 4:3”。原始沿用源像素尺寸比例，16:9 / 4:3 只调整显示矩形，不重新解码或改写媒体。先确定显示比例，再叠加“适应窗口 / 原尺寸 / 自由缩放”；更改比例不改变已有缩放模式，自由缩放的倍数与平移保留。工具栏顺序为解码方式、三个缩放选项、比例状态、镜像状态、缩放百分比。窗口与全屏共用选择；同一列表切换频道或网络视频切换格式时保留比例，关闭并重开恢复原始，不写入编辑工程或导出结果。
- 网络播放底部在播放时间右侧显示媒体接收速率；电视／电台列表在页签模式按“网速 → 源 → 独立窗口 → 全屏”排列，例如 `↓ 300 KB/s`、`↓ 1.0 MB/s`，窗口与全屏一致。数字取当前音视频接收进程最近 3 秒读取的编码媒体包大小之和，使用十进制单位（1 MB = 1000 KB），不是解码后的画面/PCM 数据量或标称码率，也不是整机网卡流量；不含协议、分片封装等开销。独立音视频进程可能重复读取同一源，统计会合计这些读取；缓冲、解码消费节奏及暂停都会影响数值，不能单凭低值断定线路故障。开始尚无统计时显示 `— KB/s`，停止读入后约 3 秒降为 `0 KB/s`，切换或重建播放会话重新计数；停止后隐藏。本地文件、已切到本地缓存的播放、媒体探测或下载任务不显示此播放速率。只在内存读取 FFmpeg 包长诊断，不保存诊断日志或媒体包内容。
- 含电视／电台属性的网络 M3U 自动使用频道视图：按 group-title 分组，按原文件顺序排列平铺的可折叠分组条并显示频道数，条宽跟随侧栏、文字居中，不使用树形缩进；默认全部折叠，关闭重开恢复折叠。展开后为固定宽度的台标卡片，上方台标、下方名称，每排数量按侧栏完整可用宽度计算，逐行对齐，不因文字占位而错排。同一个非空 tvg-id 合并为频道；缺少 ID 时按非空 tvg-name、再按末尾名称精确匹配，不做模糊匹配。同名但不同 ID 的频道不会混合；同 ID 跨组时在各所属组都可找到，完全相同的源地址在切换菜单中只列一次。名字仍使用参数后的名称。“更新时间 + 日期”记录单独显示为信息，保存时保留。右下角“源1”展开切换当前频道的源，悬停可查看地址；Prev/Next 切换频道，不在备用源间跳转。正在读取或播放失败时仍可换源。频道视图不显示“编号/名称”或片头片尾设置；编辑时使用原始条目列表逐条管理。
- 台标只在展开且可见时后台加载，支持常见位图格式，失败时保留频道名称；不自动读取 EPG。台标本地缓存位于软件数据目录，可通过设置中的缓存清理删除，之后按需重新获取。每个地址缓存缩略 PNG，7 天后再次加载时尝试更新，网络失败可继续使用旧副本；最多 1024 张、32 MiB，内存最多 256 张，每列表最多 4 个并行加载。单次下载最多 1 MiB、8 秒，超大图片或不支持格式使用占位符；最多尝试该频道的前三个不同台标地址。
- 管理菜单的“另存为”保存 M3U/M3U8 副本，重新计算本地媒体相对路径，并保留全部源、频道属性与文件头（包括 EPG 地址，但不下载节目单）。已存在目标须确认覆盖，等待期间被修改则中止。成功后显示路径，可点“打开列表”；副本不会自动覆盖原列表或清除原列表未保存的编辑。原有“保存列表”仍保存当前文件。
- 同一列表记住最近观看的频道和源，约每 10 秒及暂停、切换、关闭时保存；重开先按频道 ID 与源地址恢复，地址改变时按原源序号回退，已移除的频道或源回退到现有条目。直播重新连接当前内容，不恢复历史时间。URL 下载的列表通过原始地址散列识别，同一 URL 的缓存目录变化不影响新记录；查询参数不同视为不同列表，本地文件移动/改名不自动追踪。另存为副本复制当前选择，之后各文件独立保存；清理播放进度或异常退出可能失去最近的选择。
- 电视台模式下，上/下方向键调音量，左/右切换上一/下一频道，Ctrl+左/右循环切换当前频道的源（单源时无效）；这些切台/切源操作在读取中或报错时仍可用。频道到达首尾不循环，源才循环。一次按下切换一次，长按不连续启动频道；输入文字或菜单打开时不抢方向键。普通文件左右键仍用于快进/快退。切台不重置分组展开与滚动位置，频道列表在加载和出错期间保留。
- 第三方支持的 yt-dlp 项可以手动检查最新稳定版。由软件安装的副本可以在发现新版后直接更新。手动选择或从系统路径检测到的副本沿用原安装方式更新。

- 展开的 Prefab 实例根节点可从 Inspector 标题旁打开源资源页签，场景覆盖不会复制到源资源。基础粒子支持预算内循环预热、缓存重播、Billboard 独立宽高及静态 ConeVolume。

- 二维场景与 Prefab 共用基础粒子实时预览，提供播放、暂停和固定种子重播；View Billboard 使用 Renderer 材质在 GPU 绘制，支持持续发射 / Burst、初始属性、大小 / 颜色 / Z 旋转生命周期变化及部分基础形状。

- 场景与独立 Spine 3.8 / 4.2 预览可按原始网格 / 图集和材质执行受限 GPU Shader；场景入口携带 Renderer 材质与初始皮肤，独立动画更新网格，直接打开 SkeletonDataAsset 使用图集默认材质。

- 场景内有效空 Mesh 正常跳过绘制，不误报资源缺失；与零顶点矛盾的缓冲数据仍提示错误。

- TilemapRenderer 首材质接入受限 GPU Shader 预览，保留各 Tile 的纹理、UV 与颜色；不支持的 Shader 回退普通贴图并提示。

- 场景 / Prefab 静态 2D 与 3D 预览：Sprite、Tilemap、常见 UI、模型及 Spine 静态合成；支持同文件 fileID 引用的未压缩文本三角 Mesh（线拓扑暂不支持）；支持嵌套 Prefab 展开和常见覆盖，按层索引实例引用并共享同源模板（模板 / 展开文本各 512 MiB，每层最多 50 万文档）；展开状态下场景点选嵌套 Prefab 会展开祖先、滚动并高亮对应节点；引用节点属性只读；展开限制详情可一键复制。
- GPU 场景预览首次渲染完成后，鼠标离开画面或程序失去焦点时冻结最后一帧，返回后恢复；冻结画面在窗口缩放时保持比例。
- GPU 场景预览首次渲染完成后，鼠标离开画面或程序失去焦点时冻结最后一帧，返回后恢复；冻结画面在窗口缩放时保持比例。
- 独立骨骼预览自动识别 Spine 3.8 和 4.2：动画、皮肤、多轨播放、速度、时间轴、缩放和平移。
- 将导出的 `girl.skel` 与 `girl.atlas` 放在同一目录，按图集中的路径保留贴图，再打开骨骼文件。也可打开 `.skel.bytes`、`.json` 或 `.json.txt`，图集可用同名的 `.atlas.txt`。若透明边缘发黑或发亮，可切换「预乘 Alpha」检查效果。
- FBX 关键帧优化可在误差阈值内减少恒定／保持值曲线的冗余键，无法安全线性化的跳变保留；只读密集时间轴缓存分组并合并屏幕像素上的重复绘制，原始键与数值保留。
- 在文件菜单最下方打开“Clip批量优化”，可直接拖入多个目录和 .anim／FBX 文件，也可在模型“动作”区点击“批量优化”加入已加载动作。左侧各目录独立成树，不补共同父级，目录排在单独文件前；文件名后后台预读显示关键帧总量和文件大小（KB／MB 等），窄列表可拉宽或横向滚动，悬停可查看完整信息。勾选递归后才处理子目录。当前处理文件自动展开、高亮并定位，手动单选其他文件不改变处理任务。
- 右侧显示当前文件、已完成／总数、失败数、总耗时和持续追加的减键及大小结果；文件名为蓝色，优化前红色、优化后绿色，大小自动使用 KB／MB 等单位。可关闭“跟随最新进度”阅读已有记录。单选文件后下方显示源文件只读时间轴，标题、文件名与动作下拉同行；此处没有模型预览，不显示播放控件，支持手动定位、缩放与关键帧／曲线查看。FBX 可切换 Take／拆分 Clip，本 GUI 内单独或批量原位保存后，相关模型预览的当前动作与时间轴会自动重载，保留动作选择、播放位置和播放／暂停状态；旧优化草稿及左右对比失效，需重新生成。另存不会改动原动作，GUI 外 CLI 保存不自动通知此窗口。后台确认整个文件无可预览关键帧后，列表灰显保留；当前 Clip 为空时显示提示并保留其他动作的切换。默认原位替换，确认后执行；勾选“输出到其他目录”后点 `...` 选择目录，下一行显示地址，未设置时红字提示并禁止开始。另存保留源文件，副本文件名加序号且不覆盖同名文件，副本元文件让 Unity 重新生成 GUID。
- 外部 FBX 动作可匹配骨架外层分组不同的同骨架文件；内部路径须唯一且保持对应，不支持任意重命名或通用骨架重定向。
- 从模型预览进入绘画时继承全部材质槽贴图；手动加载完成后当前槽即时刷新。同一贴图文件的材质槽共用图层、修改状态与撤销，切换不会复制草稿；给一槽换成其他贴图才分开。绘画窗口的 Model 画布与 Image 共用预览背景选择，Model棋盘格亮度与主模型预览一致，棋盘格／自定义颜色只显示在贴图透明区域及模型外，不写入贴图和导出。预览背景调色即时生效，无需取消／确定；关闭调色窗口保留颜色，背景随工程保存。材质槽旁的齿轮设置可切换当前槽的透明／不透明、双面／单面，默认透明双面；单面预览不对被剔除的背面投射笔迹。模式在当前模型会话按槽保留，重新加载模型恢复默认，不作为贴图撤销记录。
- 模型预览与模型绘画可沿横向和纵向连续旋转，经过顶部／底部仍可继续拖动；旋转到倒置方向时保持连续，不自动纠正为正立。平移、缩放和重置视角入口不变，固定 XY 视图仍不旋转。
- FBX / OBJ 模型预览：贴图、颜色、实体 / 线框、网格统计、静态蒙皮与视角操作；单蒙皮 FBX 按名称匹配外部材质并保留多个槽，已识别的 PFCore/PF3D2_Default / PF3D2_Transparent 兼容主色、Alpha 与颜色调整公式。
- 图片通道查看、缩放和平移；常见脚本 / 文本查看、基础语法高亮及工程字体预览。
- 音频 / 视频播放：播放、暂停、停止、进度跳转、音量及空格键控制；音量弹窗仅显示竖直滑条，不显示百分比数字。上/下方向键调音量时居中显示“音量:70%”等百分比，长按期间保持，松键后 0.2 秒消失。视频支持音轨选择、暂停方向键逐帧及自动 / 软解 / 硬解选项。
- 视频适应窗口、原尺寸、自由缩放与全屏播放：F11 切换、Esc 退出，全屏悬浮控件在鼠标静止 1 秒后隐藏。自由缩放支持鼠标锚点缩放、拖动及轻点播放 / 暂停。
- 音频波形、dBFS 电平条及白色峰值拖尾，峰值线以每秒 5 dB 回落；电平为源音频近似峰值。
- 设置安装 / 检测外部 FFmpeg，安装就绪后关闭设置自动刷新当前失败媒体页。
- 页签拖拽排序、启动恢复及最近打开记录（10～50 条，默认 30 条，可在设置中清空）；后台文件加载与资源索引、可配置的预览默认展开及 Hierarchy 展开层级。
- 简中、繁中、英语、日语、韩语、德语、法语与系统 / 浅色 / 深色主题。
- GitHub Releases 在线更新（自动读取 Windows 系统手动代理及代理环境变量；不支持 PAC / 自动代理发现）：自动 / 手动检查（结果显示在设置底部，检查失败提供手动更新链接；有新版本时手动检查与 New 共用更新窗口）、发行说明、下载进度、大小 / SHA-256 / 架构校验，未保存修改保护及备份替换重启。

- Prefab 静态 Sprite 组合预览：按层级 Transform 叠加位置、缩放和旋转，支持源图切片、颜色和翻转；可拖动调整预览宽度、缩放及平移。选中 SpriteRenderer 时同时查看和编辑所属节点的 Transform/RectTransform。
- UI Prefab 预览支持 Image 普通/九宫格及横向/纵向填充、RawImage、Text/TextMeshPro 静态文字；按 RectTransform 锚点、pivot、尺寸及层级变换计算布局，点击选中对应 Graphic，同时查看 RectTransform。UI 根尺寸缺失时可调整参考尺寸。
- UI 预览使用 XY 正交视图；字体优先尝试工程引用，无法加载时回退默认字体，内置 Sprite 使用颜色矩形近似。

- 支持打开或拖放 `.prefab`、`.unity`、`.asset`、`.mat`、`.controller`、`.overrideController`、`.anim`、`.spriteatlas`、`.guiskin`、`.yaml` 和 `.yml`
- 按 `GameObject` / `Transform` 关系重建 Prefab 和场景层级，并列出组件；对象名称中的 Unicode 转义显示为实际文字
- 搜索对象名称、组件、字段值、`fileID` 或 GUID，并高亮匹配项
- 多标签页浏览，并记住上一次打开的文件夹
- 自动保存未关闭的文件标签与当前标签，下次启动恢复；手动关闭的标签和已删除的文件不会恢复
- 复制对象 `fileID` 及资源引用的 GUID
- 自动识别 UTF-8；遇到无效 UTF-8 字节时尝试按 GBK 读取
- 为 `AnimationClip`、`AnimatorController`、`AnimatorOverrideController`、`Material` 和 `SpriteAtlas` 提供结构化导航
- 按路径 / 组件 / 属性查看动画曲线，显示时长、采样率、关键帧，并定位回原始 YAML
- 动画时间轴支持缩放、多选拖动、刻度右键按曲线插值加帧及右键删除；属性 / 曲线双页支持分量配色、切线手柄、切线模式和权重编辑，支持撤销与保存
- Animator Controller 提供只读状态关系图：Layer 切换、默认状态、Entry / Any State / Exit、过渡连线、子状态机、画布拖动缩放和参数默认值；点击状态查看 Motion 引用，点击连线查看过渡条件，支持切回 YAML
- 将规则 YAML 列表显示为表格，并支持冻结表头
- Transform / RectTransform 支持属性与 YAML 切换，可在编辑模式中修改已识别属性
- MonoBehaviour 根据 `m_Script.guid` 在 Unity 工程中定位脚本，按字段声明显示属性（整数、浮点数、布尔值、字符串、颜色、向量和简单枚举），支持编辑已识别字段，并折叠组件公共信息
- 跟随系统、浅色与深色主题

MonoBehaviour 属性视图会在后台扫描 `Assets`、`Packages` 和 `Library/PackageCache` 中的 `.cs.meta`，并将资源 GUID、脚本类型和 Shader 属性索引保存到 `%APPDATA%/UnityYAMLViewer/project_indexes`。下次打开同一项目优先在后台载入上次缓存并立即提供查询，再后台扫描更新；每个项目每次启动自动扫描一次，切换同项目文件复用索引，修改资源后可点击“重新扫描项目索引”（扫描中禁用）。缓存损坏或版本不兼容时重新建立；扫描有异常时不覆盖已有磁盘缓存，更新完成前可能暂时看到旧引用。支持可唯一定位的父类和嵌套类型，以及 `SerializeField`、`FormerlySerializedAs` 等常见声明。该解析器不是 C# 编译器：条件编译区域、泛型或 partial 类、歧义类型及无法读取的脚本不保证识别，未知字段保留原值；已识别的列表和数组通过表格查看与编辑，不支持的复杂结构可展开查看原文。文件脱离 Unity 工程或脚本来自 DLL 时，可能无法确定字段类型。未知类型及原始复杂结构保持只读。

### 属性编辑与设置

- 支持编辑已识别的标量、字符串、布尔值、枚举、向量、颜色、Transform / RectTransform、材质字段、Gradient 关键点和列表 / 数组元素；具体字段须能唯一定位到原文。
- 点击“编辑模式”暂存修改，修改的属性、表格行和层级节点高亮；点击“还原”恢复该属性或整行最近保存的值。
- “放弃编辑”恢复最近保存的值，“保存编辑”写入 UTF-8 文件；两者均退出编辑模式。
- Ctrl+Z 按文件分别撤销。默认保留 200 步，设置范围 50～1000；超过上限淘汰最早记录。保存后退出编辑模式，但保留撤销记录；Ctrl+Z 自动进入编辑模式并恢复之前的值，再次保存才写入磁盘。关闭文件或点击“放弃编辑”清空记录；放弃恢复最近保存的内容。
- 确认输入（Enter 或失去焦点）时验证整数范围、有限浮点数、向量分量和已识别枚举；无效值警告并回退。未知类型、原始 YAML、fileID 引用保持只读。
- 切换标签页保留各文件的暂存修改；处于编辑模式时，关闭标签或退出应用前须先保存或放弃。未保存修改和撤销记录不会跨启动恢复。
- 未确认输入或警告会阻止保存；保存前检查外部改动，通过同目录临时文件替换原文件，写入失败保留原文件。
- 设置、关于、更新、加载进度、编辑确认及颜色 / 渐变面板使用独立系统窗口，新开或重新打开时外框中心与主窗口外框中心对齐，初始尺寸稳定后可手动移出主窗口，内容超出窗口时可滚动；系统文件选择器及 Windows 设置页面由系统管理位置。设置支持主题、语言、预览、Hierarchy 展开层级、视频解码及撤销容量等选项；最后两项固定为“单个文件缓存撤销步骤”和“检查更新”。

### 使用方法

1. 启动应用。
2. 点击“打开”，或将 Unity YAML 文件拖进窗口。
3. 在左侧层级中选择对象或组件，在右侧 Inspector 查看属性或原始 YAML。
4. 用顶部搜索框查找名称、字段值、`fileID` 或 GUID。

### 命令行及 AI 工具打开文件

通过可执行程序传入一个或多个文件路径即可打开；包含空格的路径需要加引号。支持相对路径和中文路径，最后一个文件成为当前标签。

```powershell
& 'C:\Git\UnityYAMLViewer\target\release\unity_yaml_viewer.exe' 'C:\项目\Assets\示例.prefab'
```

Windows 下已有窗口时，请求会交给现有窗口，打开文件并请求将窗口置于前台；已打开的文件直接切换到对应标签。不带路径调用则激活现有窗口。AI 工具可直接调用同一命令。首次使用这项功能前需要编译新版，并关闭旧版窗口。

### 构建与运行

本项目使用 Rust 2024 edition。先安装稳定版 [Rust](https://www.rust-lang.org/tools/install)，然后运行：

```powershell
cargo run --release
```

Windows 构建产物：

```text
target\release\unity_yaml_viewer.exe
```

Windows 构建时直接将 `assets/app_icon_<尺寸>.png` 的各档图标嵌入 EXE，不重新缩放。

### 待支持与当前限制

- 节点画布目前用于源码驱动的展示和临时输入预览；新增 Property、编辑 / 保存连线、生成 Shader 及完整替代 Unity Shader Graph 尚未实现；圆角立方体、自定义预览模型导入与 HDRI / PBR 环境尚未实现。当前 3D 仅提供凸形预置网格的正交预览，原始三角形按视深排序，复杂顶点位移、自交 / 透明相交与完整场景深度仍有限制；不为无光照 Shader 额外伪造光照。组件用途判断只覆盖可识别的直接访问、赋值和部分颜色运算；函数间数据流、复杂宏和子图不保证识别，无法确定时保留通用参数连接或 XYZW。

- 播放列表支持本地媒体、本地 file URI 及 HTTP / HTTPS、RTP、RTSP 网络媒体；每份列表最多 10,000 项、8 MiB。HLS 分片清单本身不能作为频道集合列表读取；FTP 等其他协议、嵌套列表、EPG 节目时刻表及列表请求头/Cookie 配置暂不支持。无效或不支持的网络条目仍保留在列表中并以错误颜色和悬停提示标明，选择时单独报错，不阻止其他条目加载；保存不会静默丢弃这些原始地址。网络频道是否可播放取决于源站和 FFmpeg，不保证持续可用，也不支持直播回看。相对本地路径依赖列表与媒体的相对位置；随机顺序不跨程序重启保存，崩溃 / 强制退出不保证最后几秒本地播放进度。

- 粒子为有限 CPU 模拟与 GPU 绘制：UI Canvas / 3D、Mesh / Stretch Renderer、Custom Vertex Streams、纹理动画、碰撞、子发射器、轨迹、复杂力场 / Shape、超预算预热和发射器动画未还原；不支持的启用模块会提示。最多 128 系统、每系统 4096 粒子、每帧 65536 可见粒子；曲线积分、随机分布和重力为预览近似，不保证与 Unity 一致，尚无逐粒子拾取。

- Spine 特殊混合 / 双色染色、缺少材质映射或不支持的 Shader 回退普通显示；仅略过明确的 ShadowCaster Pass，其他多颜色 Pass、条件变体、阴影 / 遮罩和昼夜脚本未还原。原始骨骼文件须能通过同目录资源索引定位配套 SkeletonDataAsset 才能取得材质上下文；UI Spine 与 3D 模式仍未接入本路径。

- 静态模型使用最近表面烘焙，完整多 Pass、剔除、场景深度状态及透明表面叠加尚未还原；其他自定义 Shader 保持近似显示。

- GameObject 属性视图显示名称、Active、Layer、Tag，保留 YAML 切换；编辑模式可修改本地节点 Active，名称 / Layer / Tag 和展开的 Prefab / FBX 节点暂只读。父节点失活不批量改写子节点 Active。

- 嵌套 FBX Model Prefab 可展开已验证的单网格节点模型，沿场景 fileID / stripped 引用应用父节点、变换、名称、排序和材质槽覆盖；单一未蒙皮网格可将原始三角形、UV0、颜色与法线传入受限的 GPU Shader 路径。多节点、缺少唯一源映射、蒙皮暂不支持，完整导入器与切线还原仍有限制。

- 纯 2D 场景提供有限 Built-in 单 Pass Sprite / 网格 Shader GPU 路径，运行时读取Assets、Packages 和 Library/PackageCache 内引用源码及相对 / 项目路径 Include（解析后的真实路径须位于这些资源目录；Packages 虚拟引用可匹配缓存包，同名多版本无法唯一确定时报错），绑定多纹理、标量、颜色 / 向量、世界矩阵与时间；Blend Off 或未声明时采用 One/Zero 不透明默认值，支持材质参数及 Shader 属性默认值；支持不依赖实例化条件分支的 multi_compile_instancing Shader 按独立绘制执行及 rsqrt，主纹理 TexelSize 按实际绑定纹理提供，片元 clip 保留负分量丢弃语义；TEXCOORD1/2 的标量及 2～4 分量顶点输入暂填零，未还原粒子自定义顶点流；兼容简单外层 Include Guard、2×2 / 3×3 矩阵类型及函数内 uniform 局部副本修改，Cull / ZWrite / ZTest 参数解析后仍限于当前支持组合（Cull Off/Back、ZWrite Off，完整深度未支持；Stencil 遮罩忽略并提示，其他兼容条件满足时继续执行 Shader）；场景纹理总预算为 2 GiB（CPU 缓存与 GPU 源纹理分别计量，并非进程总内存上限）。预览无雾；未使用的标量声明不要求赋值，未知已引用标量默认 1 并提示，无法读取 Unity 脚本运行时 Global 值。昼夜全局颜色默认白色（RGBA 均为 1）；支持含 UTF-8 BOM 的 Shader Include。预览左上角悬浮显示提交绘制帧率 FPS，滚轮以鼠标位置为中心缩放。不支持的 Shader 报告诊断并回退普通贴图或烘焙图。CG 到 GLSL 仅支持部分语法与 Unity 函数，不保证与 Unity 完全一致；混合 UI 场景、URP / LWRP、ShaderGraph、完整光照、完整粒子模拟及场景整体动画暂不支持此路径。
- Spine 4.1 / 4.2、完整 SkeletonGraphic 缩放与特殊混合、Unity Mask / RectMask2D 裁剪。
- 完整 UI 动态布局、平铺 / 径向填充、复杂嵌套 Prefab 数组覆盖及 AtlasCache 打包图预览。
- 场景内 Unity 文本 Mesh.asset 支持未压缩、单 stream 的 Float32 / UNorm8 通道、UV0、法线、切线、颜色、16 / 32 位三角形索引及 fileID 选择；静态合成按子网格使用材质，GPU 自定义 Shader 按材质槽匹配子网格，多余材质按顺序叠加最后一个子网格（最多 64 槽）；不可用材质槽跳过并提示，材质少于子网格时未匹配部分不绘制；CPU 回退与 3D 预览尚未补齐多余材质叠加。二进制 / 压缩 / 外部分流 Mesh、多 stream、UV1 及更高 UV、FBX 子网格 fileID 精确选择、Blend Shape 与 3D 点选联动仍有限制或未支持。
- 字幕渲染、HDR 输出与精确声卡时钟同步；音视频格式和硬解能力依赖外部 FFmpeg 与设备。
- 非整数倍率缩放仍有插值，高 DPI 下 100% 沿用逻辑尺寸；大文件完整读入内存，尚未采用磁盘分页。

### 支持范围与限制

- 工具仅面向 Unity 的**文本序列化** YAML 资源，无法读取二进制序列化资源。
- 解析逻辑针对常见 Unity YAML 结构；不保证覆盖全部 Unity 版本、内置类型或自定义序列化格式。
- 默认只读；通过“编辑模式”修改已识别属性。带 fileID 的引用保持锁定，点击会提示风险。

### 技术栈

- [Rust](https://www.rust-lang.org/)
- [eframe / egui](https://github.com/emilk/egui)
- [rfd](https://github.com/PolyMeilex/rfd)
- [regex](https://github.com/rust-lang/regex)
- [encoding_rs](https://github.com/hsivonen/encoding_rs)

### 贡献

欢迎提交 Issue 或 Pull Request。提交前请确认：

```powershell
cargo check
```

---

## English

### Film projects (.utv, legacy .utvbox supported)

New projects default to `.utv`. Existing `.utvbox` projects still open and save at their original paths without automatic renaming. Both extensions use the same project format; legacy files can also be renamed to `.utv` manually.

1. Choose “File → New TvBox” and save a `.utv` file. It opens in its own film tab. Creation refuses to overwrite an existing file.
2. Add sources by type under Settings. CatPaw JS accepts a URL or local entry script; CMS / JSON accepts a single JSON CMS API, a multi-site JSON URL containing sites, or a local JSON file. Give each source a name and toggle it on or off. Changes save automatically without Apply. CatPaw requires Node.js 22+; CMS-only use does not require Node.js.
3. Enabled sources merge into one site list for browsing and cross-site search. Filter sites and toggle them under Settings → Manage sites. Select a category, film, playback line and episode. CatPaw source cards retain a web configuration link for account and advanced provider settings; basic enable switches are native.
4. Favorites and watch history share the Guoke section, with Watch history (count) followed by Favorites (count). History is the initial default; manual choices save automatically and survive reopening the project. Clicking a favorite or history entry opens playback directly while retaining the list, resuming the watched episode and saved position. If a matching film tab is already open, it is only activated, preserving its position and playing/paused state; older records without a position start at the episode beginning. Progress saves about every five seconds during playback and when paused. Data and browse state save automatically. Posters prioritize visible rows and prefetch the next row; a short row-level wait groups their reveal without letting one slow image block the list indefinitely. See the limits below.
5. Associate `.utv` and `.utvbox` through “Set default apps…” to open film tabs by double-clicking a project. An existing app instance handles subsequent opens. Drag-and-drop, Open and recent files also work.

CatPaw uses its Node service protocol without executing navigation-page JavaScript to discover links. CMS supports JSON collection APIs and compatible CMS entries in a multi-site sites JSON document. Unsupported entries are reported and skipped. JAR/DEX, ordinary JS spiders and encrypted TVBox configs are not supported; availability of every site or playback line is not guaranteed.

Node.js is downloaded from its official distribution with SHA-256 verification and its license retained. Remote subscription scripts and companion configs each undergo MD5 verification; local files verify optional MD5 sidecars when present. Runtime components, source data and caches live in the separate component directory; the project does not embed them. Corrupt caches are rejected. Moving the project or changing its input subscription uses a new cache directory. Playback tabs retain their service when the project closes or refreshes; the process ends after the final owner closes. Each series stores separate intro/outro skip times under its site and series ID. Episode grids default to numbers with a name option. A single series tab supports previous/next episodes and automatic advance; known durations and valid skip times are required to skip intros/outros, with current-time shortcuts. Settings apply and save immediately. History moves a film to the front when playback actually starts, keeps different sites separate, and shows a site badge, last watched episode and a close button that removes only the history entry. Favorites and skip settings remain. Exact playback-time resume is not implemented. Film searches query supported sites concurrently, prioritizing the current site. The result view provides all-sites/site filtering on the left and source badges on posters, retaining other site results. Focusing the search box opens a suggestion panel with naturally sized, wrapping text buttons for the 20 most recently used queries and available source-provided hot words or popular categories. Click a suggestion to search immediately. Unavailable groups stay hidden; no third-party chart service is added.


**Unity YAML Viewer** is a desktop tool for Unity text-serialized assets. It parses YAML files such as `.prefab`, `.unity`, and `.asset` into a more approachable hierarchy and Inspector view, making it easier to inspect assets without opening the Unity Editor.

The project now supports **property editing**: change recognized values through Inspector controls and save them back to the original file. Type validation, reference protection, and targeted text updates help reduce indentation, reference, and formatting errors from manual YAML editing.

### Supported features

- Vert steps also inspect scalar/vector values, input/output struct fields and components. Values captured at the selected statement pass through a free varying and appear interpolated across the surface. The remaining original Vert code and final position still run, preserving the plane / 3D geometry. The output is labeled as interpolated vertex values, not per-pixel recomputation or a raw vertex-value table. Whole-struct results, multiple / early returns, unavailable varying channels and unresolved types are unsupported.


- Frag statements become numbered step nodes with result ports. Select a step to preview its assigned scalar, vector or component; switch to A or final output from the toolbar. The original shader prefix runs with its sampling, UV operations, calls and time. Scalars use grayscale, 2D uses RG, 3D/4D uses RGB and A is separate grayscale. Diagnostic values render opaque and bypass Blend with Render State controls disabled; final output restores temporary state overrides.
- Step inspection currently supports straight-line Frag assignments / variable returns, up to 32 statements per function. Unknown types, uninitialized declarations, branching / loop prefixes and non-scalar/vector values report limitations. Complete arithmetic-node reconstruction, connection editing remain unsupported. Values outside 0–1 clip to the display range without automatic normalization; A inspection requires scalar or four-component results.


- Node numeric text commits on Enter or focus loss. Dragging numbers / sliders updates their displayed values, then refreshes rendering on left-button release. File- and property-specific widget identities keep background status and thumbnail changes from interrupting editing.
- Frag → Render State → Output: a draggable module temporarily overrides Cull Off / Back and source / destination Blend factors, with a reset to Shader state. Blend Off equals One / Zero. Lighting, ZWrite and ZTest display source states; fixed-function lighting, full depth rendering and Cull Front are unsupported. No files are written.


- Material-node interactions follow the requested Amplify Shader Editor reference: edit numbers, colors, textures and individual components inside each module, with a reset action on every Property node and no separate node-parameter Inspector. The graph retains a subtle grid, compact themed nodes, type accents, thin connections and orange selection outlines. The live output is inside a draggable graph module with a bottom-right resize grip and a Locate output action. 2D shows the plane with checkerboard or solid background; 3D offers real sphere, cylinder and cube meshes, drag rotation and rotation reset, reusing the current material values and textures. Detailed preview notes are available from a menu.
- Color Properties edit RGB and the separate A row independently. Zero alpha retains RGB, and displaying a node does not alter its color parameters, including when a shader uses RGB and alpha separately.
- Preview panels and the Inspector share available window width proportionally, preserving a new split after dragging the divider and reserving space for both panes in narrow windows. Material-node wires use horizontal endpoint tangents with handles based on distance and graph zoom. The Frag output port stays near the top of its group so source length does not change its connection height.
- Windows application icons include 16 / 20 / 24 / 32 / 40 / 48 / 64 / 72 / 80 / 96 / 128 / 192 / 256 px. Each size uses its matching PNG in assets directly, without resizing or color conversion during packaging.
- With material / shader node preview open, drop one local PNG, JPG, JPEG, TGA, BMP or WebP image onto a visible 2D texture Property module to replace its preview texture, retaining Tiling / Offset without writing files. Other targets and multiple-file drops open files normally. The source must supply a local file path; Unity drag support depends on it providing that path. Unsupported snapshot dimensions bypass the cache and keep direct rendering; zero-pixel clipped regions skip the current frame.

- Materials (`.mat`) and shaders (`.shader`) have a node-based UI preview and use the shared Preview button to expand or collapse a separate resizable node panel, following the automatic-preview setting. The Inspector keeps material properties/YAML, and shader source remains available separately. Property nodes have type accents, ports, curved connections and a graph grid; drag headers to reposition nodes. Edit inputs directly inside nodes, with each RGBA / XYZW component on its own row. Color metadata and identifiable component/color usage determine the default presentation, independently of float4/half4 precision; RGBA/XYZW presentation can be switched. Recognizable RGB/alpha/component accesses and assignments have corresponding connections; unused properties remain unconnected. Materials load their saved inputs; shaders load Properties defaults. Temporarily adjust numbers, colors and vectors, replace 2D textures, edit texture tiling/offset, or reset inputs without writing files. The canvas pans and zooms; connections represent input bindings, with separate Vert, Frag and helper boundary interfaces and operations and resizable explicit-membership blocks. Frag statements use selectable step nodes for intermediate-value previews; Vert also supports step nodes; helpers also use boundary ports and internal operations. Common arithmetic expressions use operation nodes; complete HLSL reconstruction is unsupported, and identifiable calls are labeled separately. Vertex Input and v2f / Varyings interfaces list their fields, types and semantics independently. TEXCOORD1/2/3 interpolators need not be mesh UV1/2/3, and showing a declaration does not imply renderer support. Scene lighting, masks and custom vertex streams are excluded; integer uniforms, vector uniforms other than four components, and mirrored texture sampling are unsupported. A limited Built-in single-CG-pass subset has GPU plane and preset-model previews. URP/HDRP, multiple passes, complex macros, unresolved references and non-2D textures may prevent rendering; the reason is shown. Materials require a resolvable shader GUID and project resource index. Missing material values use shader defaults; reinitializing the preview clears temporary overrides, while file-level reload rereads the current file.

- Native app dialogs center on the main window when opened or reactivated and request visibility, restoration and focus. Clicking Settings/About again reactivates the existing dialog. Manual movement remains available after placement settles. Long preview-toggle text wraps inside the right Settings column without covering the left label.

- `.m3u8` / `.m3u` audio/video playlists, saved as UTF-8 M3U8 by default. Create from all matching media in a folder or a filename prefix in the current media's side panel, without recursion and with natural sorting. Preview, exclude and reorder entries before saving; edit the name and confirm overwrites. Paths are relative to the playlist where possible, absolute across drives. M3U accepts UTF-8, UTF-16 BOM and the current Windows ANSI encoding.
- Playlists can mix local media and HTTP / HTTPS, RTP and RTSP channels, using the display name after the `#EXTINF` parameter block and the URL on the following line. This also handles lists with an extra comma between duration and attributes; group, logo and other attributes are retained, while tvg-id/tvg-name do not replace the trailing display name. New online lists default to names. Open URL downloads `.m3u` lists without changing them to `.txt`. Selecting a channel reuses the FFmpeg player and connects only to that entry; Save and Save As preserve titles, URLs, signing parameters, channel attributes and header parameters. Network entries reconnect from the beginning without resuming a saved time, and have no playlist download/cache controls. Network streams of unknown duration are allowed within playlists: the progress bar has no fill or seeking, elapsed time is shown, and all intro/outro controls are disabled. Saved skip settings remain available for media with a known duration. Previous selects the preceding entry in list order and is disabled on the first item; in audio shuffle mode it clears the current shuffle queue, so Next starts a new random selection.
- A playlist occupies one tab and is the only item added to recent history. Its current media information changes with selection; its player and progress are independent of ordinary media tabs. Video uses a compact number grid or a single name column; audio uses a name column, with vertical scrolling and a scrollbar fixed to the inner right edge. The windowed playlist occupies only the media canvas; metadata and transport timeline retain full width. The header has 8 points of top padding and a theme-tinted SVG wrench for its management menu. Content has 2 points of left padding, and the 128×36 Save and use button is centered at the bottom. A floating arrow toggles the resizable sidebar. All playlist panels are capped at one third of the window width, with a target minimum of 220 points (reduced for small windows). The fullscreen overlay defaults to half the screen height, stays vertically centered and resizes symmetrically from its top or bottom edge; height is remembered per playlist. In fullscreen, the playlist overlays the video with a 45%-opaque backplate and clear controls, a thin theme border, 30-point left corners and square right corners pinned to the window edge during resize, preserving the video area, scaling and full-width transport; fullscreen arrows and the playlist hide after one second of inactivity and return on activity, remaining visible during dragging or text input; when collapsed, a centered SVG arrow floats at the right edge of the media region without reserving a column or reducing fit-to-window width. In windowed and fullscreen modes, expand/collapse arrows appear only on mouse movement within the media canvas, hiding after one second or when the pointer leaves without changing playlist state. Prefix matching can strip that prefix from display titles, exported as standard EXTINF titles without renaming media files.
- Playlist transport replaces Stop with a vector Next button in windowed and fullscreen modes. Manual Next advances even in repeat-one mode, uses the shuffle queue in shuffle mode, and pauses at the end of a sequential list.
- Audio playlists show the current playback mode after the filename and size even when collapsed; they support sequential playback (pause at the end), shuffle (no repeats within each round, continuing into new rounds) and repeat one. Skip intro and outro stores times separately for each playlist as nonnegative integer seconds with the fixed unit `s`. Time inputs use 60×24 points with 2-point spacing between the input, s and button. The Intro button uses the current position; Outro uses total duration minus current position, rounded down to seconds. Outro is disabled when duration is unknown; Reset next to the checkbox sets both times to `0` for the current playlist without changing the checkbox; reaching duration minus outro advances to the next episode. The last episode pauses with a centered message and OK button. Invalid times or skips covering the entire episode pause with a warning.
- Local playlist state remembers the current entry, time and media identity for resume. Manual or automatic entry changes start at zero or after the intro. Background records save roughly every ten seconds during playback and on pause, switching, close and normal exit. Folder scans run in the background. Modes, skips and sidebar preferences are independent per playlist; cache cleanup removes playlist progress while keeping settings and user playlist documents. Playlist moves/renames are not tracked; missing entries pause with an error and changed media does not reuse stale progress.

- Supported formats and Settings → File associations open the same default-app dialog, with grouped Windows association queries. Go to settings copies an extension and opens Default apps; paste it into search and confirm the choice in Windows. The EXE path can also be copied. On startup, the app updates its name, path, supported extensions and separate file icon registration for the current user in the background, and retries before opening Settings; default choices are not changed automatically. Compound suffixes use the final extension; shared extensions may contain different content.
- Audio/video plays automatically once metadata is ready, resuming the last saved position. Opening an existing media tab resumes playback; ordinary tab switching keeps it paused. Positions are saved when closing or switching tabs and on normal exit. Records are checked against the path, file size and modification time, with limits of 500 entries and 2 MiB. Replaced files, invalid positions and completed playback restart at zero; downloaded network-cache files have no playback records.
- File associations and App cache appear above Recent file history in Settings. The cache section shows usage in KB / MB / GB, opens its folders and cleans disposable files in the background, without permanent explanation paragraphs. Settings, recent files and tab restore data stay; playback records, rebuildable project indexes and unused network/update downloads are removed. Open files, pending updates, failed-update backups and unknown files stay; directory links are not followed and access errors are reported. Cleanup is disabled during downloads/index scans, and caches may regenerate during use. External FFmpeg installations and user assets are excluded.

- Audio information shows sample rate, bit depth, channels and audio-stream bitrate (kb/s); missing bitrate is shown as unknown rather than replaced with container bitrate. Video audio information also shows the selected track bitrate and updates on track changes. The waveform sits close to the transport bar.
- Audio track menus read metadata titles (falling back to handler_name), localize 18 common language categories including English, Mandarin, Cantonese and Japanese (unknown tags remain unchanged; generic Chinese tags do not imply a dialect), and show original names and language tags on hover; no speech identification or automatic metadata correction.

- A collapsible magnifying-glass search control moves to a second row in narrow windows; when collapsed, a drag-and-drop hint and Supported formats button open an extension list; recent files can be removed individually or cleared when nonempty; deleting a long name also updates the menu width, keeping vector minus buttons aligned at the right. Audio peak lines use dark gray in light mode; hovering over a file tab name shows its full path. Long tab names use middle ellipsis, retaining the last two stem characters and extension.
- Open URL in the File menu opens direct HTTP / HTTPS file URLs after a background download (up to 1 GiB, 5-minute total timeout). Regular downloads use the app data directory. Recent Files stores the original URL so it can be opened again. Network tabs are excluded from session restore. Clear unused downloads in Settings.
- Open URL also plays HLS on-demand streams with a known duration. Paste a direct HTTP / HTTPS `.m3u8` link or a ZyPlayer web link with a `url` parameter. The app preserves signing parameters. The tab uses the link’s `name`, an embedded title recognized by FFmpeg, or the source filename, in that order. Unencrypted TS streams prefetch segments in the background, including while paused. The light green line shows the end of the furthest cached segment. There may be gaps before that point. Playback uses the original URL until all segments are cached. It switches to local segments the next time you start, resume, or seek. Recent Files retains the stream URL and its signing parameters. Network tabs are excluded from session restore. Live streams, general web-page parsing, login, and HLS editing are unsupported.
- Select “Download MP4” in the HLS playback tab and choose the destination and filename. The app reuses playback segments and waits for missing segments before merging. It retries each missing segment up to 20 times and reports an incomplete download if one remains unavailable. The playback cache is cleared after the tab closes. A completion dialog shows where the file was saved. Downloads can be cancelled and existing files are preserved. The first video and audio tracks, when present, must be compatible with MP4.
- In File → Video extraction, paste a web link or share text. Analyze it, then choose a video format and a separate audio track when available. Download preserves MP4 or WebM for matching tracks and uses MKV for other combinations. Play prepares a cached file before opening it in a playback tab. Install yt-dlp and FFmpeg in Third-party Support or select their paths manually. The extractor handles a single video and takes the first item from multi-video links. Available formats depend on the site's extractor and access conditions. Live streams and DRM are unsupported.
- When a site requires a session, enable “Use browser session”, choose a browser, and analyze again. The Windows browser list shows registered browsers for reference. For a browser yt-dlp cannot read directly, such as QQ Browser, select a Netscape-format text file containing only the target site's cookies. The app uses a temporary copy and preserves the original.
- YouTube extraction requires Deno 2.3+ or Node.js 22+, available in PATH or beside yt-dlp. Runtimes are not installed automatically. When sign-in verification is required, first confirm the video plays in your browser, then explicitly select “Use browser session” or a cookie file for the target site and analyze again. Installing a runtime does not replace sign-in verification or guarantee access.
- Open RTP/RTSP addresses through playlists; RTP requires an explicit reception port. Put IPv6 literals in brackets, for example `rtp://[ff15::1234]:5140` or `rtsp://[2001:db8::1]/channel.smil` (format examples only). Multicast uses the default system interface and needs the network, routing and firewall to carry the stream; the app does not select an interface or alter network settings. RTSP prefers TCP while allowing UDP/multicast negotiation; RTP receives via UDP. Media probing has a total timeout of about 20 seconds; retry or choose another channel if it fails. Reception and decoding depend on FFmpeg and the source. Dynamic RTP requiring a separate SDP description is outside this change. URLs already abbreviated with ellipses in the source cannot be reconstructed. Tab and playlist titles decode one layer of URL encoding in cached filenames without changing cache paths, source URLs or signatures; name rows are left aligned.
- Right-click the video and choose Ratio → Original / 16:9 / 4:3. Original keeps the source pixel-dimension ratio; the overrides change only the display rectangle without re-decoding or modifying media. The display ratio is applied before Fit to window / Native size / Free zoom; changing it retains the current scaling mode, free-zoom factor and pan. Toolbar order is decoder, the three scaling options, ratio status, mirror status and zoom percentage. Windowed and fullscreen views share the selection, which survives channel or network-format changes in the current session. Closing and reopening resets it to Original; it is not written into editing projects or exports.
- Network playback shows media receive rate to the right of playback time; TV/radio lists use the order receive rate → source → fullscreen, for example `↓ 300 KB/s` or `↓ 1.0 MB/s`, in windowed and fullscreen views. It sums encoded input packet sizes read by the current audio/video receivers over the last 3 seconds, using decimal units (1 MB = 1000 KB). It is not decoded frame/PCM output, declared bitrate or total interface traffic, and excludes protocol and segment-container overhead. Separate receivers may read the same source twice, and those reads are summed. Buffering, decoder consumption and pause affect the number, so a low value alone does not prove a network fault. It starts at `— KB/s`, reaches `0 KB/s` about 3 seconds after reads stop, resets for each new playback session and hides when stopped. Local files, playback switched to local cache, probes and download tasks do not use this indicator. FFmpeg packet-length diagnostics are consumed in memory without saving diagnostic logs or packet payloads.
- Network M3U lists with TV/radio attributes automatically use channel view. Flat collapsible group-title bars follow file order and show channel counts, with centered text and full sidebar width, without tree indentation; all groups start collapsed and reset on closing and reopening. Expanded groups show fixed-width logo cards with names below, using the full sidebar width to calculate aligned rows as the width changes. Equal nonempty tvg-id values merge; without an ID, exact tvg-name and then trailing names are used, without fuzzy matching. Different IDs remain separate even if names match. Channels can belong to several groups; identical source URLs appear once in the source menu. Trailing names remain display names. Dated “更新时间” rows are shown as information and retained on save. The bottom-right Source menu changes sources within a channel and shows URLs on hover. Previous/Next change channels, not backup sources; source switching remains available during probing or errors. Channel view hides number/name and intro/outro controls; editing uses original entries.
- Logos load in the background only when visible in expanded groups. Common bitmap formats are supported; failures retain channel names and EPG is not fetched. Local cache is included in Settings cache cleanup and rebuilt on demand. Each URL stores a thumbnail PNG; after 7 days, a new load attempts refresh, retaining stale content if the network fails. Limits are 1024 files/32 MiB on disk, 256 images in memory and 4 simultaneous loads per list; each download is limited to 1 MiB and 8 seconds. Unsupported or oversized images use a placeholder; at most three distinct logo URLs are tried per channel.
- Save As writes an M3U/M3U8 copy, recalculates relative local paths and preserves all sources, attributes and the header, including EPG addresses without fetching schedules. Existing targets require overwrite confirmation; external changes while awaiting confirmation abort the save. The saved path has an Open list action. Saving a copy does not overwrite the original automatically or clear its unsaved edits. Save list still writes the current file.
- Each list remembers the last channel and source, saving about every ten seconds and on pause, switching and close. Reopening first matches channel ID and source URL, then falls back to the saved source number if URLs changed; missing channels/sources fall back to an existing entry. Live streams reconnect to current content without restoring an old time. Downloaded lists use a hash of the original URL, so new cache directories retain new selection records. Distinct query parameters create distinct list identities; local file moves/renames are not tracked. Save As copies the current selection, then the files save independently. Clearing playback progress or abnormal exits may lose recent selections.
- In TV mode, Up/Down controls volume, Left/Right selects the previous/next channel, and Ctrl+Left/Right cycles the current channel's sources (no action with one source). Channel/source switching also works during loading or errors. Channels do not wrap at the ends; sources do. Each press switches once without launching repeated channel requests when held. Text input and open menus retain their arrow keys. Ordinary files still use Left/Right for seeking. Channel changes preserve group expansion and scroll position, and the sidebar remains available while loading or after errors.
- The yt-dlp section in Third-party Support checks the latest stable release on request. You can apply updates to copies installed by the app. Update copies found on the system path or selected manually through their original installation method.

- Expanded Prefab roots can open source assets in separate tabs from the Inspector title; scene overrides are not copied. Basic particles support bounded looping prewarm, cached replay, independent billboard width / height and static ConeVolume emission.

- 2D scenes and Prefabs share basic real-time particle previews with play, pause and repeatable seeded replay. View billboards use Renderer materials on the GPU, with continuous emission / bursts, initial properties, size / color / Z rotation over lifetime and selected basic shapes.

- Scene and standalone Spine 3.8 and 4.2 previews can execute limited GPU shaders using original meshes, atlas pages and materials. Scene navigation carries Renderer materials and the initial skin; standalone animation updates geometry, while directly opening a SkeletonDataAsset uses atlas materials.

- Valid empty scene-local Meshes are skipped without missing-resource warnings; buffers inconsistent with zero vertices still report errors.

- TilemapRenderer uses its first material in the limited GPU Shader preview, preserving each Tile texture, UV and color; unsupported shaders fall back to plain textures with diagnostics.

- Static 2D / 3D scene and Prefab previews with Sprites, Tilemaps, common UI, models and Spine poses; support uncompressed text triangle Meshes referenced by local fileID (line topology is unsupported); nested Prefab expansion and common overrides, with per-level reference indexing and shared source templates (512 MiB each for templates and expanded text, up to 500,000 documents per level); picking a nested Prefab in the scene while expansion is enabled reveals, scrolls to and highlights its Hierarchy node; referenced nodes are read-only; expansion diagnostics can be copied with one click.
- GPU scene previews complete their first render, then freeze when the pointer leaves the canvas or the app loses focus; returning resumes updates. Frozen images retain their aspect ratio on resize.
- Standalone previews automatically detect Spine 3.8 and 4.2 and support animation, skins, multiple tracks, playback speed, timeline, zoom and pan.
- Place the exported `girl.skel` next to `girl.atlas`, keep textures at the paths specified in the atlas, then open the skeleton. You can also open `.skel.bytes`, `.json` or `.json.txt` files and use a matching `.atlas.txt` file. If transparent edges look dark or bright, try toggling premultiplied alpha.
- FBX key optimization reduces redundant constant/hold keys within the tolerance while retaining discontinuities that cannot be safely linearized. Dense read-only timelines cache groups and merge duplicate marker drawing within a screen pixel, preserving source keys and values.
- Open **Batch Clip optimization** at the bottom of the File menu, drag in multiple directories and .anim/FBX files, or add loaded actions through **Batch optimization** in the model Actions area. Each chosen directory is an independent tree root, without inferred common ancestors; directories precede standalone files. Keyframe totals and file sizes (KB/MB and other appropriate units) are read in the background and shown after filenames. Widen the pane, scroll horizontally or hover to read the full details. Enable recursive scanning to process subdirectories. The current file is expanded, highlighted and located automatically; manually selecting another file does not change the job.
- The right pane shows the current file, completed/total and failed counts, elapsed time, and appends keyframe/size results as files finish. Filenames are blue, before values red and after values green; sizes use KB/MB and other suitable units. Disable **Follow latest progress** to read earlier entries. Selecting a file opens its source read-only timeline below, with its title, filename and Clip selector on one row. This panel has no model preview or playback controls; it supports manual positioning, zooming and keyframe/curve inspection. It supports FBX Take/split-Clip selection and automatic reload after in-place GUI saves, including single and batch optimization. The model preview retains its selected action, time and playing/paused state; obsolete drafts and comparisons are invalidated. Export leaves source actions unchanged, and saves in a separate CLI process do not notify this window. Files confirmed to have no previewable keys are dimmed but retained; an empty Clip shows a message and keeps other Clip choices available. In-place replacement is the default and requires confirmation. Check **Export to another directory**, click `...`, and read the chosen path on the next line; an unset path shows a red warning and disables Start. Export preserves sources, prefixes output names with processing order, never overwrites existing files and allows Unity to regenerate copied metadata GUIDs.
- External FBX animations can match the same skeleton under different outer containers. Internal paths must remain unique and correspond; arbitrary renaming and general skeleton retargeting are not supported.
- Opening Model painting inherits all material-slot texture bindings, and manual replacement refreshes the current slot immediately. Slots referencing the same file share layers, changes and undo; switching slots keeps the same draft. Assigning a different texture separates that slot. The Model checkerboard matches the main model preview; its checkerboard/custom background selection is shared with Image without baking it into textures or exports. Background color edits apply immediately without confirmation; closing the palette keeps the color, and the project stores the background. The gear next to the material slot selects transparent/opaque and double-sided/single-sided preview for that slot (transparent and double-sided by default). Culled back faces do not receive painting hits. Modes persist per slot for the current model session, reset when reloading the model and do not enter texture undo history.
- Model previews and model painting rotate continuously on both axes, including through the top, bottom and upside-down orientations. Pan, zoom and view reset remain available; fixed XY views do not rotate.
- FBX / OBJ previews with textures, colors, solid / wireframe display, mesh statistics, static skinning and camera controls; single-skinned FBX previews match external materials by name and retain multiple slots, with main color, alpha and color adjustment formulas for recognized PFCore/PF3D2_Default / PF3D2_Transparent shaders.
- Image channels, zoom and pan; script / text viewing, basic syntax highlighting and project font previews.
- Audio / video playback with pause, stop, seeking, volume and Space controls; the volume popup shows only a vertical slider without percentage numbers; video audio-track selection, paused arrow-key frame stepping and automatic / software / hardware decoding options.
- Fit, native-size and free-scale video modes, plus fullscreen via F11 and exit via F11 / Esc. Floating fullscreen controls hide after 1 second without mouse movement. Free scale supports pointer-centered zoom, dragging and click playback controls.
- Audio waveforms, approximate source dBFS levels and white peak trails falling at 5 dB per second.
- External FFmpeg installation / detection in Settings; failed media automatically retries after closing Settings once the decoder is ready.
- Tab reordering and session restoration, configurable recent file history (10–50 entries, default 30, with a clear button in Settings), background loading / resource indexing and configurable preview / hierarchy expansion.
- Simplified Chinese, Traditional Chinese, English, Japanese, Korean, German and French; system, light and dark themes.
- GitHub Releases updates (automatically follows Windows manual system proxies and proxy environment variables; PAC / automatic proxy discovery is unsupported) with automatic / manual checks (results appear in Settings; failed checks provide a manual update link, and new releases use the same dialog as the New badge), release notes, download progress, size / SHA-256 / architecture verification, unsaved-edit protection and backup / replacement / restart.

- Static Prefab Sprite preview with hierarchical transforms, source texture slicing, tint and flips; resize the preview pane, zoom and pan. Selecting a SpriteRenderer also displays its owning Transform/RectTransform for inspection and editing.
- UI Prefab previews support Simple/Sliced and linear Filled Images, RawImage and static Text/TextMeshPro, with RectTransform anchors, pivots, size and hierarchical transforms. Clicking selects the Graphic with its RectTransform shown alongside it. Reference dimensions can be adjusted when the root size is missing.
- UI previews use an XY orthographic view, project fonts where available with fallback fonts, and colored rectangles for built-in UI Sprites.

- Open or drag and drop `.prefab`, `.unity`, `.asset`, `.mat`, `.controller`, `.overrideController`, `.anim`, `.spriteatlas`, `.guiskin`, `.yaml`, and `.yml` files
- Rebuild Prefab and scene hierarchies from `GameObject` / `Transform` relationships and list components
- Search object names, components, field values, `fileID`s, or GUIDs, with highlighted matches
- Browse several files in tabs and remember the last opened directory
- Restore open tabs and the active tab on startup; closed tabs and deleted files are omitted
- Copy object `fileID`s and referenced GUIDs
- Detect UTF-8 automatically and fall back to GBK when invalid UTF-8 bytes are found
- Structured navigation for `AnimationClip`, `AnimatorController`, `AnimatorOverrideController`, `Material`, and `SpriteAtlas`
- Browse animation curves by path, component, and property; inspect duration, sample rate, and keyframes; jump back to the original YAML
- Read-only Animator Controller graphs with layers, default states, Entry / Any State / Exit, transitions, nested state machines, pan/zoom, parameter types and defaults, Motion references, and transition conditions; switch back to YAML at any time
- Display regular YAML lists as tables, with an optional frozen header
- Switch between properties and YAML for Transform / RectTransform; edit recognized properties in Edit Mode
- Resolve MonoBehaviour scripts through `m_Script.guid` and display declared field types with editable controls for recognized numbers, booleans, strings, colors, vectors, and simple enums; collapse common component metadata
- System, light, and dark themes

The MonoBehaviour inspector indexes `.cs.meta` files in `Assets`, `Packages`, and `Library/PackageCache` in the background. Resource GUIDs, script types and shader properties are persisted under `%APPDATA%/UnityYAMLViewer/project_indexes`. On the next launch, the saved cache is loaded in the background and served first while a fresh scan runs. Each project is scanned automatically once per launch; opening another file in that project reuses the index. Use “Rescan project index” after resource changes (disabled during scanning). Corrupt or incompatible caches are rebuilt; scans with issues preserve the existing disk cache. References may temporarily be stale until refresh completes. Unambiguous inheritance, nested types, and common attributes such as `SerializeField` and `FormerlySerializedAs` are supported. This source parser is not a C# compiler: conditional sections, generic or partial classes, ambiguous types, and unavailable scripts may remain unresolved. Unknown values are preserved. Recognized lists and arrays can be viewed and edited in tables; unsupported complex structures can be expanded as raw text. Assets outside a Unity project and scripts from DLLs may have unknown field types. Unknown types and unsupported raw structures remain read-only.

### Property editing and settings

- Editable fields include recognized scalars, strings, booleans, enums, vectors, colors, Transform / RectTransform properties, material fields, Gradient keys, and list / array elements. Each field must map unambiguously to its source text. Modified rows are highlighted; Restore reverts one property or table row independently.
- Discard Edits returns to the latest saved values. Save Edits writes UTF-8 and exits Edit Mode.
- Ctrl+Z keeps separate histories per file. Default: 200 steps; configurable range: 50–1000. The oldest entries expire beyond the limit. Saving exits Edit Mode and retains undo history. Ctrl+Z re-enters Edit Mode and restores a previous value; save again to write it to disk. Closing the file or choosing Discard Edits clears its history. Discard restores the latest saved contents.
- Committed input validates numeric widths, finite floats, vector components and recognized enums. Invalid input warns and reverts. Unknown types, raw YAML and fileID references remain locked.
- Switching tabs preserves staged edits for each file. Save or discard before closing an editing tab or exiting the application. Unsaved edits and undo histories are not restored after restarting. Saving checks for external changes and replaces the asset using a temporary file in the same directory. Failed writes preserve the original.
- Settings, About, update dialogs, loading progress, edit confirmations and color / gradient panels use separate native windows with scrolling when needed. New or reopened windows align their outer-frame center with the main window and remain movable once their initial size settles. System file pickers and Windows Settings retain system-managed positioning. Settings includes theme, language, preview, hierarchy expansion, video decoder and undo options. Undo history capacity and Check for Updates remain the final two items.

### Usage

1. Start the application.
2. Click **Open**, or drag a Unity YAML file into the window.
3. Select an object or component in the hierarchy to view its properties or raw YAML in the Inspector.
4. Use the search field to find names, field values, `fileID`s, or GUIDs.

### Build and run

This project uses Rust 2024 edition. Install stable [Rust](https://www.rust-lang.org/tools/install), then run:

```powershell
cargo run --release
```

The Windows executable is created at:

```text
target\release\unity_yaml_viewer.exe
```

Windows builds embed each matching `assets/app_icon_<size>.png` directly into the executable without resizing.

### Pending support and current limitations

- The graph is a source-driven viewer with temporary input overrides. Creating Property nodes, editing/saving connections, generating shaders and replacing Unity Shader Graph are not implemented. Rounded-cube meshes, custom preview-model import and HDRI/PBR environments are pending. The 3D viewer uses orthographic convex presets with triangles sorted by view depth; complex vertex displacement, self-intersection, intersecting transparency and full scene depth remain limited. Unlit shaders receive no invented lighting. Component inference covers identifiable direct accesses, assignments and some color operations; interprocedural data flow, complex macros and subgraphs may be unresolved, retaining generic parameter connections or XYZW when uncertain.

- Playlists support local media paths, local file URIs and HTTP / HTTPS, RTP and RTSP media, with up to 10,000 entries and 8 MiB per document. HLS segment manifests cannot be read as channel collections. FTP and other protocols, nested playlists, EPG programme schedules and playlist header/cookie configuration are unsupported. Invalid or unsupported network entries remain visible with an error color and tooltip, report errors individually when selected, and are preserved when saving; they do not block other entries from loading. Online channels depend on the source and FFmpeg, are not guaranteed to remain available, and have no live rewind. Relative local paths depend on the folder relationship. Shuffle order does not persist across restarts, and crashes/forced exits may lose the most recent seconds of local playback progress.

- Particles use limited CPU simulation and GPU drawing. UI Canvas / 3D, Mesh / Stretch renderers, custom vertex streams, texture animation, collisions, subemitters, trails, complex forces / shapes, prewarm beyond the budget and emitter animation remain unsupported, with diagnostics for enabled modules. Limits are 128 systems, 4,096 particles per system and 65,536 visible particles per frame. Curve integration, random distributions and gravity are preview approximations; per-particle picking is unavailable.

- Spine special blends, two-color tint, missing material mappings and unsupported shaders use ordinary fallback. Only explicit ShadowCaster passes are omitted; multiple color passes, conditional variants, shadows, masks and day/night scripts are not reproduced. Raw skeleton files need an indexed companion SkeletonDataAsset in the same directory for material context; UI Spine and 3D mode remain outside this GPU path.

- Static model baking retains the nearest surface; full multipass, culling, scene depth states and layered transparent surfaces remain unsupported. Other custom shaders use approximate display.

- GameObject properties show Name, Active, Layer and Tag with a YAML switch. Edit mode can change Active on locally serialized objects; Name/Layer/Tag and expanded Prefab/FBX objects remain read-only. Disabling a parent does not rewrite its children's Active flags.

- Nested FBX Model Prefabs can expand verified single-mesh-node models, using scene fileID/stripped references for parenting, transforms, names, sorting and material-slot overrides. A single unskinned mesh can pass raw triangles, UV0, colors and normals to the limited GPU shader path. Multiple nodes, missing unique source mappings, skinning are unsupported; full importer and tangent fidelity remain limited.

- Pure 2D scenes have a limited GPU path for single-pass Built-in Sprite/mesh shaders. Referenced source in Assets, Packages and Library/PackageCache and relative/project includes are read at runtime (resolved paths must remain within these resource directories; virtual Packages references can resolve cached packages, while ambiguous versions report errors), with multiple textures, scalar/color/vector properties, world matrices and time bound to the program. Blend Off or absent Blend uses the opaque One/Zero default. Shaders declaring multi_compile_instancing can use individual draws when their code does not require instancing branches; rsqrt and bound main-texture TexelSize are supported; fragment clip discards fragments with negative components. Simple outer include guards, 2×2/3×3 matrix types and local copies for function-level uniform writes are supported. Blend supports material properties and shader property defaults; parameterized Cull/ZWrite/ZTest remain limited to supported combinations (Cull Off/Back and ZWrite Off; full depth is unsupported; Stencil masks are ignored with diagnostics, while otherwise compatible shaders continue). Scene textures have a 2 GiB budget (CPU cache and GPU source textures are counted separately; this is not a process memory limit). The preview has no fog; unused scalar declarations need no binding, while unresolved referenced scalars default to 1 with diagnostics. Unity script runtime globals cannot be read from these files. Global day/night colors default to white (RGBA all 1); UTF-8 BOMs in shader includes are supported. A floating FPS overlay shows submitted preview frames, and wheel zoom is centered on the pointer. Unsupported shaders report diagnostics and fall back to ordinary textures or baked images. CG-to-GLSL syntax and Unity function compatibility are partial; full fidelity is not guaranteed. Mixed UI scenes, URP/LWRP, ShaderGraph, full lighting, full particle simulation and scene-wide animation are outside this path.
- Spine 4.1 / 4.2, complete SkeletonGraphic scaling / special blending and Unity Mask / RectMask2D clipping.
- Complete driven UI layouts, tiled / radial fills, complex nested Prefab array overrides and AtlasCache packed-image previews.
- Scene-referenced text Mesh assets support uncompressed single-stream Float32/UNorm8 channels, UV0, normals, tangents, colors, 16/32-bit triangle indices and fileID selection. Static composition maps submeshes to materials; custom GPU shaders match material slots to submeshes and draw extra slots on the last submesh in order (up to 64 slots). Unavailable slots are skipped with diagnostics; unmatched submeshes are omitted when there are fewer material slots. Extra-material layering in CPU fallback and 3D preview is not yet implemented. Binary/compressed/external-stream Mesh data, multiple streams, UV1 and higher, precise FBX submesh fileID selection, Blend Shapes and linked 3D picking remain limited or unsupported.
- Subtitle rendering, HDR output and precise audio-device clock synchronization. Media formats and hardware decoding depend on external FFmpeg and the device.
- Non-integer scaling still interpolates; 100% uses logical sizing at high DPI. Large files remain fully loaded into memory without disk paging.

### Scope and limitations

- Quoted YAML strings are decoded for property and table display, including Unicode escapes such as `\u7070` → `灰`. Raw YAML remains unchanged.
- Edits keep decoded display values separate from serialized text, save as UTF-8, preserve quoting and Unicode escape style where possible, and escape quotes, backslashes, and control characters. Unchanged text, line endings, and existing UTF-8 BOMs are preserved.

- The viewer targets **text-serialized** Unity YAML assets only; it cannot read binary-serialized assets.
- Parsing targets common Unity YAML layouts and does not guarantee coverage of every Unity version, built-in type, or custom serialization format.
- Recognized properties are editable in Edit Mode. fileID references, raw YAML, unknown types, and fields without an unambiguous source location remain read-only.

### Technology

- [Rust](https://www.rust-lang.org/)
- [eframe / egui](https://github.com/emilk/egui)
- [rfd](https://github.com/PolyMeilex/rfd)
- [regex](https://github.com/rust-lang/regex)
- [encoding_rs](https://github.com/hsivonen/encoding_rs)

### Contributing

Issues and pull requests are welcome. Before submitting, please run:

```powershell
cargo check
```

## License

This project is licensed under the [MIT License](../LICENSE).

GPU preview accepts scalar and two- to four-component TEXCOORD1/2 vertex inputs with zero values as a temporary fallback. Particle custom vertex streams and their actual data are not yet reproduced.

Quoted Unicode escapes in object names are decoded for display and name searches without rewriting source YAML.

支持单蒙皮网格嵌套 FBX 的静态导入姿态（需唯一根 Transform / Renderer 源 ID），应用根变换、材质与排序；内部骨骼节点、单骨骼覆盖和动画暂未还原。

Nested FBX models with one skinned mesh can display their static imported pose when root Transform and Renderer source IDs are unambiguous. Root transforms, materials and sorting apply; internal bone nodes, per-bone overrides and animations are not reproduced.

静态蒙皮 FBX 按资源轴向转换，并兼容可唯一确认的根骨骼均匀缩放覆盖；其他骨骼覆盖仍未还原。
Static skinned FBX previews convert declared axes and support unambiguous uniform skeleton-root scale overrides; other bone overrides remain unsupported.

Vert / Frag 使用独立 In → 步骤 → Out 节点并按可识别读写依赖连线。颜色处理、纹理颜色采样及 R/G/B/A 来源的单通道运算提供节点内预览。展开且可见时，192×192 预览约每 16.7 毫秒使用当前 Shader 时间更新一次；收起或离屏暂停，返回后继续。复用已准备场景与贴图，每节点最多一个采集任务；多节点实际帧率受 GPU 性能影响。输入提交或手动刷新会重建预览。普通非颜色计算仍仅显示计算与连线。可独立拖动步骤；统一分组块支持拉伸及整体移动，只有连接到阶段 In 且明确加入的节点随框移动，几何覆盖不会自动加入。

Vert / Frag use separate In → step → Out nodes linked by identifiable read/write dependencies. Color operations, texture samples and operations derived from R/G/B/A channels have inline previews. Expanded, visible 192×192 previews refresh with current shader time about every 16.7 ms; collapsed or offscreen previews pause and resume when visible. Prepared scenes and textures are reused, with at most one capture in flight per node; actual rates depend on GPU load. Input commits or manual refresh rebuild the previews. Ordinary non-color calculations have no inline preview. Steps move independently. Resizable group blocks move only explicitly joined nodes connected to stage In; overlap never joins a node.


普通函数同样使用 In → 独立语句步骤 → Out；调用语句连接函数 In，函数 Out 返回调用步骤，函数范围框沿用显式成员规则。可唯一确定的直接 Vert / Frag 调用、数值参数、直线步骤支持使用实际实参生成颜色快照；多调用、嵌套上下文、重载、out / inout、复杂控制流暂只展示拆分，给出预览限制。预览仅改写内存源码；不声称完整语言级数据流还原。

Helpers also use In → independent statement steps → Out. Call steps link to helper In and receive helper Out; group blocks use explicit membership. Color snapshots use actual arguments for a unique direct Vert / Frag call with numeric parameters and straight-line steps. Multiple call sites, nested contexts, overloads, out / inout and complex control flow remain display-only with diagnostics. Instrumentation changes memory only and is not complete language-level dataflow reconstruction.

阶段及函数区域使用各自类型色的淡底色与边界包围 In / 步骤 / Out，随节点位置调整显示范围；该底色区域即唯一分组块，拖动标题栏移动、右下角拉伸，不再绘制独立范围框。函数调用线连接实际调用步骤，不连接虚拟大框锚点。

Stage and helper scopes have tinted backgrounds and borders around In / steps / Out, following their node positions. These tinted boundaries are the single group blocks: drag the title to move, resize from the lower-right corner; no duplicate region is drawn. Calls connect to their actual statement steps, not invisible scope anchors.


分组块统一交互：初始生成且从 In 连通的步骤作为初始成员；拖动块标题时 In / Out 与成员一起移动，非成员及其他函数的节点保持原位置。步骤可自由拖出块边界；同函数内，拖动松开后按连通性和节点中心是否在块内更新成员，也可通过节点菜单加入 / 移出。拉伸仅改变显示范围，不自动加入覆盖节点，取消重复的范围框开关。

Unified blocks: generated steps connected to In are initial members. Dragging the block title moves In / Out and members, leaving excluded steps and other functions unchanged. Steps can move outside the block. On release, same-function membership follows connectivity and center containment; node menus also join / leave. Resizing changes only the visual bounds and never automatically joins covered nodes. There is no duplicate region toggle.

Out 的返回类型与语句按节点内容宽度自动换行，超出高度裁剪在内容区内，不遮挡连线或邻近节点；悬停可查看完整文本。

Out return types and statements wrap to the content width and clip within the node when too tall. Hover to read the complete text.

节点默认按可识别读写依赖从左到右分层，同层独立步骤上下展开，Out 放在最后一层右侧；Vert / Frag、辅助函数以及 Render State / 最终输出间距按内容宽度计算。输入连线分开落点，分组底色降低强度。已有手动布局保留，点击“重置视图”应用新默认排列。画布滚轮及重置视图最小缩放均为 10%，最大 175%；不保证任意复杂图无交叉，不是完整 ASE 算子重建。

Default nodes are layered left to right by identifiable read/write dependencies, with independent steps stacked within a layer and Out after the last layer. Stage, helper and final-output spacing follows content width. Input endpoints are separated and scope tints reduced. Manual positions remain until Reset View. Wheel zoom and automatic fit allow a 10% minimum, with a 175% maximum. Complex graphs can still cross; this is not full ASE operator reconstruction.

分组连通性包含参与该输入计算链的上游局部常量。例如 avgColor 不直接读取 In，但被已连接的 lerp 使用，也属于初始成员；未使用的常量和无关节点不会仅因覆盖而加入。

Group connectivity also includes local constants feeding the input-connected calculation. For example, avgColor used by a connected lerp is an initial member even without reading In directly. Unused constants and unrelated nodes never join merely by overlap.


### 紧凑运算节点

- 常见直线赋值与返回表达式按括号 / 运算优先级拆解，支持加减乘除、取余、一元运算、分量访问、向量构造，以及 tex2D、lerp、pow、saturate、dot 等调用；复合赋值按原值与右侧表达式建立依赖。小字面量只读显示在输入行，独立常量赋值保留紧凑 Constant 节点；修改预览参数仍通过 Property。
- 基础运算节点默认宽 100 点，纹理采样 / 自定义调用 / 源码回退等保留 200 点，按输入 / 输出行数计算高度；A / B、A / B / T、Tex / UV 等端口分行显示。输出根据当前可识别类型显示 RGB / RGBA 或 XY / XYZ / XYZW 及分量；可直接连接的 RGB / A 等分量使用对应输出端口，不额外堆叠 Swizzle。颜色判断结合 Property、分量访问与可识别命名 / 运算上下文，声明的宽度及隐式广播 / 截断保留为 Convert，位置 / 法线 / UV 等向量不强制视为颜色，推断不完整时不伪造预览。
- 默认收起所有节点快照；可用颜色节点标题右侧带框眼睛按钮展开 / 收起 128 点预览，只有展开且可见时才排队准备并以约 60 帧/秒持续更新；收起或离屏暂停。R/G/B/A 单通道、RG 等颜色分量及其后续运算保留颜色来源并可预览，单通道显示灰度，双通道显示 RG；命名为 alpha / opacity 的数值也可预览。无颜色来源的普通标量、UV 等非颜色结果不显示快照。展开时为同列后续节点让位，收起不强制恢复手动位置；“重置视图”清除位置和展开状态。源码、所属函数 / 原语句与限制说明放在标题悬停详情。
- 颜色子表达式在原语句执行前使用实际 Shader 前缀求值，避免复合赋值后的变量被二次套用；Vert 保留后续原始顶点变换，通过插值显示诊断。自定义函数调用的完整赋值结果沿用语句执行后的探针，避免提前重复调用；内部子调用结果可能暂不预览。Helper 仍受唯一直接阶段调用等已有上下文限制。
- 组件分别写入后读取整个变量时显示显式 Read 状态读取及生产者连接，不虚构一个算术公式来拼接状态。控制流、三元、数组索引、强制类型转换、增减副作用、未知复杂语法及节点 / 深度预算超限保留为“源码语句”，悬停查看原文与原因。不同函数重载 / 多次调用的完整语义还原、节点创建、连线编辑与 Shader 生成尚未实现。

### Compact operation nodes

- Common straight-line assignments and return expressions are decomposed with parentheses and operator precedence preserved: arithmetic, remainder, unary operations, swizzles, vector constructors and calls such as tex2D, lerp, pow, saturate and dot. Compound assignments read the previous value. Small literals appear read-only inline; standalone constant assignments keep compact Constant nodes. Preview values are still edited in Property nodes.
- Basic operation nodes are 100 logical points wide; texture samples, custom calls and source fallbacks retain 200 points and size their height by port rows. Inputs have names such as A / B, A / B / T and Tex / UV. Outputs show RGB / RGBA or XY / XYZ / XYZW and components according to identifiable semantics. Declared widths and implicit broadcasting / truncation are preserved through Convert nodes. Direct RGB / A reads use their matching output ports, avoiding redundant Swizzle nodes. Property metadata and source context guide color inference; positions, normals and UVs are not automatically colors.
- Snapshots start collapsed. A framed eye button expands eligible color previews to 128 points; only expanded, visible previews queue work and refresh at about 60 fps; collapsed or offscreen previews pause. R/G/B/A channels, RG pairs and operations derived from them retain color provenance and support previews: single channels use grayscale and pairs use RG. Numeric alpha / opacity names also enable previews. Ordinary scalars without color provenance and non-color vectors such as UV have no snapshot. Expansion makes room below in the same column; collapse does not reset manual positions. Reset View clears layout and expansion. Hover a title for source, original statement and limitations.
- Color subexpressions execute against the original prefix before their statement, avoiding double application of compound assignments. Vertex probes preserve the remaining geometry transformation and use interpolation. Completed custom-function assignments use after-statement probes to avoid evaluating the call twice; internal subcalls may have no preview. Helper context restrictions still apply.
- Reads after separate component writes use explicit Read nodes with producer links rather than invented reconstruction arithmetic. Control flow, ternaries, indexing, casts, increment/decrement side effects, unknown syntax and budget limits retain source-statement fallbacks. Complete overload / multi-call reconstruction, node creation, connection editing and Shader generation remain unsupported.

默认布局每列按该列最宽节点加 60 点留白计算，避免基础运算收窄后仍留下旧列距；已有手动布局可用“重置视图”重新排列。预览图保持 128 点，不随窄版缩小。

Default columns use their widest node plus 60 points of clearance. Reset View reapplies spacing to existing manual layouts. Preview images remain 128 points.

基础运算收起时宽 100 点，展开颜色快照时至少加宽至 148 点，预览图仍为 128 点；收起恢复窄宽。输入文本在左侧独立裁剪区显示，避免与输出端口文字重叠，悬停查看完整值。

Basic operations are 100 points wide when collapsed and at least 148 points wide with an expanded 128-point color preview. Closing restores the narrow width. Input text clips within its own left column, with complete values on hover.

Vert / Frag / 普通函数统一使用边界接口：左侧按变量名和类型显示输入，直接连入内部运算；右侧显示返回值及可识别分量。单一简单 Return 合并到边界，不再重复显示 In / Out 卡片；多路径返回保留源码节点。右上角带框减号按钮收起，收起后带框方框按钮展开；两种图标直接以矢量线条绘制，按钮提供悬停与按下反馈；可预览的运算使用直接绘制的矢量眼睛图标，节点背景先注册交互，再注册眼睛按钮，避免点击被节点接走；，按钮带常驻边框及悬停 / 按下反馈，激活时高亮。折叠保留接口并隐藏内部运算，展开恢复布局、大小和快照展开状态。拖动标题仍只移动明确成员，拉伸边框时返回端口跟随右边界。重置视图恢复展开。

Vert, Frag and helpers use named, typed boundary inputs wired to internal operations and a return interface on the right. A single simple Return merges into the boundary, replacing separate In / Out cards; multiple return paths retain source nodes. The top-right framed minus button folds the function; a framed square expands it. Both icons use directly drawn vector lines, with hover and press feedback. Previewable operations use a directly drawn vector eye icon; the node background registers interaction before the eye button so the button receives clicks, with persistent borders, hover / press feedback and highlighting while open. Folding keeps its ports and hides operations; expanding restores layout, size and snapshot expansion state. The title moves explicit members, and resizing keeps return ports on the right edge. Reset View restores the expanded view.

### 画布操作与多选

- 顶部按钮栏下显示操作说明。左键点选，空白左拖框选；Shift 点选 / 框选切换命中项，点击空白清空选择。拖动节点标题或非控件主体移动选区，数值、按钮、快照等控件优先处理自身操作。
- 输出预览节点移出屏幕不影响节点拖动或空白框选。下拉菜单展开时滚轮由菜单处理，画布暂停缩放和平移。右键从可见画布内起拖平移，可从节点上方起拖；滚轮以光标为中心缩放 10%～175%。无需切换模式，无 Q/W 快捷键或工具图标。滚轮不继续传给节点数值控件。
- 节点与展开 / 折叠函数组可混选，组选框按可见范围相交判定；展开组拖标题、折叠组可拖主体。组只带动明确成员，组与成员同时选中只移动一次。重置视图清空选择；拖动由画布统一捕获，松开或失焦释放，再次按下重置残留状态。布局仅保存在当前预览，不写回 Shader / Material。

### Canvas interaction and multiple selection

- A hint below the top buttons explains the controls. Left-click selects; left-drag blank space draws a marquee. Shift-click / marquee toggles hits; clicking blank space clears selection. Drag a node title or non-control body to move the selection. Fields, buttons and snapshots retain their own interactions.
- Node dragging and blank-space selection remain active when the output preview is offscreen. Open popups retain wheel input while canvas zoom and pan pause. Right-drag pans starting within the visible canvas, including over nodes. Wheel zoom stays centered on the pointer, from 10% to 175%, and does not also change numeric fields. There are no modes, Q/W shortcuts or tool icons.
- Nodes and expanded / collapsed function groups support mixed selection. Marquees intersect visible bounds. Drag expanded group titles or collapsed card bodies. Groups move explicit members; selecting both a group and its member moves the member once. Reset View clears selection. Drag capture is centralized; release or focus loss clears it, and a new press resets stale state. Layout stays in preview memory without writing Shader / Material files.


### 音视频编辑列表

视频编辑暂停时，左／右方向键后退／前进一帧；时间轴缩放后，Ctrl+左／右方向键每次向对应方向平移五帧，不改变播放位置。

In the video editor, Left/Right steps backward/forward one frame while paused. On a zoomed timeline, Ctrl+Left/Right pans the view by five frames without changing the playback position.

视频编辑的时间轴选区内显示当前试听音轨波形，右侧添加的外部音轨也参与切换。左侧音轨下拉菜单始终提供“无音轨”，选择后只关闭试听声音及波形，保留原选区条；恢复选择具体音轨后继续试听。右侧列表与下拉菜单按相同顺序显示“音轨1、音轨2……”；字幕另行编号，添加／移除后同步更新，文件名和语言仍保留。切换保留播放位置和剪切范围，不改变导出勾选；移除当前音轨后优先回到仍存在的原视频音轨，否则选择剩余第一条。录屏结果／历史直接进入编辑时优先选择默认音轨。

音轨菜单下方是独立的字幕预览下拉菜单。新开视频编辑默认“无字幕”，不继承播放页的字幕选择、不自动扫描同名外挂字幕或按语言启用字幕。添加到右侧列表的文字字幕可在这里选择预览，随时可切回“无字幕”；图形字幕暂不支持预览。音轨与字幕预览均独立于导出勾选和 ASS 烧录设置；已经压在原视频画面里的字幕无法通过预览菜单关闭。工程保存预览音轨、静音和字幕选择，重开时恢复，旧工程的字幕预览默认关闭。

音轨按原时间戳放在现有媒体时间轴上，不自动变速或拉伸：较晚开始的部分留空，较早结束后试听补静音，超过当前选区的部分不试听；导出仍按所选起止范围处理。波形后台生成，切换时取消旧任务；加载失败保留原选区条并显示失败提示。这里的波形是声道峰值合并显示，并不是可分别拖动、变速或混音的多轨编辑器。

The video timeline shows the selected preview track's waveform, including externally added audio. Its selector always offers No audio, which disables preview sound and waveform while retaining the range bar. Choose a track to resume preview audio. The sidebar and selector use matching Audio 1, Audio 2… numbers; subtitles are numbered separately, and adding/removing entries updates both lists while retaining filenames and languages. Switching preserves position and trim boundaries without changing export checkboxes. Removing the previewed track falls back to the original video audio if available, otherwise the first remaining track. Opening a recording directly for editing prefers its default audio track.

An independent subtitle preview selector appears below the audio selector. New video editors default to No subtitles, without inheriting playback-page choices, scanning sidecars or selecting by language. Choose an added text subtitle from the sidebar list for preview, or return to No subtitles; bitmap subtitle preview is unsupported. Both preview selectors are independent of export checkboxes and ASS burn-in settings. Subtitles already burned into the source video cannot be hidden this way. Projects retain preview audio, mute and subtitle choices; older projects default to subtitle preview off.

Audio follows its original timestamps on the existing media timeline without time stretching. Delayed starts leave a gap, early endings play silence, and preview audio is limited to the current range; exports still follow the selected start/end times. Waveforms are generated in the background, canceled when switching tracks, and fall back to the original bar with an error message on failure. Channel peaks are combined into one waveform; this is not a multitrack mixer with independent track movement or speed adjustment.

编辑窗口左上角的列表图标用于展开或收起侧栏，旁边的后台任务中心与主窗口共享进度和结果。展开后可点“添加文件…”或拖入同类音视频文件，点击整张卡片切换编辑，按住左上角的双横线手柄拖动排序，右上角叉号用于移除条目。每条独立保留裁切范围、画面处理和导出设置。同一路径在一个列表中保留一项。

- “队列”模式按列表顺序分别导出。“另存为”选择输出目录，自动给同名成品增加编号。列表只有一条时仍使用原来的文件保存对话框。
- “合并”模式在模式 Tab 和文件列表之间提供独立的“合并导出编码设置”，可设置分辨率、帧率、封装、音视频编码及采样参数。每段直接按合并参数编码，画面按指定分辨率等比缩放并居中补黑边，最后按列表顺序拼接，音视频轨道在拼接时直接复制。单条的裁切和音频编辑仍会应用，单条的编码及画面大小在合并导出时由合并设置覆盖。所有单条设置始终可编辑，切回队列后仍生效。音轨按位置对应，缺少的音轨补静音。
- 文本字幕按片段时间顺延后合并，样式按文本字幕输出。图形字幕、GIF 和 PNG 序列可用队列导出，合并模式会提示更换设置。
- 导出确认后可关闭编辑窗口，在后台任务中心查看结果并定位文件。缓存片段在任务结束后清理。任务运行期间暂停软件缓存清理。


## 音视频工程

音频编辑工程使用 `.uyap`，视频编辑工程使用 `.uyvp`。点击蓝色“保存工程”首次选择位置；保存后按钮变为“保存”，后续点击或按 Ctrl+S 更新当前工程。右键按钮可选择“工程另存为…”。保存不会重载编辑窗口或暂停当前试听，标题改为工程文件名。绿色“导出”输出音视频文件，与保存工程分开。

通过文件打开、拖入主窗口或在资源管理器双击工程，先在主窗口页签显示工程摘要，检测到 FFmpeg/FFprobe 后点击中央绿色“进入编辑窗口”恢复编辑窗口；缺少组件时不显示编辑按钮，提供第三方支持入口。同类多个工程页签折叠分组，音频和视频分别成组。工程记录列表顺序、选中条目、队列/合并模式及独立合并设置、每条素材的范围、裁剪/缩放、编码与音轨字幕设置、播放位置。已提交的音频编辑结果随工程保存，恢复后可继续编辑；撤销/重做历史和正在编辑但未确认的参数弹窗不保存。

工程包内含带格式标识和版本号的 UTF-8 JSON，音频编辑数据及临时图片序列转换的视频作为附件保存。原始素材及外加音轨/字幕通常仅记录路径：优先查找工程目录下的相对位置，再查找原绝对路径。缺失素材会列出路径并阻止不完整打开；当前需恢复素材原路径后重试，不提供重新定位向导。保存工程的文件复制在后台进行，可在后台任务中心查看结果。

Windows 启动时为两类工程登记打开方式；无默认应用时关联本程序，保留已有默认程序和系统 UserChoice。系统要求确认默认应用时，可在设置的默认打开程序中选择本程序。

### Audio and video projects

Use `.uyap` for audio projects and `.uyvp` for video projects. Save Project first asks for a destination, then becomes Save; Ctrl+S updates the current project and its context menu offers Save Project As. Saving preserves the live editor and updates its title. Export creates media separately.

Open a project from the file picker, drop it onto the main window, or double-click it in Explorer to show its project tab. After FFmpeg/FFprobe detection, click the central green Open Editor button to resume editing. Missing components hide the edit entry and show a Third-party Support link. Multiple project tabs are grouped separately by audio/video type. Projects restore ordered items, selection, batch/merge mode and separate merge settings, per-item ranges, cropping, scaling, encoding, track/subtitle choices and playback positions. Committed audio edits are embedded; undo/redo history and unconfirmed parameter dialogs are not saved.

The archive contains versioned UTF-8 JSON and necessary edited audio or temporary sequence media. Original media and added tracks/subtitles remain path references, resolved relative to the project first and then by the original absolute path. Missing sources prevent an incomplete restore; restore their paths before reopening. Relinking is not currently provided. Saving runs in the background with results in Background Tasks.

Windows startup registers both project types and assigns this app when no default exists, preserving existing defaults and UserChoice. Confirm the default in Windows Settings when required.

音视频编辑起始/结束旁的图标是独立锁定开关，红色表示已锁定，对应输入、边界拖动及点击设置被禁用。解锁后恢复，重置范围只修改未锁定的一端；播放指针和播放跳转仍可使用。工程会保存锁定状态。

The icons beside Start/End independently lock those boundaries. Red means locked: the matching input, boundary dragging and click-to-set are disabled. Unlock to resume editing; Reset Range changes only unlocked boundaries. Playback and seeking remain available. Projects preserve both locks.

音视频编辑列表的复选框决定条目是否参与队列/合并导出，默认全部勾选，取消勾选不删除素材或设置。右键条目可移除，至少保留一项；工程保存勾选状态。

Audio/video list checkboxes control inclusion in queue and merge exports. All are checked initially; unchecking preserves media and settings. Right-click an item to remove it (at least one remains). Projects preserve these selections.


### 工程分享与 ZIP 打包

建议将工程放在素材的上级目录，保留内部目录结构。工程页签的“打包工程”自动收集原素材、音轨与字幕，生成普通 ZIP，包内工程使用相对路径，同一源文件只收集一次。取消勾选的素材也会收集，以便对方继续编辑。工程内已有的编辑音频仍被保留。先在编辑窗口保存修改，再打包；该操作使用磁盘已保存版本，不修改原工程与素材。缺少素材时列出路径并停止，不生成不完整包。对方解压到任意目录，保持内部结构，打开 .uyap/.uyvp 后从页签进入编辑即可。后台任务中心可定位生成的 ZIP；当前不提供缺失素材重新定位向导。

### Sharing projects as ZIP bundles

Keep the project above its media folders and preserve their structure. Package Project collects source media, audio tracks and subtitles into a standard ZIP, rewriting the bundled project's references to relative paths and collecting each source file once. Unchecked items are included for continued editing, and embedded edited audio is preserved. Save editor changes first: packaging uses the on-disk project without changing the original project or media. Missing media paths are reported and no incomplete archive is produced. Recipients can extract anywhere, preserve the structure, open .uyap/.uyvp and enter the editor from the tab. Locate the ZIP from Background Tasks. A missing-media relinking wizard is not currently provided.

编辑列表移除后可在当前编辑窗口按 Ctrl+Z 恢复条目、原顺序及编辑设置，最多保留 100 项移除记录；有移除记录时优先撤销移除，记录不随工程保存。

In an editor, Ctrl+Z restores removed list items with their former position and edit settings, retaining up to 100 removals. Removal undo takes priority while available and is not saved in project files.


### 视频画布与填充色

“画布大小”可缩小或扩展原视频的显示区域，W/H 最大 8192 像素，X/Y 是画布相对原视频的原点，可输入负数向左/上扩展。只扩展画布不会拉伸原画面；超出原视频的区域使用“填充色”。拖动框内移动画布，边缘调整单边、四角按比例调整。“重置范围”恢复原视频画布尺寸和零偏移，不改变下方独立的画面缩放。填充色支持色板和 #RRGGBB（如 #FFFFFF）或 #RGB（如 #FFF）输入。

### Video canvas and fill color

Canvas Size crops or extends the video area, up to 8192 pixels per side. X/Y describe its origin relative to the source; negative values extend left/up. Extending does not stretch the source image; new areas use Fill Color. Drag inside to move the canvas, edges to resize one dimension, and corners proportionally. Reset Range restores source dimensions and zero offset without changing separate picture scaling. Fill Color supports the picker and #RRGGBB or #RGB input.


## 实时语音字幕 / Live speech subtitles

视频播放页“实时字幕”可启用本地识别并切换引擎；全屏时从画面右键菜单进入。音频来自当前播放音轨，本地视频、网络视频和频道复用播放器音频，不额外请求媒体连接。需要已安装 FFmpeg 和 sherpa-onnx 运行库。

- SenseVoice：普通话、英语、日语、韩语、粤语全部列出，共用约 240 MB 模型，安装一次即可全部使用。可在“第三方支持”安装运行库并点击“安装 / 校验语言模型”，也可在首次识别时下载模型。识别语言由用户选择，短句停顿后显示；持续讲话约 6 秒分段。
- Zipformer：本轮提供约 198 MB 的 INT8 中英双语流式模型，连续更新当前识别文字。它同时识别中英，不强制只识别其中一种；此模型不包含日语、韩语或粤语。可在同一组件窗口按需安装，首次启用也会下载。
- 模型准备完成后从当前播放位置开始，不补识别下载期间已经播放的内容。暂停时停止提供新音频，已经提交的短段可能稍后出字；跳转、重建播放、换音轨及关闭时清除旧会话，换引擎或语言也会重新开始。识别明显跟不上时停止字幕并提示，音频播放不等待识别。
- 实时字幕可显示原文，开启M2M100实时翻译后可选仅译文或原文／译文双语；自动缓存与SRT导出目前仍只保存识别原文，字幕文件翻译独立使用。实时字幕覆盖层使用独立显示样式；若已有文字字幕重叠，可先关闭原有字幕轨。只处理开启之后实际播放的内容，不是整片转写或原有字幕的替代备份。

Open **Live subtitles** on the video playback page; in fullscreen, use the video context menu. Local videos, online videos and channels reuse decoded audio from the selected playback track without opening another media connection. FFmpeg and the sherpa-onnx runtime are required.

- **SenseVoice** lists Mandarin, English, Japanese, Korean and Cantonese. All five share one model of about 240 MB. Install the runtime and use **Install / verify language model** in Third-party Support, or download on first recognition. Select the source language; phrases appear after a pause, with continuous speech segmented at about six seconds.
- **Zipformer** currently offers an INT8 Chinese/English bilingual streaming model of about 198 MB. It updates the current utterance continuously and recognizes both languages rather than forcing one. This model excludes Japanese, Korean and Cantonese. Install it from the component window or download on first use.
- Recognition begins at the current playback position after model preparation; audio played during downloads is not recovered. Pausing stops new input, although pending phrases may arrive later. Seeking, restarting playback, changing tracks, closing, or changing engines/languages resets the session. If recognition falls behind, subtitles stop with a message while audio playback continues.
- Live output supports source text or M2M100 translated/bilingual display. Recognition caching and SRT export still contain source text only; subtitle-file translation remains separate. The live overlay has its own display style; disable an existing subtitle track if text overlaps. Only audio played after enabling recognition is processed.


### 实时字幕缓存与回放 / Live subtitle caching and replay

每次识别独立保存 UTF-8 JSONL 记录和 SRT：记录媒体指纹、音轨、源语言、识别引擎及模型版本、媒体时间码和接收时间。JSONL 保留临时与最终结果，SRT 只追加已确认句子。“定位实时字幕缓存”打开最近一次会话的记录，“导出实时字幕 SRT”另存该会话的已确认字幕，不覆盖已有字幕文件；切换引擎、语言、音轨或跳转后形成独立会话，不把不同时间线直接拼接。可将导出的 SRT 与整片生成字幕人工对比；自动比对、合并、校正暂未实现，也不自动改写原字幕。没有缓存原始音频。

同一文件身份（路径、大小、修改时间）或已确认结束的 HLS 媒体清单、相同音轨 / 语言 / 引擎 / 模型下，回到已确认字幕区间时优先按媒体时间显示缓存，并跳过完全落在这些区间的重复识别音频包。未覆盖区间继续识别，跨缓存区间时重置识别时间基准。仅缓存当前实际播放并确认的片段，不宣称整片已完成；沉默空隙或句子边界仍可能需要处理。已识别区间起播时可暂不启动识别模型。

HLS 点播复用要求正时长，且在最多 1 MiB、4 秒超时的媒体清单检查中确认 `#EXT-X-ENDLIST`，使用完整来源地址散列及清单内容指纹；来源或清单改变则不复用。直播、未结束 / 无法读取 / 需额外 Cookie 的清单、只有主清单而未取得结束标记的情况仅记录本次识别，不跨会话自动复用。该检查只在启用实时字幕后后台额外读取一次清单，普通播放不等待，不重复下载媒体音频。签名 URL 改变可能产生新缓存，当前不去除鉴权参数推测同一内容。

缓存位于应用缓存目录的 `live_subtitles`，每会话最多 64 MiB；回读最多最近 128 会话、累计 64 MiB、10,000 句。达到上限或写入失败会提示并停止实时识别，不阻塞音频。设置中的缓存清理可删除这些记录，正在写入的会话受保护；缓存不作为永久备份，需保留时请导出 SRT。

Each recognition session saves UTF-8 JSONL evidence and an SRT file with media identity, audio track, source language, engine/model version, media timestamps and receipt times. JSONL retains drafts and finalized results; SRT appends finalized cues only. **Locate live subtitle cache** opens the latest session; **Export live subtitles as SRT** saves that session’s finalized cues without overwriting existing files. Seeking or changing engine, language or track creates a separate session. Compare exports with full-file subtitles manually; automatic comparison, merging and correction are not implemented. Original audio is not cached.

For matching local file identity (path, size and modification time), or a verified finite HLS media playlist, and matching track/language/engine/model, replay displays finalized cached cues at their media timestamps and skips recognition packets wholly inside those intervals. Uncovered intervals are recognized normally; recognizer timing resets across skipped intervals. Only confirmed, played portions are cached. Silence and cue boundaries may still require processing. Starting inside a cached interval can defer loading the recognition model.

HLS reuse requires positive duration and an `#EXT-X-ENDLIST` media playlist verified with a 1 MiB limit and four-second timeout. The full source address is hashed and combined with a playlist-content fingerprint. Changed sources/playlists, live or unfinished streams, failed checks, additional Cookie requirements, or master playlists without a verified end marker do not reuse earlier sessions. This runs in the background only after enabling live subtitles, adding one manifest request without delaying ordinary playback or downloading media audio again. Changed signed URLs can create separate caches; authentication parameters are retained in the identity.

Caches reside under `live_subtitles` in the application cache. Each session is limited to 64 MiB; replay reads at most 128 recent sessions, 64 MiB total and 10,000 cues. Limits or write failures stop recognition with a message without blocking playback. Settings cache cleanup removes these files while protecting active writers. Export SRT for lasting retention.

### 字幕投影 / Subtitle shadow

字幕样式中的投影支持独立 X/Y 偏移，范围各为 -12 到 12；X 正值向右、Y 正值向下，负值向相反方向。描边仍用一个宽度值。旧版单个投影值会同时迁移到 X/Y，原字幕文件保持不变。此设置用于已有文字字幕的渲染，实时字幕覆盖层仍使用其独立样式。

Subtitle styles provide independent shadow X/Y offsets from -12 to 12: positive X moves right and positive Y moves down. Outline retains a single width. Legacy scalar shadows migrate to both axes without changing source subtitle files. This setting affects existing text-subtitle rendering; the live overlay retains its independent style.


实时字幕优先按短停顿断句，连续讲话按时间和长度分段；临时文字会等连续识别结果一致后更新。画面按左右边距自动换行，最多显示两排，极长文本显示最新尾部，缓存仍保留完整识别结果。生成的长字幕按标点或单词边界拆分，分段时间按文字长度估算，不等同逐字时间对齐；模型误识别出的重复词不自动删除。

Live subtitles segment at short pauses, with duration/length limits for continuous speech. Partial text waits for agreement between consecutive hypotheses. Text wraps inside screen margins to at most two rows; exceptionally long text shows its latest tail while the full result remains cached. Generated long cues split at punctuation or word boundaries using proportional estimated timing, not word-level alignment. Repetitions recognized by the model are not automatically deleted.


### 点播提前识别与翻译组件重试 / VOD lookahead and installation retries

SenseVoice 的“点播提前识别字幕”默认启用，适用于本地有正时长的视频和已经确认 ENDLIST 的 HLS 点播。独立 FFmpeg 进程从当前播放位置解码后续音轨，在后台为识别器提供最多约 20 秒领先音频；结果写缓存，画面只按媒体时间显示对应确认字幕。暂停可继续补足这段窗口，跳转、换音轨、引擎或关闭会取消旧解码与识别会话；首次加载、跳至未缓存位置或识别慢于播放时仍可能暂时缺字幕，不保证零延迟。HLS 此模式会增加独立音轨读取的网络与解码开销，可关闭该选项；关闭后和直播一样复用播放 PCM，按句延迟显示。Zipformer 保持原有流式处理。提前识别片段也属于缓存内容，可能尚未被观看，不代表整片识别完成。

M2M100 安装包括 Python 运行库、INT8 模型下载、校验及加载验证。下载到100%不代表安装完成；失败保留断点文件，最多重试三次，续传响应须验证，模型须通过固定大小及SHA-256校验。下载缓存位于组件目录 `m2m100-418m-ct2-int8-1/downloads`。网络失败仍需恢复连接，日志使用UTF-8。

SenseVoice enables **Recognize VOD subtitles ahead** by default for finite local videos and HLS VOD with a verified ENDLIST. A separate FFmpeg process decodes the selected audio from the current position, feeding recognition up to about 20 seconds ahead. Results enter the cache and finalized cues display only at their media times. Pausing can fill the bounded window; seeking, track/engine changes and closing cancel the old session. Startup, uncached seeks and recognition slower than playback may still cause missing or late cues. HLS lookahead adds independent audio/network decoding; disable it to reuse playback PCM with phrase latency, as for live streams. Zipformer retains streaming processing. Cached lookahead may include content not yet watched and does not imply full-file completion.

M2M100 installs the Python runtime, downloads the INT8 model, verifies checksums and checks loading. A 100% download is not installation completion. Downloads retry up to three times and retain validated resumable partials in `m2m100-418m-ct2-int8-1/downloads`. Network connectivity is required for installation; logs use UTF-8.


字幕左右边距限定文字可用宽度，实时字幕以实际可见画面为范围，长词也会在框内折行。过小窗口会限制边距以保留最小文本区域。播放器的字幕样式优先于 ASS 单句边距、绝对定位及禁止换行设置；原字幕文件不改动，内嵌在视频像素中的字幕不受样式设置影响。

Horizontal margins constrain subtitle text width. Live text uses the visible video area and wraps long words inside the box. Very small windows clamp margins to retain a minimal text area. Player styles take priority over ASS per-cue margins, absolute positioning and disabled wrapping. Source subtitle files stay unchanged; text burned into video pixels is unaffected.


### M2M100 翻译与资源 / M2M100 translation and resource use

字幕翻译仅使用M2M100 418M INT8（CTranslate2），界面开放中文、英语、日语、韩语间12个直接翻译方向，不含粤语。源语言从字幕信息预填，未知时需确认。在第三方支持安装，运行库位于M2M100专用目录；不再提供OPUS-MT安装和翻译入口。

M2M100 从 JustFrederik 的社区 Fairseq 转换包固定版本下载，模型及分词 / 配置 / 词表 / 说明合计 494,252,337 字节，约 494 MB（471 MiB）；安装保留同等大小下载缓存以支持重试，模型和下载缓存合计约 1 GB，另加共享 Python 运行库，建议预留 2 GiB 硬盘空间。无需下载约 1.94 GB 原始权重或安装 Torch / Transformers 来转换。各文件固定大小和 SHA-256 校验，通过 CTranslate2 CPU INT8 加载及分词器检查后才发布到安装目录。来源标明社区转换，原模型 MIT；真实翻译质量与加载兼容性仍需本机验证。

第三方支持显示运行内存预算 1–3 GiB，属于保守估算而非实测占用，输入长度、词表和线程都会影响结果。Windows 可在执行后显示最近安装校验或翻译进程的峰值工作集（不是整机内存、不是保证下次相同）。每次字幕翻译使用独立 Python 进程，父进程等待退出后保存结果；不会在主程序里常驻翻译模型，任务进程退出后模型占用由系统回收。模型文件和下载缓存留在硬盘供下次使用，重新翻译需要重新加载；持续任务中内存保持占用。

翻译菜单选择源／目标语言，可选双语。输出使用 `.m2m100-ja-to-zh.srt` 等后缀，双语加 `.bilingual`，原文在上、译文在下并保留时间码。已有旧译文不删除，仍识别其语言方向后缀。超过512分词token的单句会报错要求先拆分。此菜单用于字幕文件翻译；实时翻译在实时字幕行单独开启，尚无自动校正。

M2M100 418M INT8 (CTranslate2) is the sole subtitle translation model. The UI enables 12 direct directions among Chinese, English, Japanese and Korean, without Cantonese or pivoting. Confirm unknown source languages yourself. Install it through third-party support; the runtime lives in the M2M100 component directory. OPUS-MT installation and translation entries have been removed.

The pinned community Fairseq conversion by JustFrederik totals 494,252,337 bytes, about 494 MB (471 MiB), including tokenizer, configuration, vocabulary and model card. Retained download files plus installed model total about 1 GB, excluding shared Python runtime; reserve 2 GiB. No 1.94 GB original weights, Torch or Transformers conversion are required. Fixed sizes/SHA-256 checks and CPU INT8/tokenizer loading precede installation publication. The source is identified as a community conversion of the MIT-licensed model; real translation quality and loading compatibility still need local validation.

The component UI budgets 1–3 GiB RAM as an estimate, not a measurement. Windows can display the last installation-check or translation process peak working set, not total system memory or a promise for future tasks. Translation runs in a dedicated Python process, which exits before the parent saves output; the GUI does not retain the model. Process exit releases its model memory through the OS. Model files and retained downloads remain on disk; subsequent tasks reload them.

Choose source/target languages and optional bilingual output. Filenames use suffixes such as `.m2m100-ja-to-zh.srt`, with `.bilingual` for source-then-translation output and unchanged timing. Existing legacy translations remain readable. Cues exceeding 512 input tokens fail explicitly. This menu translates subtitle files; live translation has separate live-subtitle controls. Automatic correction is not included.


### 字幕位置及长句换行 / Subtitle placement and long lines

字幕样式中的“字幕位置”可选顶部或底部，下方边距名称随之切换；旧设置默认底部。投影 X/Y 显示为输入框外标签。位置与边距应用于文字字幕，实时层沿用位置和边距，其字体和背景仍独立。文字字幕边距采用 ASS 脚本坐标，随画面缩放；实时层边距采用界面逻辑像素，两种渲染的数值不代表相同物理像素距离。

无空格中文等长句不再只依赖 libass 自动换行：临时字幕根据脚本宽度、两侧边距、字号及字体测量插入明确换行；Windows 使用系统字体测量并保留字形回退 / 加粗余量，其他系统采用保守宽度估算。原有显式换行与格式标签保留，单句字体 / 字号 / 横向缩放服从播放器设置以免测量和实际宽度不一致。其他窗口同步样式也会重建临时字幕，避免残留旧边距；原字幕文件不改写。

**Subtitle position** selects top or bottom, with a matching edge-margin label. Existing settings default to bottom. Shadow X/Y labels are outside the numeric inputs. Text subtitles and the live layer share position and margins, while live fonts/background remain separate. Text-subtitle margins use scaled ASS script coordinates; live margins use UI logical pixels, so equal numbers do not guarantee equal physical distances.

Unspaced long text no longer depends solely on libass automatic wrapping. Temporary subtitle text receives explicit breaks based on script width, margins, font size and measured glyph widths. Windows uses system-font measurements with fallback/bold headroom; other platforms use conservative estimates. Existing explicit breaks and formatting tags remain, while per-cue font/size/scaling follow player settings so measured and rendered widths agree. Cross-window style synchronization rebuilds temporary subtitles rather than retaining old margins. Original subtitle files remain unchanged.


### 统一样式、原生 ASS 与字幕导出 / Unified style, native ASS and export

“字幕样式”顶部提供两种模式，默认“统一样式”：字体、位置、边距和显式换行服从播放器设置，适合普通文字字幕。选择“原生 ASS”后，跳过播放器的字体 / 定位 / 换行重写和强制样式；直接加载 UTF-8 ASS 文件时复制原内容作为临时渲染副本，保留样式表、定位、移动、淡入淡出、卡拉 OK、旋转 / 缩放等标签。SSA、内嵌文字字幕及其他格式仍经 FFmpeg 转成 ASS，效果受转换、libass 版本和本机字体影响；不包含安装字幕字体或保证全部特效。原生模式由字幕文件控制排版，播放器边距不强制生效；实时字幕覆盖层仍独立，不以 ASS 标签渲染。

已载入文字字幕后，从字幕菜单的“导出当前字幕”选择 SRT 或 ASS。SRT 主要保存文字和时间码，无法保留 ASS 动画和布局。ASS 在统一模式下固化当前播放器样式及换行，在原生模式下保留临时副本的原生内容；采用 `.export.srt` / `.export.ass` 作为默认名字，另存不覆盖已有文件，成功后可定位文件。自动生成和翻译的默认输出仍为 SRT，生成后载入即可另存 ASS；实时缓存导出仍为 SRT。导出是字幕文件，不将字幕烧录进视频，也不嵌入字体。

样式窗口已打开时，再从任意字幕入口点击“字幕样式”会唤醒同一窗口，保留未应用的草稿和字体搜索；关闭后重新打开才从当前已应用样式初始化。特效预设、逐字高亮编辑器与 ASS 标签编辑器尚未实现，当前支持播放与保留已有 ASS 标签。

The style window offers **Unified style** by default, using player fonts, placement, margins and explicit wrapping. **Native ASS** skips player font/position/wrapping rewrites and forced styles. UTF-8 ASS files are copied directly into a temporary rendering file, preserving style tables, movement, fades, karaoke, rotation/scaling and other tags. SSA, embedded and other text formats still pass through FFmpeg conversion; effects depend on conversion, libass and installed fonts. Font installation and complete effect compatibility are not guaranteed. Native layout is controlled by the subtitle file rather than enforced margins; the live overlay remains separate.

After loading text subtitles, use **Export current subtitles** in the subtitle menu to choose SRT or ASS. SRT primarily retains text/timing, not ASS animation/layout. Unified ASS export bakes current player styles and wrapping; native ASS export keeps the temporary file’s native content. Defaults use `.export.srt` / `.export.ass`, existing files are not overwritten, and successful output can be located. Generation and translation still default to SRT; load their output to export ASS. Live-cache export remains SRT. Export does not burn subtitles into video or embed fonts.

Invoking the style window again refocuses the existing window while preserving pending edits and font search. Reopening after closing initializes from the applied style. Effect presets, a karaoke editor and an ASS tag editor are not implemented; current support plays and preserves existing ASS tags.


统一样式的文字字幕边距明确采用“脚本单位”，不是百分比，也不是固定屏幕像素。脚本高度沿用字幕值（普通转换常为 288），宽度按当前视频比例校正；例如 16:9 视频采用 512×288 脚本，横向显示宽度为 744 像素时，20 单位约合 29 像素。播放器缩放时实际像素距离随之变化。原生 ASS 保留文件自身的脚本坐标；实时覆盖层仍以界面逻辑像素解释同一设置数值。

Explicit wrapping now matches the unified ASS canvas aspect to the video while retaining script height. Margins are script units, not percentages or fixed screen pixels: a 16:9 video with a 512×288 script displayed 744 pixels wide gives about 29 displayed pixels for a 20-unit horizontal margin. Native ASS retains its original canvas; the live overlay still uses UI logical pixels. Font measurement uses GDI cell height rather than EM height, with bold measurement and a small rasterization allowance to avoid overly narrow CJK lines.


字幕样式修改后自动保存，连续调整停止约180ms后合并重新生成预览，关闭窗口保留选择，无需应用／取消。导出使用已生成的预览资产与样式；实时语音覆盖层读取已保存的位置和边距。

Subtitle style changes save automatically, with preview regeneration combined after about 180 ms of inactivity. Closing keeps the choice; Apply/Cancel are no longer required. Export uses the prepared preview asset and style; live speech uses saved placement and margins.


### 长字幕分时显示 / Long subtitle paging

统一样式会将超过两行容量的单行纯文本字幕优先按标点拆段，依次显示。每段至少1秒；没有逐字时间戳时按文字长度估算切换点，未保证逐字同步。显式多行、双语或ASS特效保留原分段，源文件不变。

Unified style pages long plain single-line cues into at most two lines per page, preferring punctuation. Each page needs at least one second. Without word timestamps, transitions are estimated from text length. Explicit multiline, bilingual and ASS effects keep their original segmentation; source files remain unchanged.

生成字幕也会按停顿、标点、视觉长度和目标时长拆段，并保存到SRT；实时最终字幕复用同一分段。SenseVoice连续识别段最长6秒。段内时间为长度估算，已有字幕与缓存需重新生成才能获得新分段。

Subtitle generation also segments speech by pauses, punctuation, visual length and target duration, saving the result to SRT. Final live cues share this segmentation. Continuous SenseVoice recognition segments are capped at six seconds. Internal timing is estimated from text length; existing subtitles and caches require regeneration to receive the new segmentation.


### 视频导出 ASS / ASS video export

“添加字幕”可添加ASS／SSA。单项或队列导出选择MKV时保留ASS样式、定位与特效标签，并复制相关输入的字体附件；其他容器仍按其支持的文字字幕格式转换。字体未随输入提供时依赖播放器已安装字体。裁剪会重设字幕时间；跨片段起点的动画／卡拉OK可能从裁剪后的事件起点重新计时。多片段合并到MKV暂不接受ASS轨道，请使用单项／队列导出，或取消该字幕轨道并选择烧录。

视频设置中的“烧录 ASS 字幕”选择外部ASS，按源视频绝对时间对齐，先渲染字幕再裁剪／缩放画面，因此画面裁剪也会裁掉对应字幕像素。烧录不可关闭，内嵌字幕仍按轨道列表独立导出；不需要重复字幕时取消该轨道。普通视频、双遍编码及合并片段支持烧录；GIF和PNG序列暂不支持。烧录依赖FFmpeg的libass和系统字体，不自动收集外部字体。所选ASS作为工程资产保存并随工程打包，保存后修改外部ASS不会改变已保存工程中的副本。

Add ASS/SSA through “Add subtitles”. Individual or queued MKV exports retain ASS styles, positions and effect tags and copy attachments from the relevant inputs. Other containers convert to their supported text subtitle format. Fonts absent from attachments depend on the player’s installed fonts. Clipping rebases event times; animation or karaoke crossing the trim start may restart relative to the clipped event. Merging ASS tracks into MKV is not yet supported: use individual/queue export or deselect the track and burn it in.

“Burn ASS subtitles” selects an external ASS file aligned to source video times. Rendering occurs before crop/scale, so cropping also cuts subtitle pixels. Burned subtitles cannot be disabled; embedded tracks are exported independently. Deselect unwanted duplicate subtitle tracks. Regular video, two-pass encoding and merged pieces support burn-in; GIF and PNG sequences do not. Burn-in requires FFmpeg libass and installed fonts; external fonts are not collected automatically. The selected ASS is saved as a project asset and included in project packages, so later edits to the external file do not change the saved copy.


### 实时字幕翻译开关 / Live translation controls

实时字幕行依次显示名称、设置图标、启用开关；开启后追加“翻译:”目标语言下拉菜单、翻译开关、“显示源字幕”开关。均使用设置界面的开关样式。模型准备及错误提示放在整行其他按钮之后；不显示逐句“正在翻译”及转圈提示，窄窗口可自然换行。设置菜单保留识别引擎、识别语言、提前识别与缓存操作；Zipformer中英混合识别需明确选择翻译源语言，不自动猜测语言。M2M100支持中英日韩，不支持粤语；源目标相同时原样显示。

翻译仅提交已确认短句及当前点播缓存字幕，不翻译不断修订的临时结果。每个活跃会话使用独立常驻Python进程，模型只加载一次；队列最多一个等待请求和一个处理中请求，忙时重试最新短句，不保证保留全部中间译文。最多保留128项内存译文，不写磁盘。原文独立即时更新，译文保持底部，双语时原文上移。较早译文短暂保留时标记“稍早译文”，不会把原文回滚成旧句；不启用翻译时保留原显示方式。原文默认显示；关闭“显示源字幕”后等待期间可能暂时无字幕。原文保留最多两行的现有规则；译文按宽度自然换行，实际多行高度向上推原文，超出安全区仍裁切。背景使用50%不透明度。关闭翻译、关闭实时字幕、切换目标／源语言、切换识别会话或关闭播放器会结束旧翻译进程，释放模型内存；再次启用需重新加载。翻译失败会停止翻译并显示错误，原文识别继续；需先在第三方支持安装M2M100。

The row contains the live-subtitle label, settings icon and enable switch. Enabling adds the translation target selector, translation switch and source-text switch, using the settings switch style. Model preparation and error notices follow all other row controls; per-phrase translation progress text and spinners are hidden. Narrow windows may wrap. Settings retain recognition, lookahead and cache controls. Zipformer bilingual recognition requires an explicit translation source language. M2M100 supports Chinese, English, Japanese and Korean, without Cantonese; identical source and target languages display unchanged text.

Only finalized phrases or currently visible cached VOD cues are submitted. Each active session uses a dedicated persistent Python process with one model load, one active request and at most one queued request. Busy sessions retry the latest phrase; intermediate translations may be skipped. Up to 128 translations stay in memory only. Source text updates independently. Translation remains at the bottom with source above in bilingual mode. Retained earlier translations are marked and never replace the current source sentence. Disabling translation preserves the original source-only display. Source text is shown by default; translation-only mode may show nothing while waiting. Source text keeps its existing two-row limit. Translation wraps naturally and its actual height pushes the source upward, with no reserved blank rows or extra block gap; overflow is clipped to the safe area. Background opacity is 50%. Disabling translation or recognition, changing source/target/session or closing the player terminates the old process and releases its model memory. Failures stop translation while source recognition continues. Install M2M100 through third-party support first.


### 字幕 AI 计算设置 / Shared subtitle AI compute settings

第三方支持提供“优先使用GPU”（默认开）和“CPU回退线程”（默认2，范围1～4），统一用于新启动的字幕生成、实时识别、文件翻译和实时翻译；运行中的任务需停止再启动才读取新设置。设置持久化于组件目录ai-runtime.json，不做全核自动占满。Windows下Python字幕任务采用较低进程优先级及被动等待，给播放器留出资源；线程数不是CPU占用百分比硬限制。

GPU优先表示验证后使用，不表示所有独立显卡可用。M2M100使用NVIDIA CUDA INT8混合精度，先执行实际短句预热验证，缺动态库／驱动不兼容／推理失败时回退CPU；实时设置菜单显示实际后端及回退原因。AMD／Intel GPU尚未接入。SenseVoice／Zipformer还需要CUDA版sherpa-onnx及相应ONNX Runtime；当前常规安装包缺少CUDA provider，仍使用CPU并记录原因。共享偏好不会把CPU引擎自动变成GPU引擎。

“安装／补齐GPU运行库”在独立组件目录ai-gpu-runtime安装固定版本cuBLAS、CUDA Runtime及cuDNN，不安装显卡驱动或整个CUDA Toolkit，不替换现有识别引擎。Windows下载约1.3GB，建议至少4GiB空闲，安装后验证DLL可加载再标记就绪；这不代表所有模型GPU推理都验证通过。组件用于本程序，不修改系统PATH。GPU运行仍可能占用部分CPU及显存，不能保证所有机器视频播放不卡顿。

Third-party support provides Prefer GPU (default on) and CPU fallback threads (default 2, range 1–4), shared by newly started generation, live recognition and file/live translation tasks. Restart an active task to apply changes. Preferences are stored in ai-runtime.json in the components directory. Windows Python tasks use below-normal priority and passive waiting; the thread limit is not a hard CPU-percentage cap.

GPU preference requires actual engine support. M2M100 uses NVIDIA CUDA mixed INT8 precision after a real warmup translation; unavailable libraries or failed inference fall back to CPU. Live settings display the actual backend and fallback reason. AMD/Intel GPU backends are not integrated. SenseVoice/Zipformer also need CUDA-enabled sherpa-onnx/ONNX Runtime; the current standard package lacks that provider and continues on CPU. A preference cannot turn a CPU engine into a GPU build.

Install/repair GPU runtime installs pinned cuBLAS, CUDA Runtime and cuDNN packages into the isolated ai-gpu-runtime component directory, without installing drivers, the full CUDA Toolkit or a replacement recognition engine. Windows downloads total about 1.3 GB; reserve at least 4 GiB. DLL loading is checked before marking libraries ready, separately from model validation. System PATH is unchanged. GPU execution still uses some CPU and VRAM; smooth playback is not guaranteed on every machine.


GPU运行库补齐会先校验，库完整时不重装；损坏需修复时若文件被使用会提示先关闭字幕任务，不会强制结束进程。实际修复在暂存目录安装并校验后替换，避免pip直接覆盖已用DLL。实时翻译启用后显示实际GPU／CPU标记，悬停可查看后端和回退原因；GPU优先开关本身不代表GPU已经使用。

GPU runtime repair validates first and skips intact libraries. If repair is needed while files are in use, it asks you to stop subtitle tasks without forcibly ending processes. Repairs install and validate staged files before replacement. Live translation displays its actual GPU/CPU backend; hover for details and fallback reasons. GPU preference alone does not mean GPU execution is active.


“适应窗口”播放会按启动播放时窗口的物理像素缩小预览帧，减少高分辨率画面的转换和上传开销；原尺寸／自由缩放保持源分辨率，切换显示模式会重启解码。调整窗口大小后在下次启动播放时更新预览尺寸。源文件和导出分辨率不变；4K窗口或原尺寸模式仍可能有较高开销。

Fit-to-window playback bounds preview frames by the physical window size when playback starts, reducing conversion/upload work. Original-size and free-scale modes retain source resolution; switching modes restarts decoding. Window resizes apply at the next playback start. Source files and export resolution remain unchanged; 4K windows and original-size mode may still incur high overhead.


### 视频 GPU 显示 / GPU video display

普通播放复用程序已有Glow渲染系统，常见8位SDR的YUV420P、NV12等来源由FFmpeg输出统一YUV420平面，通过GPU三张单通道纹理及着色器转换显示，不再在CPU逐帧构造RGBA图片并交给egui上传。视频信息行出现“YUV · GPU”表示正在使用该显示路径，这与翻译模型的GPU／CPU标记不同。egui继续绘制控件、实时字幕及覆盖层；镜像、缩放、拖动和可见范围裁切保持可用。

输入颜色矩阵／范围优先按视频信息指定；缺失时高清按BT.709、标清按BT.601，yuvj按全范围，其余默认限幅。FFmpeg归一化成BT.709限幅，GPU按对应规则显示。HDR、BT.2020、10位等未支持YUV的内容保留RGBA解码，再由RGBA着色器显示；透明视频、GIF／图片序列、暂停逐帧定位和编辑预览也可走共享GPU显示。GPU不可用时才用egui图片纹理兼容路径。着色器失败会回退兼容解码。不能将此功能理解成HDR色调映射或所有像素格式直通。

当前仍通过FFmpeg管道读回YUV并上传GPU，还不是硬解码纹理共享或零拷贝。4K25fps下YUV420原始帧约311MB/s，RGBA约829MB/s；这是数据量估算，不是CPU降幅或速度保证。适应窗口的尺寸限制仍可进一步减少预览数据，源文件和导出分辨率不变。GPU视频资源复用已有上下文并在渲染系统退出时清理。

Normal playback reuses the existing Glow renderer. Common 8-bit SDR sources such as YUV420P and NV12 are normalized by FFmpeg to planar YUV420, uploaded as three single-channel textures and converted by a GPU shader, avoiding per-frame CPU RGBA image construction and egui image uploads. “YUV · GPU” in video information identifies this display path, separately from the translation backend indicator. Egui retains controls and subtitle overlays; mirroring, scaling, panning and clipping remain available.

Source matrix/range metadata is preferred. Missing metadata defaults to BT.709 for HD or BT.601 for SD; yuvj is full-range and other sources default to limited range. FFmpeg normalizes to limited-range BT.709 for the shader. HDR, BT.2020, 10-bit and other unsupported YUV content retain RGBA decoding and use RGBA shaders. Alpha video, GIF/image sequences, frame seeking and editor previews also use shared GPU display. Egui image textures remain as fallback when GPU rendering is unavailable. Shader failures fall back to compatibility decoding. This does not add HDR tone mapping or native handling of every pixel format.

Frames are still read back through FFmpeg’s pipe and uploaded: hardware-decoder texture sharing and zero-copy are not implemented. At 4K25, raw YUV420 is about 311 MB/s versus 829 MB/s for RGBA; these are payload estimates, not promised CPU or speed improvements. Fit-to-window sizing can further reduce preview traffic without changing source/export resolution. Video GPU resources share the existing context and shutdown lifecycle.


图片、PSD 和 Image／绘 Tile 编辑画布共用自动缩放显示。小于 100% 时平滑缩小，100% 时对齐物理像素显示原色，大于 100% 且小于 200% 时用双线性插值。从 200% 起使用 sharp bilinear，像素块保留原色，交界处的过渡约一个屏幕像素宽。序列的整图和单帧、九宫格的原图和结果、四方连续的编辑区和两个预览区都按各自的实际显示倍率判断。PDF 和 SVG 会按目标尺寸重新渲染，等待新画面或达到渲染尺寸上限时，现有位图同样按实际倍率显示。

Image and PSD previews and the Image and Tile editing canvases share automatic zoom filtering. Images shrink smoothly below 100%, align to physical pixels at 100%, and use bilinear interpolation between 100% and 200%. From 200% up, sharp bilinear preserves pixel interiors and limits edge transitions to about one screen pixel. Each sequence sheet and frame, nine-slice comparison, and seamless editing or tiling view uses its own display scale. PDF and SVG pages render again at the target resolution. The same filtering applies when displaying an interim or resolution-limited raster.

图片缩放百分比按屏幕物理像素计算，100%表示一个源像素对应一个屏幕物理像素，而非一个系统缩放后的逻辑点；适应窗口的百分比会随DPI变化。绘制起点对齐物理像素。

Image zoom percentages use physical screen pixels: 100% means one source pixel per physical pixel, rather than one scaled UI point. Fit percentages therefore depend on DPI; image origins are aligned to physical pixels.

YUV播放预缩放采用Lanczos与精确舍入，输出色度位置统一到中心；GPU输出保留稳定空间抗色带抖动，不是画面模糊或帧间随机噪声。它不能消除源视频本身的隔行、压缩条纹或所有8位色带。

YUV playback uses Lanczos pre-scaling with accurate rounding and centered chroma. GPU output adds stable spatial dithering to reduce quantization bands, rather than blur or frame-varying noise. It cannot remove interlacing, compression stripes or every 8-bit band already present in the source.


### 识别运行库 CPU／GPU 版本 / CPU and GPU recognition runtimes

第三方支持的SenseVoice／Zipformer区域分别显示CPU和GPU运行库安装状态及“安装／校验运行库”，允许只安装一个或同时保留。已有CPU安装默认继续使用CPU；“使用此版本”选择仅影响新启动的生成／实时识别任务，正在运行的会话不自动切换。如果只安装了一个可用版本，则使用该版本。CPU和GPU引擎独立目录，不互相覆盖；两者共用原有SenseVoice和Zipformer模型目录，不重复下载语言模型。

GPU版使用官方固定2.0.1+cuda12.cudnn9安装包，仍需兼容NVIDIA驱动及共享CUDA动态库。选择GPU运行库与“优先使用GPU”不同：GPU包也支持CPU，当GPU优先关闭或模型／provider不兼容时可以回退CPU。安装校验检查包来源目录、CUDA版本标识及接口导入，不等于实际INT8模型GPU推理成功。CPU版开销已满足需求时可继续使用，无需为了GPU更换。

Third-party support lists separate CPU and GPU runtime installation states for SenseVoice/Zipformer. Install either version or keep both, then choose Use this version. Existing CPU installations remain on CPU by default; changes affect newly started recognition/generation tasks, not running sessions. A sole installed runtime is used automatically. Runtime directories are isolated and share the existing model directories.

The GPU package is pinned to the official 2.0.1+cuda12.cudnn9 build and requires compatible NVIDIA drivers and shared CUDA libraries. Runtime selection is distinct from Prefer GPU: GPU builds can still use CPU when the preference is off or the model/provider is incompatible. Installation verifies imports, package directory and CUDA version identity, not actual INT8 GPU inference. Continue using CPU when its overhead is already acceptable.

实时翻译任务不依赖顶部工具栏或右键菜单可见性，全屏隐藏控制栏时仍继续提交确认短句、接收译文并显示。

Live translation task updates run independently of toolbar and menu visibility, continuing finalized-phrase submission and result reception when fullscreen controls are hidden.


视频编辑预览现在与普通播放共用YUV／RGBA渲染模块。透明视频保留直通RGBA像素，GPU逐采样点预乘Alpha后再插值，按预乘Alpha方式与棋盘格或所选底色合成；不会将棋盘格写入源视频或导出像素。为避免CPU先缩放直通RGBA造成透明边缘污染，GPU RGBA播放保持源尺寸，由着色器做显示缩放，因此其传输量不会像YUV那样降低。逐帧缓存／图片序列已解码的预乘RGBA也可直接由同一模块显示，缩略图仍可使用小尺寸egui图片。裁剪坐标始终按原视频尺寸计算，不按缩小后的预览纹理计算。已有FFmpeg解码器的透明格式支持范围不因换渲染方式自动扩展；HDR仍未新增专门色调映射。

Editor previews share the normal player’s YUV/RGBA renderer. Straight RGBA alpha video is premultiplied per texel on the GPU before interpolation and composited over the checkerboard or selected matte. The background is never baked into source/export pixels. GPU RGBA playback retains source dimensions to avoid filtering straight-alpha pixels before premultiplication; it therefore does not receive YUV’s transfer-volume savings. Cached premultiplied frames and image sequences use the same module; small UI thumbnails may still use egui images. Crop coordinates use source-video dimensions, not reduced preview textures. Decoder alpha-format support is unchanged and HDR tone mapping is not added.


实时SenseVoice默认“自动识别”，通常无需手动指定国语／日语等；模型返回的实际语言会传入翻译和JSON缓存，设置菜单显示识别结果语言。手动语言选项仍可用于纠正或限定识别范围。源语变化会重建翻译会话，可能再次等待模型加载。自动模式和手动语言的识别缓存分开保留；旧缓存缺少语言字段时仅对假名／韩文等明确特征作保守判断，仅汉字无法确认时不自动假定国语，请手动选语或重新识别。粤语仍不作为普通话直接翻译，Zipformer继续使用明确源语设置。该自动选项目前针对实时SenseVoice，不改变整片生成字幕菜单。

Live SenseVoice defaults to Auto-detect. Detected language is passed to translation and JSON caches and displayed in recognition settings; manual language selection remains available. A source-language change rebuilds the translation session and may require model reload. Auto and manual recognition caches remain separate. Legacy cues without language metadata use conservative kana/Hangul detection; ambiguous Han-only text is not silently assumed to be Mandarin. Select a language manually or regenerate those cues. Cantonese is not treated as Mandarin; Zipformer retains explicit source-language selection. This auto option currently applies to live SenseVoice, not the full-file subtitle generation menu.

播放结束时，进度条可停在总时长终点，同时画面保留最后一个有效帧；总时长边界不代表还存在额外一帧。
At playback end, the progress bar may show the full duration while retaining the last valid frame; the duration endpoint is not an additional decoded frame.


点播提前识别开启时，未来约20秒内已确认的字幕也可提前送M2M100翻译，结果先留在内存，到对应媒体时间再显示。当前句优先，任务有界；遇不同源语言边界暂不跨越预翻译。首次加载、首句未结束或识别速度不足仍可能等待，短片并未禁用提前处理，也不保证开头无延迟。未来译文不会提前进入“稍早译文”显示槽。

With VOD lookahead enabled, confirmed cues up to about 20 seconds ahead can be translated by M2M100 and held in memory until their media time. Current cues have priority and requests are bounded; prefetch stops at source-language boundaries. Startup, unfinished first phrases or slow recognition may still cause delays. Short videos are not excluded, and zero startup latency is not guaranteed. Future translations never enter the earlier-translation display slot before their playback time.

### ASS／SSA／SRT／WebVTT 字幕编辑与内嵌字幕提取

播放本地视频并选中外挂 ASS／SSA／SRT／WebVTT 后，点击字幕选择框旁或字幕菜单中的“字幕编辑”。编辑窗口独立播放，初始采用当前视频位置与音轨；重复打开同一字幕会聚焦已有窗口。窗口内可加载其他 ASS／SSA／SRT／WebVTT，但同一个文件不能同时在两个编辑窗口中修改。

编辑仅作用于内存草稿。字幕列表、视频预览、波形和时间轴联动；单击列表选中并显露对应时间轴，双击另将视频跳到该句。开启“跟随播放”可自动选中当前句。拖动字幕块整体平移，拖动两端调整起止；边界附近也可抓取，悬停时加粗并显示横向调整光标。多选后拖动可整体移动，重叠事件分行显示。滚轮缩放，底部全宽浏览进度条横向浏览而不跳视频，与时间轴保留间距；暂停时左右键逐帧，Ctrl+左右键平移五帧。“吸附视频帧”以实际视频帧时间索引为准，尚无索引时不强行吸附。波形按编辑器当前选择的音轨生成，切换音轨后重建。

左上角字幕文件信息行的“横屏布局／竖屏布局”Tab 可随时切换，初次按视频方向选择。竖屏布局将视频与播放控制置于左侧，右侧显示字幕属性、时间轴和列表，可拖动分界线调整视频宽度；横屏布局保留上方视频、右侧属性及下方时间轴和列表。切换保留草稿、选中、播放位置和时间轴缩放。

支持新增、复制、删除、批量提前／延后、查找替换、在指针处拆分和合并相邻字幕。拆分先将原文字复制到两段，按内容需要分别修改；合并要求样式、图层、角色名、边距、效果及注释类型相同。重叠仅提示，不自动消除；复杂动画和卡拉 OK 的相对时间不自动重写。起止时间可以手动输入，或从播放指针设置。可查看时长、字符数与 CPS。批量平移控件在宽度不足时整组换行。时间轴上方固定居中显示播放当前句（区间图标）、播放／暂停、上一帧、下一帧和音量；区间图标在播放按钮左侧，未选中有效字幕时禁用。音轨／语言和当前／总时间留在视频下方，按视频区域居中。

ASS 提供命名样式选择／复制、字体、字号、颜色、描边、阴影、对齐、边距，以及单句图层、角色、效果和注释编辑。文本框保留 ASS 标签，换行对应 `\N`；复杂定位、移动、绘图、动画及卡拉 OK 暂无可视化编辑器。SRT 可编辑文字和时间，ASS 专属项禁用，另存为 ASS 后可用。已有 ASS 的脚本信息、未知段落、样式字段和未修改的事件字段保留；不以播放器的统一样式或自动换行替换源稿。

“保存”或 Ctrl+S 覆盖当前文件；覆盖前保留一份同路径 `.bak`，并检查自加载以来源文件是否改变。发现外部修改时不覆盖，应重新加载或另存到新路径。保存采用同目录暂存后替换，失败保留内存草稿。另存为初次打开时默认 ASS 类型及 .ass 文件名；可切换保存类型。另存为成功后，新文件成为当前编辑目标；原文件保留。关闭窗口或切换来源时，未保存内容提供保存／放弃／取消。支持文档撤销／重做，历史最多 64 步并受约 32 MiB 源文本快照预算限制；聚焦文本框时 Ctrl+Z/Y 由文本框处理。

支持 UTF-8 和带 BOM 的 UTF-16 输入，保存为 UTF-8；其他编码需先转换。文件上限 32 MiB。ASS 事件的 Format 要求 Text 为最后一列，异常结构报错而不静默改写。SRT 位置扩展暂不接受。SRT 保留毫秒精度；转成 ASS 或修改 ASS 时间时按百分之一秒取整。SRT→ASS 使用视频尺寸建立默认脚本，保留常用粗体／斜体／下划线／字体 HTML 标记；复杂嵌套标记不保证完全等效。ASS→SRT 先提示样式／位置／动画等损失，跳过注释和纯绘图事件，并过滤混合事件里的绘图指令；不对图形做 OCR。

选中视频内嵌文字字幕后，在同一字幕菜单点击“提取字幕（ASS）”。默认保存为 ASS，原 ASS／SSA 轨采用复制而非先转 SRT，其他文字轨转换成 ASS；始终按选中的字幕轨序号提取。提取不覆盖已有目标文件，成功后挂载并打开编辑器。图像字幕不支持此入口；MKV 中的字体附件不随字幕提取，缺失字体仍需自行安装。原文件中已经缺失的字体／样式也无法由提取恢复。

“使用草稿烧录…”会把当前草稿固定成独立 ASS 快照，送入已有视频编辑窗口的烧录设置；在视频编辑窗口选择导出。后续字幕编辑、保存或关闭字幕窗口不会改变该快照，重新点击才更新设置。导出任务持有快照直至完成；视频工程保存会嵌入这份烧录字幕。此按钮不直接覆盖原视频。

### ASS/SSA/SRT/WebVTT subtitle editing and embedded extraction

After selecting a local ASS/SSA/SRT/WebVTT subtitle during video playback, choose **Subtitle editor** beside the selector or in its menu. The independent player starts at the current video position and audio track. Reopening the same subtitle focuses its existing window. Loading another file handles unsaved changes first and prevents two windows editing the same file.

Edits affect a memory draft. Single-click a list cue to select it and reveal it in the timeline; double-click also seeks the video. Playback following selects the current cue. Drag blocks to move cues and their edges to change timing; enlarged edge targets highlight and show a horizontal resize cursor on hover. Selected cues move together; overlaps occupy separate rows and are never removed automatically. Wheel zooms; the full-width navigation bar below the timeline pans without seeking, with reserved spacing above it. Left/Right steps while paused, and Ctrl+Left/Right pans five frames. Snapping uses actual frame timestamps when available. Waveforms use the selected audio track and rebuild when it changes.

The **Landscape layout / Portrait layout** tabs at the left of the subtitle file information row switch layouts at any time, initially following the video orientation. Portrait layout puts video and playback controls in a resizable left column, with properties, timeline and list on the right. Landscape layout keeps video above the timeline and list, with properties beside it. Switching preserves the draft, selection, playback position and timeline zoom.

Add, duplicate, delete, find/replace, shift selected cues, split at the playhead and merge adjacent cues. Splitting duplicates the text into both halves for manual redistribution. Merging requires matching styles and event properties. Relative animation/karaoke times are not rewritten. Edit exact times or set them from the playhead, and inspect duration, characters and CPS. A fixed group centered above the timeline contains Play current cue (range icon), Play/Pause, Previous frame, Next frame and Volume. Batch-shift controls wrap together when space is limited. The range icon sits to the left of Play and is disabled without a valid selected cue. Audio/language and current/total time remain centered below the video.

ASS supports named style selection/duplication, font, size, colors, outline, shadow, alignment and margins, plus cue layer, actor, effect and comment properties. The text editor retains raw ASS tags; newlines map to `\N`. Advanced positioning, drawing, animation and karaoke have no visual authoring tools yet. SRT keeps text/timing editing; save as ASS to enable ASS features. Original script metadata, unknown sections and untouched fields survive ASS editing; player styling and automatic wrapping are not written back.

**Save / Ctrl+S** replaces the current file after checking external changes and keeping one `.bak`; a sibling temporary file is written before replacement. Failed saves retain the draft. Successful **Save as** changes the current editing target and preserves the old file. Closing/loading offers Save, Discard or Cancel. Document undo/redo has at most 64 steps and about a 32 MiB source-snapshot budget; a focused text box handles its own Ctrl+Z/Y.

Input accepts UTF-8 or BOM-marked UTF-16; output is UTF-8, with a 32 MiB input limit. Other encodings require conversion first. ASS events require Text as the final Format column; SRT placement extensions are currently rejected. SRT retains milliseconds; ASS conversion/edited times round to centiseconds. SRT→ASS uses video dimensions and basic HTML font/emphasis tags; complex nesting may differ. ASS→SRT warns about lost features, excludes comments/drawing-only cues and removes drawing commands from mixed cues without OCR.

When an embedded text track is selected, **Extract subtitles (ASS)** appears in the same menu. Native ASS/SSA is copied directly; other text codecs convert to ASS. The selected subtitle ordinal is used, existing destination files are preserved, and successful extraction loads the file and opens its editor. Bitmap subtitles and extracting MKV font attachments are unsupported; install missing fonts separately.

**Burn in draft…** sends an immutable ASS snapshot into the existing video editor for export. Further edits, saves or closing the subtitle editor do not alter that snapshot; sending again updates it. Export tasks retain their snapshot and saved video projects embed it. This action does not directly replace the original video.

### 字幕格式与保存范围 / Subtitle formats and saving

| 格式 | 原格式编辑与保存 | 另存转换 |
|---|---|---|
| ASS | 保留脚本、样式及事件字段 | ASS、SRT、WebVTT |
| SSA | 保留 V4 样式、Marked、十进制颜色及旧对齐编号 | SSA、ASS、SRT、WebVTT |
| SRT | 保留文字和毫秒时间 | SRT、ASS、WebVTT |
| WebVTT | 保留文件头、STYLE／REGION／NOTE、cue 标识、时间设置及原始文本标签 | WebVTT、ASS、SRT |

加载时优先按内容识别以上四种格式，文件后缀用于无法明确识别时的辅助判断；在加载对话框中可选择所有文件。保存当前文件保持实际识别格式，不因后缀不匹配而暗中转换；另存的默认文件名使用实际格式后缀。其他格式转为旧版 SSA 暂不支持，导入 LRC／TTML／SAMI／MicroDVD 及图像字幕 OCR 也尚未实现。

WebVTT 的 cue 标识与时间行设置可在属性区编辑。修改文字或时间不删除其 CSS、区域或备注；原时间未改时保留短时间写法及时间行格式。拆分／复制出来的新 cue 不沿用旧标识，时间设置仍保留。WebVTT／SRT 中输入的字面 `\N` 按普通文字保存，真实换行仍为文本换行。

WebVTT 原格式保存与预览效果不同：当前 ASS 播放管线仅近似呈现文字和常用强调，不完整还原 CSS、REGION、定位、说话人和逐词时间效果。转为 ASS／SRT 时先提示这些信息的损失，不悄悄覆盖源文件；转成 WebVTT 时，SRT 的字体／删除线等非通用标签会移除并保留文字，相关情况提示损失。SSA 预览将旧对齐编号映射成相同方位，保留写回原编号；描边和阴影共用 BackColour，TertiaryColour 原值保留，AlphaLevel 及阴影透明度按 SSA／libass 兼容规则预览。

同目录字幕发现扩展到 ASS／SSA／SRT／WebVTT；精确同名只有一份时优先加载，存在多种精确同名格式而无法唯一匹配时由下拉菜单手动选择。播放菜单同时保留“提取字幕（ASS）”和“按原格式提取字幕”。后者对内嵌 ASS、SRT 和 WebVTT 使用编码复制；ASS／SSA 家族的流以 ASS 封装提取，但读取时识别实际 V4／V4+ 结构。MP4 mov_text 等当前没有已支持独立原格式的轨道禁用原格式提取，可使用默认 ASS。提取不恢复容器／上游已经丢弃的 WebVTT 全局样式或备注，也不提取字体附件。

| Format | Native editing/saving | Save-as conversion |
|---|---|---|
| ASS | Retains script, styles and event fields | ASS, SRT, WebVTT |
| SSA | Retains V4 styles, Marked, decimal colors and legacy alignment | SSA, ASS, SRT, WebVTT |
| SRT | Text and millisecond timing | SRT, ASS, WebVTT |
| WebVTT | Header, STYLE/REGION/NOTE, cue ids/settings and original text tags | WebVTT, ASS, SRT |

Loading identifies these formats from content before using the extension as fallback; the dialog also allows all files. Saving the current file retains its detected format despite a mismatched extension; Save as defaults to the detected format's extension. Converting other formats into legacy SSA, importing LRC/TTML/SAMI/MicroDVD and bitmap OCR remain unsupported.

WebVTT cue identifiers and timing settings have editable fields. Text/timing edits retain CSS, regions and notes; unchanged timing keeps original shorthand and spacing. Split/duplicated cues clear the copied identifier while keeping settings. Literal `\N` in WebVTT/SRT is saved as text rather than turned into a newline.

Native WebVTT preservation does not imply browser-equivalent rendering. The ASS preview provides text/basic emphasis without fully reproducing CSS, REGION, placement, voices or word timing. Conversions warn before losing source features and preserve the source file. SRT font/strikeout markup unsupported by WebVTT is removed while retaining text, with a loss warning. SSA preview maps old alignment codes, uses shared BackColour for outline/shadow, preserves TertiaryColour on disk and follows SSA/libass AlphaLevel/shadow compatibility.

Sidecar discovery now includes all four formats. A unique exact-name file takes priority; ambiguous exact-name formats require manual selection unless language matching is unique. The menu retains default ASS extraction and adds original-format extraction. ASS-family, SRT and WebVTT codecs copy without transcoding; ASS-family streams use ASS packaging and their actual V4/V4+ structure is detected when loaded. Unsupported standalone codecs such as mov_text disable original-format extraction but can convert to ASS. Extraction cannot restore global WebVTT metadata already discarded upstream or recover font attachments.

Format references: [WebVTT specification](https://www.w3.org/TR/webvtt1/) and [libass SSA compatibility handling](https://github.com/libass/libass/blob/master/libass/ass.c).

### 字幕编辑的选中与固定工具栏 / Subtitle selection and fixed controls

- 列表和时间轴共用选中状态：单击列表字幕会高亮对应时间轴字幕，并在需要时横向定位、滚动到对应重叠行；单击时间轴字幕会选中并滚动显示对应列表行。若当前查找条件隐藏了该字幕，会清除查找条件再显示。Ctrl 可添加／取消多选，两边同步；取消最后一项后不保留隐藏的当前选中。
- 单击只选中，不改变视频播放位置。双击列表字幕会跳到该句起点，同时显示对应时间轴范围；双击时间轴字幕同样定位视频。浏览定位保留时间轴缩放，并在视频首尾钳制范围。编辑窗口初始选中当前时间命中的字幕或邻近下一句。
- 开启跟随播放时，在播放进入另一条字幕时同步两边选中及列表浏览，时间轴可保留手动浏览范围；多选和文字输入期间不抢占手动选择。手动选中不会在同一句播放期间被逐帧覆盖。
- 音量使用与普通视频播放相同的按钮和竖向滑条弹窗，按钮可静音／恢复。当前时间／总时长紧接音轨按钮，与播放控件同排；窄窗口可截短显示，悬停查看全文。
- “选中字幕批量平移”的毫秒值、提前和延后按钮固定在列表工具栏的“跟随播放”后方，不在右侧滚动属性中。没有选中字幕时禁用；窄窗口可在工具栏内换行，字幕列表本体仍单独滚动。

- The list and timeline share selection. Clicking a list row highlights/reveals its cue horizontally and in overlapping lanes; clicking a timeline cue selects and scrolls to its list row. A search hiding that cue is cleared. Ctrl toggles multiple selection in both views; deselecting the last cue leaves no hidden active selection.
- Single-click selects without seeking video. Double-click seeks to the cue start and reveals its timeline range. Navigation preserves timeline zoom and clamps at video boundaries. A new editor selects the cue at the current position or the nearby next cue.
- Follow playback synchronizes selection and list navigation when entering another cue; the timeline can retain its manually browsed range. Multiple selection and text input keep priority; manual selection is not overwritten every frame during the same playing cue.
- Volume reuses normal playback's button and vertical popup, including mute/restore. Current/total time follows the audio-track menu in the same row, with truncation and a full hover label when narrow.
- Selected-cue shift amount and earlier/later buttons remain in the fixed list toolbar after Follow playback, outside the scrolling properties. They disable without selection and can wrap within the toolbar on narrow windows while the list itself scrolls separately.

### 编辑器独立统一预览样式 / Independent editor preview style

SRT／WebVTT 的顶部工具栏提供“统一预览样式”，用于调整字体、字号、颜色、描边、阴影、位置和边距；修改即时预览并自动保存，关闭保留，重置也即时生效。重复呼出聚焦已有窗口，不修改字幕文档，也不影响普通播放样式。

编辑器使用自己的 `subtitle_editor_preview_style.json`，与普通播放的 `subtitle_style.json` 分开；初始读取编辑器自己的配置或默认值，不复制普通播放偏好。应用后供其他没有未应用草稿的编辑器预览同步使用，重启后仍恢复。ASS／SSA 保留文档自身样式，不应用这套统一预览。编辑预览仅换行而不把原字幕拆成新的计时事件，字号和边距沿用字幕脚本单位。

这套设置只影响预览，不使字幕文档变为未保存状态，不改变原文、时间或文档样式；保存、另存转换及交给视频编辑器的草稿烧录快照仍按字幕文档生成，不自动烘入预览偏好。需要改变最终 ASS 样式时，应另存 ASS 后编辑文档样式。

交互按用户最终确认保持：单击列表字幕，选中并将对应字幕移入时间轴视野，保留缩放，不跳视频；双击在此基础上定位视频到该句起点。时间轴点击选中对应列表字幕。跟随播放可同步选中和列表浏览，不强制把手动浏览的时间轴拉回播放位置。

For SRT/WebVTT, Unified preview style edits font, size, color, outline, shadow, position and margins. Changes and Reset apply and save automatically; closing keeps them. Reopening focuses the existing window. The subtitle document and normal playback preferences remain separate.

The editor stores `subtitle_editor_preview_style.json` independently of normal playback's `subtitle_style.json`. It loads its own saved/default values, never copies normal playback preferences, and retains applied settings across restarts. Other editor previews without pending local changes receive applied values. ASS/SSA keep native document styles. Preview wrapping does not split source cues into new timed events; sizes/margins use subtitle script units.

Preview settings do not mark the subtitle document dirty or alter its text, timing or styles. Save, conversion and burn-in draft handoff still derive from the document, without automatically baking preview preferences. To change final ASS styling, save as ASS and edit document styles.

Final interaction: single-clicking a list cue selects/reveals it in the timeline at the existing zoom without seeking video; double-clicking seeks video to its start. Timeline clicks select the matching list cue. Follow playback may update selection/list navigation without forcing the manually browsed timeline back to playback.

## 录屏 / Screen recording

- 从“文件 → 录屏”进入，默认选择指定区域。十字光标悬停吸附可见窗口，左键单击确认；按住左键拖动则创建矩形，松开确认。右键取消本次选择并恢复原区域；录制前按 Esc 会关闭区域与整个工具条，包括正在画框和已经确认的状态。拖动超过系统容差（至少 4 个物理像素）后暂停吸附，支持四方向与负坐标，最小 16×16，限制在虚拟桌面范围内。
- 确认后，鼠标进入区域内部显示四向移动箭头，按住左键可整体移动区域而不改变尺寸。四角手柄同时改变宽高，上下边中点只改高度，左右边中点只改宽度；上边中段仍可移动，Ctrl+拖动上边调整顶部。拖动、缩放和输入数值保持同步。来源窗口随后移动不会自动跟随区域。
- 工具条采用与主程序相同的界面控件和主题：区域／屏幕选择后是圆圈十字“重新选择区域”，再后是主窗口同款设置图标，然后 X、Y、`宽 × 高 px`、红圆开始／方块停止和 × 退出。设置图标打开独立录屏设置窗口，记录参数与快捷键。单屏显示全屏，多屏提供各屏及全部屏幕。工具条优先置于选区下方，不足时尝试上方和左右，避开屏幕外、多屏空隙及任务栏；没有外围空间时才放入屏幕内。
- 设置包含 1–60 fps、质量、MKV／MP4、鼠标指针、开始前最小化、两个快捷键，以及独立的录屏历史上限（20–50 条，默认 20），可用数值框或同款设置滑条调整。保存跨重启记住，取消放弃未保存修改。默认停止 Ctrl+Shift+F9，进入指定区域 Ctrl+Shift+F8，可通过 Ctrl／Alt／Shift 与功能键或字母数字修改；F12 保留，字母／数字需 Ctrl 或 Alt，两个操作不能相同。系统注册检查全局占用，其他程序的局部快捷键仍可能相同。
- 点击开始先检查 FFmpeg／FFprobe；缺失列出组件，确定后打开第三方支持，不自动下载安装。通过检查后写入系统配置的用户下载目录，以 `recording-<纳秒时间戳>.mkv/mp4` 命名，不弹保存对话框、不覆盖已有文件。录制区域中央显示大数字 3→2→1，使用加粗、圆润的矢量笔画并在圆圈内居中；窗口就绪后才开始三秒准备，结束时关闭数字窗口；可以用停止按钮或配置的停止快捷键取消。倒计时窗口无法就绪时保留错误提示与日志。
- 工具条显示停止快捷键、时间与文件体积。全屏／全部屏幕开始后隐藏，区域录制保留停止按钮；录制时区域、参数及快捷键锁定，线框与区域内部不拦截鼠标。结束后恢复工具条，下方显示本次视频地址及编辑／打开目录按钮，绿框继续保持鼠标穿透，可以操作框内软件；点击圆圈十字“重新选择区域”后才恢复线框拖动及手柄缩放。工具条坐标输入仍可使用，修改数值不会重新拦截框内鼠标。不提供“完成”，用 × 退出。录制中 × 会先正常收尾再退出；Esc 不用于中止正在进行的录制。
- 重新进入录屏或重新选区时，不在下方展示上次的保存结果。工具条“历史记录”打开独立录屏历史窗口，与主程序“最近打开”分开保存和计数，按成功录制顺序保留最新记录。选中存在的文件可进入视频编辑或打开目录；不存在的标红并禁用这两个操作。红色“移除记录”只移除条目，任何情况下都不删除视频文件；调整上限淘汰旧记录也不删除视频。
- 选区、倒计时和启动准备时显示绿框，实际开始录制后变为红框；点击停止、使用停止快捷键或异常结束后恢复绿框。停止后仍保持鼠标穿透，再次选区才恢复调整。
- 录屏线框、选区交互层、工具条和屏幕选择菜单均设置捕获排除，要求 Windows 10 2004+；设置失败禁止开始。实际输出仍需在目标捕获环境核对。可录制默认播放设备的系统声音和选定麦克风，暂停续录暂未支持；受保护画面、独占全屏、安全桌面与远程／特殊合成环境不保证兼容。
- English: Open File → Screen recording to select a region. The crosshair snaps to visible windows; click to confirm or hold the left button to draw a rectangle and release. Right-click cancels the current selection; before recording, Esc closes both region and toolbar, whether drawing or already confirmed. Movement beyond the system tolerance (at least four physical pixels) switches to drawing. All directions and negative origins are supported, with a 16×16 minimum inside the virtual desktop.
- Inside a confirmed region the pointer becomes a four-way move cursor; left-drag to move without resizing. Corner handles change both dimensions, top/bottom middle handles change height, left/right middle handles change width. The top middle segment still moves the region; Ctrl+drag the top edge adjusts upward. Fields and geometry stay synchronized. The region does not follow subsequent movement of its original window.
- The toolbar uses the app’s controls/theme: screen selector, circled cross to reselect, the same settings icon as the main window, X/Y, width × height px, red start circle/stop square and × close. Settings opens separately. Choose Fullscreen for one monitor or individual/all screens for multiple monitors. Placement prefers below, then above or beside the region within monitor work areas, falling inside a screen only if no outside space exists.
- Settings retain 1–60 fps, quality, MKV/MP4, pointer capture, minimization, two shortcuts and a separate recording history limit (20–50, default 20), adjusted with a number field or the standard settings slider. Save persists across restarts; Cancel discards unsaved edits. Default shortcuts are Ctrl+Shift+F9 to stop and Ctrl+Shift+F8 to select a region. Configure Ctrl/Alt/Shift with function keys or letters/digits; F12 is reserved and letters/digits require Ctrl or Alt. Bindings must differ. Registration detects global conflicts but cannot detect another app’s local shortcuts.
- Start checks FFmpeg/FFprobe; confirming missing components opens Third-party Support without automatically downloading. Output uses the configured Downloads folder and nanosecond timestamp filenames, without a save dialog or overwriting. Large 3→2→1 digits appear at the recording area's center, using bold, rounded vector strokes centered inside the circle; the three-second preparation starts once the window is ready, and the digits close when it ends. Cancel with Stop or its shortcut. If the countdown window cannot become ready, an error message and log are retained.
- The toolbar shows the stop shortcut, elapsed time and file size. Fullscreen/all-screen recording hides it; region recording retains Stop. Recording locks geometry/settings/shortcuts and makes the border/interior click-through. Completion restores the toolbar and shows the current output path plus editor/folder actions below it. The green frame remains click-through so you can operate the software beneath it; use the crosshair-in-a-circle button to select a region again and restore frame dragging and resize handles. Toolbar coordinate fields remain available, and changing them does not restore mouse interception. There is no Done button; × exits, gracefully finalizing first if recording. Esc does not stop an active recording.
- Reopening recording or selecting a new region hides the previous completion result. History opens a separate recording history window, with storage/count independent of Recent files. It keeps the newest successful recordings. Select an existing file to edit or open its folder. Missing files appear red and disable these actions. The red Remove entry button only removes metadata; it never deletes a video. Trimming to a new limit likewise keeps all video files.
- The frame is green during selection, countdown and startup, and turns red when recording actually begins. Stop, the stop shortcut or an error restores green. It remains click-through after stopping until you select a region again.
- Border, selection interaction layer, toolbar and screen menu use capture exclusion, requiring Windows 10 version 2004+. Failure disables starting; recorded output still needs checking in the target environment. Record system audio from the default playback device, a selected microphone, or both. Pause and resume are unavailable. Protected content, exclusive fullscreen, secure desktops and remote/unusual composition environments are not guaranteed compatible.

- 单摄像头预览的画面边框标识实际录入范围。横向或竖向切换后，预览与成片使用同一裁切，边框外的窗口底色不会录入。画中画预览按所选屏幕的比例显示合成结果。
- 在录制来源菜单选择「摄像头画中画」，默认录主屏。独立实时预览会直接打开。在预览窗口下方可切换录制屏幕，也可拖动摄像头区域或右下角手柄设置位置和大小。录制中锁定屏幕，摄像头画面仍可移动。
- 工具条按录制设置显示扬声器和麦克风图标，可在录制前或录制中分别临时静音。两项都启用时保存为一条混合音轨。
- 排查掉帧或音画偏差时，可在录制前开启「录制诊断」。成片旁的同名 `.diagnostics` 文件夹会保存 `timestamps.log`，以及已启用音源的混音前 WAV。WAV 包含倒计时预热阶段。此选项默认关闭。
- 工具条输入框和标准下拉框保持较矮并与图标垂直居中；停止提示简写为“停止: 快捷键”，使用正常字号。保存结果紧接工具条，不加分割线。透明圆角及投影由程序绘制。
- Select Camera picture-in-picture in the recording source menu to open the live preview. The primary screen is selected by default. Choose a display below the preview, then drag the camera or its lower-right handle to position or resize it. You can still move the camera while recording.
- The toolbar shows the configured speaker and microphone controls. Each can be muted before or during recording. When both sources are enabled, they are mixed into one audio track.
- To investigate dropped frames or audio sync, enable Recording diagnostics before starting. The matching `.diagnostics` folder beside the video contains `timestamps.log` and a pre-mix WAV file for each enabled audio source. The WAV files include the countdown warmup. Diagnostics are off by default.
- Compact fields and the standard dropdown are vertically centered beside icons. Stop/status text uses the normal font size; saved results follow directly without a divider. Rounded transparent corners and shadows are drawn by the app.

- 工具条按第一排控件实际宽度自动收紧，关闭图标直接绘制圆头矢量交叉线，适应当前显示缩放。长保存路径在原宽度内横向浏览。
- The toolbar fits the actual width of its first row. Close uses directly drawn vector strokes with rounded ends at the current display scale. Long saved paths scroll horizontally within that width.

## 错误日志 / Error log

- TVBox 联网故障会自动记录。遇到问题时记下大致时间和当时的操作，恢复播放或重启后也可查看。在出问题的电脑上打开 `%APPDATA%\UnityYAMLViewer`，尽早保留 `error.log` 和存在时的 `error.log.1`。反馈时只需提供故障前后包含 `[tvbox/network]` 的行。同一请求的失败、探测与重试可按 `req` 关联，订阅进程事件可按 `node` 和本地端口关联。其他模块日志可能包含私人文件路径。
- TVBox records connection failures automatically. Note the approximate time and what you were doing. You can check the log after playback resumes or the app restarts. On the affected PC, open `%APPDATA%\UnityYAMLViewer` and keep `error.log` and any `error.log.1` before they rotate. Share only the lines marked `[tvbox/network]` around the incident. Match failures, probes and retries by `req`, and process events by `node` and local port. Other modules may log private file paths.

- 共用日志为 `%APPDATA%\UnityYAMLViewer\error.log`，UTF-8。每条带本机时间、软件版本、进程及模块；达到约 2 MiB 时轮换为 `error.log.1`，只保留一份旧日志。可用于检查录屏阶段、后台任务失败、运行库通过标准日志接口报告的警告／错误及程序 panic。
- 录屏错误弹窗置顶并保留至手动关闭，可复制详情或点击“打开日志”；关闭详情后，工具条仍保留简短错误及“查看错误详情”。日志记录声音开关／设备格式、失败接口及错误码、FFmpeg 参数／退出状态／错误输出和目标文件状态，不记录音视频内容。写入日志失败时保留原始录屏错误并提示写入失败。
- Shared diagnostics are saved as UTF-8 at `%APPDATA%\UnityYAMLViewer\error.log`, with local timestamps, app version, process and module. At roughly 2 MiB, the log rotates to `error.log.1`, retaining one previous file. It covers recording stages, failed background tasks, warnings/errors reported through the runtime logging interface, and Rust panics.
- Recording errors remain in an always-on-top dialog until dismissed, with Copy error and Open log actions. The toolbar retains a short error and a details button. Diagnostics include audio mode/format, failed API/error code, FFmpeg arguments/exit status/stderr and output-file status, without audio/video content. Log-write failure preserves the original recording error and adds a write-failure message.

- 字幕编辑时间轴下方使用与视频编辑相同的圆角比例滑块：长度代表当前可见时间范围，拖动滑块平移视野，点击空白轨道将滑块移到该处；不改变播放位置。原蓝色填充和条内时间文字移除，波形与浏览条之间仍保留间距。
- The subtitle timeline uses the same rounded proportional pan thumb as video editing. Its length represents the visible time range; dragging pans the view and clicking the empty track centers the thumb there, without seeking playback. The blue fill and in-bar time text are removed, with spacing retained beneath the waveform.


## 绘Tile

从“文件 → 绘Tile”新建空白工程，或从图片工具栏打开并导入当前图片；.uytile 文件通过打开文件、拖入或启动参数先进入主窗口工程预览标签，点击“绘Tile”再进入编辑窗口。工程以 JSON 编码保存全部 Tile 像素、循环排列、地面尺寸和模式，PNG 可导出当前格或按行列拆分全部格的可见图层合成结果。

调整已有 Tile 时，在“设置 → 画布尺寸”输入单格宽高，点击“修改尺寸”。确认框显示对齐后的实际尺寸。所有格子、图层、蒙版和工程素材均以中心为基准，缩小会裁边，扩大补透明，重复平铺的接缝可能改变。点“确定”应用，点“取消”保留当前工程。应用后可整体撤销，保存工程时写入文件。“新建空白”用于重建空白画布。

To resize an existing Tile canvas, enter the cell dimensions under Settings and click **Resize**. The confirmation shows the aligned dimensions. All cells, layers, masks and project materials resize around their centers. Shrinking crops the edges, expanding adds transparent space, and repeating seams may change. Confirm to apply or cancel to keep the current canvas. One undo restores the edit. Saving the project writes it to disk.

- 所有格子共享一套图层，尺寸相同，边长为 2–1024 的偶数；最多64格，每层最多16 MiB，全部图层像素最多32 MiB、最多32层。新建不同尺寸会重置 Tile 集合，可撤销。
- 在“设置 → 多 Tile”中选择 1–8 行列即可排列格子，默认 1×1。点击按行编号的 Slot 切换当前格。菱形的行列沿两条斜轴展开。
- 在“设置 → 拆分 Tile”中，1×1 显示整张图。选 2×2 后可预览切线，点击“应用拆分”才生成四个独立格。矩形沿水平和垂直方向切分，菱形沿两条斜轴等分。例如 64×32 的大菱形可切成四个 32×16 的小菱形，按原位置拼回。每格宽高须为偶数像素。普通像素层与蒙版逐层拆分，有可编辑文字或启用的 FX 时，按钮会明确显示“合并可见图层并拆分”。一次撤销可恢复拆分前的完整工程。
- 窗口为设置＋统一绘制区，设置独立滚动。Q切换有边界、W切换无边界，中心保留设置的循环单元，共享平移、倍率和工具；H或无边界旁定位图标回中心，倍率不变。可另开独立只读预览窗口。
- 平面模式提供 1–32 像素方形铅笔、橡皮及取色，默认开启边缘回绕。每个笔刷像素独立映射，跨斜边和角点的笔触、橡皮也会回到对边；单格编辑回到当前 Tile，多格按循环行列落到对应格。有边界关闭回绕后裁去外边界部分；无边界编辑重复副本会映射到中心对应格。
- 每格独立保存像素，最多 8×8 格；取消素材编号下拉和独立副本按钮。旧工程的共享格在打开时保留图像并分离，超出64张或16 MiB则拒绝打开，当前内容不变。Alt 临时取色。一笔涉及多个 Tile 时整体撤销／重做，历史像素预算为 32 MiB，超出时淘汰最旧记录。此像素笔刷替换 RGBA，不提供压感、柔边混色或写实笔刷。
- 高度 Tile 暂不开放新建和编辑；已有工程可只读预览，保留原像素、布局及高度参数，不自动转成平面工程。
- 平面菱形会遮罩并在 PNG 导出时清除菱形外像素；切回矩形前内存中原有外围像素仍保留。旧高度工程只读预览保留整张图片，以底部地面尺寸排列。
- 高度 Tile 的台面／侧面回落尚未验证，不提供绘制或回落保证，也不支持自动判断建筑结构。
- 很小的 Tile 或极端高度比例会自动放大预览；绘制范围最多前后各 32 排、左右各 32 格，极端比例可能无法填满视区。项目为未压缩 JSON，读取上限256 MiB，新保存工程格式为5，兼容读取格式1–4。旧程序不能读取格式5。
- 请保存 .uytile 以保留多 Tile 排列；另存 PNG 不覆盖入口源图片。窗口有未保存内容时关闭会提示，打开其他工程前也可先保存；前一个内容可在本次会话中通过撤销找回。

独立 Photoshop UXP 插件的加载方法与当前限制见 plugins/photoshop-isometric-tile/README.md；绘画由 Photoshop 完成，插件提供循环预览、切片和收笔后的当前层回落。

插件菜单提供“Tile 设置”和“Tile 预览”两个面板。设置中的“打开预览”用于显示独立预览，预览顶部的“打开设置”可返回设置。首次打开可能被PS放入同一停靠组，可拖动预览标签到画布外或另一屏幕，再独立调整大小；设置收起不停止预览更新。关闭使用面板自身的 ×，UXP没有脚本关闭面板接口。设置面板建议280×700，最小240×320，可由用户调整大小，内容超出时纵向滚动；预览最小360×320、建议浮动900×700，仍可自由调整。实际停靠位置、面板尺寸及宿主缩放手柄显示由PS及已保存的工作区决定。

The plugin menu provides separate Tile Settings and Tile Preview panels. Open Preview shows the preview, and Open Settings returns to the controls. Photoshop may initially group the panels; drag the preview tab out or onto another monitor to float and resize it independently. Collapsing settings does not stop live preview. Close panels with their native × controls; UXP has no programmatic close-panel API. Settings are resizable with a 240×320 minimum and 280×700 preferred size, with vertical scrolling; preview remains resizable, with a 360×320 minimum and 900×700 preferred floating size. Photoshop and its saved workspace control actual placement, dimensions and native resize-grip visibility.

Photoshop 单文档模式可启用子组联动回落：按总格数可整除的列／行数分组，点选 Slot 定位子组；同位子组的边界变化联动，保证重复拼接连续。错位循环预览可用于单文档和多文档模式，只改变预览排列，不修改绘画或导出。

错位预览设置位于独立预览面板顶部，与辅助网格和背景设置排在一行。选择错位模式后，列／行偏移格数在同一行显示，第二行显示简短说明；选“不偏移”隐藏偏移参数和说明。窗口较窄时可横向滚动这一排设置。偏移是整组宽高的整数倍时外观不变，转换为单文档仍按原Slot排列。

Staggered preview controls share the top row of the separate preview panel with grid and background settings. Enabling staggering reveals column/row offsets in that row and a short explanation below it. No Offset hides both parameters and guidance. Narrow panels allow horizontal scrolling of the settings row. Offsets equal to whole repeat dimensions leave the appearance unchanged; single-document conversion retains the original Slot layout.

PS 单文档画布可大于 Tile 区域。区域宽高为单格宽高×（行数＋列数）÷2，默认1×1；例如2×2、单格128×64占256×128区域，放在1024×512画布时左上角为(384,192)。预览、逐格PNG与回落都以此中心区域定位；新建文档仍使用最小尺寸，需要更大空间时可在PS中以中心为锚点扩展画布。奇数余量按整数像素居中，左右／上下留白至多相差1像素。不要单独移动辅助网格；画布任何一边小于区域时会报错。

回落只读写当前选中的普通像素图层，其他图层不会被搬移。依次选中绘画层点击“绑定当前图层”可累计绑定；选中已绑定层时显示“解绑当前图层”，解绑只移除这一层。A和B都绑定后，在两层间切换均可自动回落，未绑定的参考层不会触发。参考层仍可锁定以避免误画。绑定即启用该层自动回落，解绑即停止该层，其他已绑定层不受影响；手动回落不受名单限制。普通回落会处理当前层已有的越界像素，不区分参考内容。预览与切片仍取中心区域内的可见图层合成画面。

In Photoshop single-document mode, the canvas may be larger than the Tile area. Preview, slicing and wrapping use a pixel-aligned region at the canvas center. Wrapping modifies only the selected editable pixel layer. Bind drawing layers individually: the list accumulates, switching between bound layers continues automatic wrapping, and unbinding removes only the current layer. Unbound reference layers are ignored by automatic wrapping. Pausing retains the list; manual wrapping still operates on the current layer. Preview and export use the visible composite within the central region.

标题下的“加载当前打开文档”会打开独立预览并重新读取画面，不改变图层绑定；多文档模式仍读取已绑定的 Slot。没有打开文档时，右侧提示打开或新建文档，并禁用“扩展文档”；关闭最后一个文档会清除旧预览。预览显示时默认每300ms检查文档变化并按需读取；不再提供自动更新开关。未打开、关闭或收起预览时不读取预览像素，重新打开时显示当前画面；只收起设置不影响已显示的预览。此规则不停止已绑定图层的自动回落。

1×1 时省略 Slot 选择、当前格坐标和坐标显示开关，默认使用唯一格，预览不显示坐标标签。多格时恢复这些控件，坐标默认关闭，可手动开启；临时切回1×1不会清除多格时的显示偏好。导出、绑定与回落操作仍可使用。

单文档的“导出选中格 PNG”和“导出全部格 PNG”集中在 Slot 区域，紧接坐标显示开关，位于回落设置之前；1×1 时仍显示导出按钮。

图层绑定区依次显示当前绑定信息、绑定／解绑当前图层按钮、子组＋整体回落开关。子组参数紧跟其开关展开，绑定方式和回落行为不因排列改变。

自动回落随绑定图层生效，无全局开关。不重复显示普通等待、历史检测和自动检查次数；当前绑定信息与标题下红色错误仍保留。

“文档设置”可手动展开／收起，集中模式选择、单格尺寸、行列、2×2／3×3／4×4预设以及新建／扩展。收起后 Slot 和导出仍可操作。“新建文档”默认添加锁定的正片叠底辅助网格。扩展时保持单格宽高不变，增加行列后点“扩展文档”：原1,1仍为1,1，其他旧格也保留编号；不复制旧画面填充新格。文档需保留一个位于顶层的原辅助网格，不支持用扩展减少行列或改变单格尺寸。

扩展保留原画布与旧网格之间的四周余量，画布宽高增加新旧网格包围尺寸之差；新增行对应左侧补边、新增列对应右侧补边，二者都增加底部空间。原图层随画布补边整体平移，像素不缩放、图层ID与绑定保留，辅助网格重新生成并置顶锁定。已有更大画布同样按增量扩大，不会裁去参考内容；参考图不会被识别或自动重新排布。整个扩展可在PS撤销一步，失败时回滚尺寸和网格。

扩展无需手动解锁辅助网格；完成后恢复原图层选择，绘画层和参考层保持原锁定状态。新建／扩展按钮下方显示操作结果，扩展失败时标红并注明失败步骤。

绑定只在本次插件会话内保留，一个工作文档可以绑定多个图层；切换其他文档暂停，在另一文档主动绑定会更换工作文档。重开同一完整路径文件时，仅同一图层ID恢复，重命名不影响、复制图层不会继承绑定；ID改变需重新点击绑定。收起或关闭单个面板不主动清空名单，插件运行期间自动回落继续检测；退出／重载整个插件才清空名单。

Load Current Open Document below the heading opens the separate preview and reloads the image without changing layer bindings; multi-document mode continues to read its bound Slots. With no open document, the preview prompts you to open or create one and Expand is disabled. Closing the last document clears the old preview. While visible, the preview checks for document changes every 300ms and reads changed images as needed; there is no automatic-update toggle. An unopened, closed or collapsed preview does not read preview pixels; reopening shows the current image. Collapsing only settings leaves a visible preview running. Automatic wrapping on bound layers remains independent.

For 1×1 grids, Slot selection, current-cell coordinates and the label toggle are hidden; the only cell is selected automatically and no preview labels are shown. Larger grids restore these controls with labels off by default. Temporarily switching to 1×1 retains the label preference for larger grids. Export, binding and wrapping remain available.

In single-document mode, Export Selected Cell PNG and Export All Cells PNG are grouped with Slots, directly below the coordinate toggle and before wrap settings. Export buttons remain visible for 1×1 grids.

The layer binding area shows binding status, Bind/Unbind Current Layer, Auto-wrap and Subgroup + Overall Wrap in that order. Subgroup parameters expand immediately below their switch. Binding and wrapping behavior remain unchanged.

Enabling auto-wrap uses the existing operation message to state that it applies only to bound layers. Duplicate guidance, normal waiting messages, history detection and automatic check counts are no longer shown below the switches. Binding status and red errors remain visible.

Document Settings can be collapsed and contains mode selection, tile dimensions, grid size, presets and New/Expand actions. Slot selection and export remain available when it is collapsed. New documents include a locked Multiply guide. Expand increases row/column counts without changing tile dimensions: existing slots retain their coordinates and new slots are not filled with copies. The canvas grows by the grid size difference, preserving its previous margins; existing layers shift with the added canvas, without resampling or losing layer bindings. Reference images are retained but not automatically rearranged. Expansion requires the original top-level guide, supports one-step undo and rolls back on failure. Bindings and automatic wrapping survive collapsing individual panels while the plugin runs; exiting or reloading the plugin clears them. Switching the working document requires an explicit bind, and reopened files only restore matching layer IDs.

You do not need to unlock the guide manually before expanding. The original layer selection is restored, and drawing/reference layers retain their locks. Results appear below New/Expand; expansion errors are red and identify the failed step.

### 像素 Tile 快捷键

V 移动（默认，左键拖动画布）、B 画笔、I 取色、E 橡皮、U 矩形轮廓、G 区域／透明底色填充；图标互斥选中，悬停显示快捷键。Ctrl+Z 撤销、Ctrl+Y 重做。[ 缩小笔宽、] 增大笔宽，每次 1 像素，范围 1–32；文本输入时不触发。绘制区支持空格＋左键、右键及中键拖动画布。工程保存和打开位于设置顶部。

填充按四邻域替换点击位置连通的相同 RGBA，不覆盖断开的同色部分；点击透明区域时，Alpha 为 0 的像素视为同类，不要求闭合，并以当前格子范围为界，不跨循环边界。逻辑范围最多 4194304 像素。框画和填充仅适用于平面模式。

点击像素 Tile 工具栏色块可打开独立拾色窗口，使用 RGB／HSV、六位 HEX（可加 #）及 Alpha 调整绘制颜色。工具栏 Alpha 滑条范围为 0–100%，0% 完全透明、100% 完全不透明；修改会同步到拾色窗口。“恢复原始颜色”恢复打开拾色窗口时的颜色。

### 像素 Tile 图层与拆分导出

单格与多格均由 BaseLayer 承载底图，上方可添加透明绘画层。图层列表按从上到下的显示顺序排列，提供当前格缩略图；点击名称或缩略图选中，拖拽图层名称排序，右侧锁开关用于锁定／解锁。圆点切换显隐，+ 新建透明层。右键图层名称可重命名或删除；锁定层须先解锁才能删除；删除最后一个普通绘画层会自动补一个透明、可编辑的普通图层。

绘制、橡皮和回绕仅作用于当前可见且未锁定层，橡皮不会擦除下方底图。图层对整组格子生效。从素材库可把素材填入选中格的 BaseLayer。清空选中图层会清除该层全部格子的像素，新建空白会重建画布，两项均可撤销。预览与 PNG 均按可见图层、混合模式、不透明度和蒙版合成。

在“多 Tile”中，选好 Slot 后，其下方的“导入当前图片”会将图片居中放入该格的 BaseLayer，保留上方图层和其他格子，“导出当前格 PNG”保存该格的可见图层。1×1 时使用“另存 PNG”。有多个格子时，下方另有两个导出按钮。

- **拆分导出全部格 PNG** 选择文件夹后每格保存一张图。3×3 会得到 9 张 PNG，文件名如 `tile_r01_c01.png`。已有同名文件时会提示选择其他文件夹。
- **合并导出 PNG** 按实际排列将整组保存为一张原始像素尺寸的透明 PNG。矩形按行列拼接，菱形和六边形沿各自的格轴拼接。PNG 中只包含可见图层的合成结果，预览背景、网格和编号不会写入。保存图层和排列请使用 `.uytile` 工程。

Below the selected slot, **Import current image** replaces that cell's BaseLayer image and preserves the other layers and cells. **Export current cell PNG** saves that cell alone. A 1×1 layout offers **Save as PNG**. Larger layouts also offer **Export all cells** for one PNG per cell, and **Export merged PNG** for one transparent image of the entire arrangement at native resolution. The merged file preserves rectangular, diamond and hexagonal placement and omits the preview background, grid and labels. Save a `.uytile` project to keep layers editable.

### 像素 Tile 工具栏与背景

绘制工具位于绘制区左上角的竖向悬浮栏：V移动（默认，左键拖动画布）、B画笔、I取色、E橡皮、K框画、L直线、G区域／透明底色填充。直线在按下处起笔、拖动预览、松开完成，使用当前笔宽／颜色／Alpha并支持平面边缘回绕和整笔撤销；带高度模式不启用直线、框画与填充。工具栏点击不会穿透到画布落笔。

颜色和Alpha保留在绘制区顶部，笔宽提供不同大小方框快捷选项（1／4／8／16／32）及1–32滑条和数值，仍支持[／]调节。图层下方可选择透明棋盘格或自定义背景，色块与HEX可改色，同步绘制区、循环预览及独立预览；背景仅用于显示，不写入PNG，保存在.uytile工程中。

图层最左侧眼睛按钮用于显示／隐藏：睁眼为可见、划线眼睛为隐藏；隐藏会同步改变绘制区、预览及PNG合成，但保留该层像素。图层名称单击选中、拖拽排序，不再显示独立手柄。

### 像素 Tile 中的 Photoshop 插件入口 / Photoshop plugin entry in Pixel Tile

展开 Photoshop 插件区域，点击“检查 PS 插件更新”才会联网，两次查询至少间隔 60 秒。比较的是本程序已下载且校验有效的安装包版本；本地记录读取失败、文件缺失或损坏时按未下载处理，不使用 PS 已部署版本。与远端相同或更高时不再提供下载。

点击“下载并打开安装器”后，程序下载并核验附件大小与 SHA-256，再打开安装器；是否安装／更新由用户决定，操作前关闭 Photoshop。完成后显示安装包完整路径，可再次打开安装器或打开所在目录并定位文件。手动下载入口保留；手动下载到其他位置的 EXE 不自动纳入本程序下载记录。下载失败可重试，版本查询失败可稍后重试或手动下载。

Only Check PS Plugin Updates accesses the network for version checks, at least 60 seconds apart. It compares the valid installer previously downloaded by this app with the remote release, rather than Photoshop’s deployed plugin. Missing, unreadable or corrupt downloads count as absent; equal or newer local versions do not offer another download.

Download and Open Installer downloads and verifies the attachment size and SHA-256, then launches the installer. You decide whether to install or update; close Photoshop first. The full installer path and buttons to reopen it or reveal it in its folder remain available. Manual downloads are also available; installers saved elsewhere are not automatically tracked. Failed operations can be retried.

Pixel Tile starts with Move (V), placed above Brush in the floating toolbar. Drag with the left mouse button to pan the drawing canvas without changing pixels; press B to draw. Move also prevents painting in the editable repeat preview. Existing Space+left, right-button and middle-button panning remains available.

Fill (G) replaces connected matching RGBA pixels, including regions touching the tile boundary; disconnected matching regions remain unchanged. Clicking transparent pixels fills connected empty space up to the diamond or rectangle boundary, even without a closed outline; hidden RGB in fully transparent pixels is ignored. Existing colored pixels and pixels outside the tile remain unchanged. Fill applies to the active editable layer and supports undo.

### 数位板拖拽缩放 / Pen drag zoom

像素 Tile 悬浮工具栏底部提供“缩放（Z）”。选中后，在绘制区落笔／按住左键，以落点为中心向左拖缩小、向右拖放大，松开结束；竖向移动不影响缩放。范围为 0.25–64 倍，不落笔、不产生图像撤销记录。单独按 Z 切换缩放，Ctrl+Z 仍撤销；文本输入时不抢快捷键。原滚轮和临时平移保留，循环预览中不会误画。

Select Zoom (Z) at the bottom of the Pixel Tile toolbar. Press the pen or hold the left mouse button in the drawing area, drag left to zoom out or right to zoom in around the initial contact point, then release. Vertical movement has no effect. Zoom ranges from 0.25× to 64× and does not edit pixels or create undo entries. Ctrl+Z still undoes; text editing keeps its shortcuts. Wheel zoom and temporary panning remain available; Zoom does not paint in the repeat preview.

循环预览支持 V＋左键拖动，或空格＋左键／中键／右键临时平移，视图独立于绘制区。移动后仍可切换绘制工具，在停靠预览中直接绘制，笔迹与预览图像对齐。独立预览保持只读并支持平移，视图位置不写入工程。

Pan the repeat preview with Move (V) and left drag, or temporarily with Space+left, middle or right drag. Its view is independent of the drawing area. Switch back to a painting tool to draw directly in the docked preview after panning. Detached previews remain read-only and support panning. View offsets are not saved in projects.

缩放工具 Z 也支持循环预览：在预览内落笔后左拖缩小、右拖放大，以落点为中心，顶部缩放数值同步变化；预览保持独立的 0.25–8 倍缩放范围。独立只读预览也能调整视图。

Zoom (Z) also works in repeat previews: press and drag left to zoom out or right to zoom in around the initial contact. The preview zoom value updates independently within 0.25×–8×. Detached read-only previews also support this view adjustment.

PS 安装包下载失败时，展开默认收起的“下载详情”，可查看失败阶段、HTTP 状态／限流信息、校验及底层错误，并复制详情用于排查。获取附件信息发生在文件进度之前，故进度为零也可能已有网络错误；这与 Release 显示标题无关。再次下载会开始新的详情记录。

If the PS installer download fails, expand Download Details to inspect the failing stage, HTTP status/rate limits, integrity checks and underlying errors. Copy Details copies the report. Attachment metadata is fetched before file progress begins, so an early failure may occur at zero bytes. Release display titles are not used for lookup. A new download starts a fresh report.

图层标题旁的加号图标新增图层，减号图标删除选中图层；锁定层需先解锁；删除最后一层自动补一个透明空层。名称左键拖动排序，右键打开删除／重命名菜单。删除可撤销。

Use the plus icon beside Layers to add a layer, or the minus icon to delete the selected layer. Unlock a layer before deleting it. Deleting the final layer automatically creates an editable transparent layer. Left-drag a layer name to reorder; right-click it for Delete/Rename. Deletion supports undo.

普通绘画层可以编辑或删除；导入图片放入固定BaseLayer，通过设置为空或导入素材更换。“清空选中图层”清除该层所有格子，其他图层不变；为空、锁定或隐藏时禁用。多格通过素材库向所选格填入素材；批量自动排列与全局素材库暂未支持。

Drawing layers are ordinary editable layers; both single- and multi-cell modes reserve BaseLayer for materials. Imported images go into BaseLayer and can be replaced or cleared through its material actions. Clear Selected Layer clears all its cells without changing other layers; it is disabled for empty, locked or hidden layers. Multi-cell material placement uses the project library and its dedicated BaseLayer. Batch arrangement and a global library are deferred.

### Tile 几何模式 / Tile geometry modes

工程按钮下可选矩形、菱形、六边形；六边形可选尖顶或平顶。画布宽高为外接矩形，斜边自动计算，可设置拉伸六边形。尖顶高度需为4的倍数，平顶宽度需为4的倍数，另一边仍为偶数；新建自动对齐，切换已有不兼容尺寸会提示先新建。接近正六边形时，尖顶宽约为高的0.866倍，平顶宽约为高的1.155倍。

两种六边形支持蜂窝循环、跨边绘制、透明底色填充、逐格PNG透明裁切与工程保存。切换模式不删除角落源像素，可撤销；六边形不支持带高度模式。工程格式5保存朝向与素材库并兼容旧格式，旧版软件不能打开新格式。

Choose Rectangle, Diamond or Hexagon below the project buttons. Hexagons support Pointy Top and Flat Top. Canvas width and height define the bounding rectangle; slanted sides are automatic and stretching is allowed. Pointy height or flat width must be a multiple of four; the other dimension remains even. New canvases align that dimension automatically; incompatible existing sizes require a new canvas. Regular proportions are approximately width/height 0.866 for pointy and 1.155 for flat.

Both orientations support honeycomb repeats, wrapped drawing, transparent background fill, per-cell PNG clipping and projects. Changing modes preserves underlying corner pixels and supports undo. Existing raised projects are read-only; creation and editing are unavailable. Project format 5 stores orientation and materials and reads formats 1–4; older software cannot open format 5.

### 工程素材库与 BaseLayer / Project materials and BaseLayer

单格和多格模式均显示缩略图素材库，可从文件导入或拖入本地图片；尺寸必须等于单格尺寸，可一次拖入多张加入库，不会自动排列。点击缩略图填入当前选中格；右键“移除素材库”只移除库条目，已填格子保留。“当前合成存为素材”将当前格可见素材与绘画结果按当前模式裁切后加入库。素材库最多64项、像素总量16 MiB，随 .uytile 工程保存。

BaseLayer固定在最底部，不可删除、改名、解锁或拖动；右键“清空当前格素材”清除素材，“导入素材”从库中选择素材。也可直接右键左侧 Slot，操作所点格子的素材。以上操作不清除上方普通绘画层；绘画层仍独立编辑与导出合成。删除最后一个绘画层会补一个空绘画层。旧工程已有的锁定 BaseLayer 可继续使用。

Both single- and multi-cell modes provide a thumbnail material library. Import files or drop local images of the exact cell dimensions; multiple dropped files enter the library without automatic arrangement. Click a thumbnail to fill the selected cell. Right-click Remove from Library preserves all placed copies. Save Current Composite as Material captures the visible cell composition with the active shape clip. The library is embedded in .uytile, limited to 64 items and 16 MiB of pixels.

BaseLayer is pinned at the bottom and cannot be deleted, renamed, unlocked or reordered. Use Clear Material or Import Material from the BaseLayer context menu for the selected cell, or right-click a Slot to change that cell directly. Overlaid drawing layers remain intact and are composited on export. Deleting the last drawing layer creates a blank replacement. Existing locked BaseLayer content is preserved.

### 统一绘制视图 / Unified drawing view

有边界（Q）只显示设置的有限循环单元；无边界（W）在其四周重复并允许直接绘制，中心格子有黄色轮廓。两种模式共享平移和缩放，V移动、Z拖拽缩放照常工作。点击无边界后的定位图标或按H回到中心循环单元，保留倍率。快捷键不会抢文字输入；模式和视图偏移不写工程。独立只读预览仍可选开。极小格子和低倍率受每方向约32格的预览预算限制。

Bounded (Q) shows the configured finite repeat unit. Unbounded (W) repeats it around the same center and permits direct painting into the corresponding cells, marked centrally in yellow. Both modes share pan, zoom and tools. V moves and Z drag-zooms; H or the locate icon centers the unit without changing magnification. Text fields keep their shortcuts. View mode and offset are session-only; optional detached previews remain read-only. Very small cells at low zoom retain the existing preview draw budget of roughly 32 cells in each direction.

工具栏顶部双横线为拖动区，可用左键在绘制区内调整位置，松开时记住位置供下次打开使用。窗口缩小或布局变化后自动限制到可见绘制区内；高度不足时工具按钮可纵向滚动。拖工具栏不会绘制像素，位置不写入工程。

Drag the two-line grip at the top of the toolbar to reposition it inside the drawing area. Releasing saves its position for future editors. Resizing or layout changes constrain it to the visible canvas; tool buttons scroll when height is limited. Moving the toolbar does not paint or modify project contents.

### 设置分组与 Slot 标记 / Settings group and Slot markers

“设置”默认收起，展开可调整画布尺寸、几何模式、回绕、独立预览、多格行列及快捷预设；工程按钮、Slot选择、素材库和图层保持外部可用。

绘制区“网格”后为“显示 Slot”，默认关闭。开启后画面按行显示1…N，与左侧及PS插件一致；3×3为1–9，无边界重复副本显示相同对应编号。左侧按钮悬停保留原行列提示。低倍率格子太小时隐藏画面标记，不影响Slot选择。标记只用于显示，不导出到PNG。

Settings starts collapsed and contains canvas dimensions, geometry, wrapping, detached preview and multi-cell layout presets. Project buttons, Slot selection, materials and layers stay outside. Show Slots follows Grid and starts off. Labels use row-major 1…N numbering, matching the left buttons and PS plugin; 3×3 is 1–9, with matching numbers on repeats. Hover the left buttons for row/column coordinates. Very small on-screen cells omit badges to avoid overlap. Badges are display-only and are not exported.

开启“显示 Slot”时，当前选中Slot使用主题选中配色、加粗描边及略大编号；无边界中相同编号副本同步高亮。

With Show Slots enabled, the selected Slot uses theme selection colors, a stronger outline and a slightly larger number. Matching repeats highlight together in unbounded view.

填充工具提示仅为“填充(G)”。素材库拖入结果在库下方显示，失败可查看具体文件、尺寸或读取错误；需将文件放在素材库边框内。新增／删除图层使用简洁加减矢量图标。

The fill tooltip is simply Fill(G). Material drop results appear below the library, including per-file size or reading errors; drop files inside the library border. Layer actions use simple vector plus/minus icons.

布局预设包括1×1／2×2／3×3／4×4。单Tile或1×1时不显示Slot选择、当前Slot信息、显示Slot开关和画面编号；回到多格后恢复原显示偏好。设置、工程素材库和图层使用相同标题字号；设置默认收起，素材库默认展开且可收起，图层标题与加减按钮居中。素材库收起不改图像，但不接收库内拖入。

Presets include 1×1, 2×2, 3×3 and 4×4. Single Tile or 1×1 hides Slot selection, current Slot text, Show Slots and badges; returning to multiple cells restores the display preference. Settings, Project Materials and Layers share the heading size. Settings starts closed; materials starts open and can collapse. The layer heading aligns with the plus/minus buttons. Collapsing the library does not change images but hides its drop target.


图片预览的适应窗口／1:1、R／G／B／A／RGB／RGBA 通道与应用 Alpha 在本次运行内共用，切换文件标签、多图浏览或打开新图片均沿用当前选择。切换适应窗口／1:1 会重置已打开图片的缩放和平移。在多图浏览中，滚轮缩放和拖动只在本次查看时保留。切到另一张图片或返回之前看过的图片时，预览会按当前的适应窗口／1:1 模式重新居中。设置中的“默认适应窗口显示”只在下次启动时初始化缩放模式，不改变当前会话。

Image previews share Fit/1:1, R/G/B/A/RGB/RGBA channels and Apply Alpha for the current session, including file tabs, multi-image browsing and newly opened images. Switching Fit/1:1 resets cached image zoom and pan. In multi-image browsing, manual zoom and pan last for the current visit. Switching to another image or revisiting an earlier one centers it using the selected Fit or 1:1 mode. The default fit setting initializes the mode on the next app launch and does not change the current session.

从主窗口「文件 → 制作图集」新建空白图集。在右侧参数栏点击「保存工程」或「另存为」保存 `.uyatlas`。打开或拖入工程会显示预览页签，点击文件名后的「编辑图集」继续工作。页签支持和看图相同的通道、背景、缩放与平移，悬停可查看倍率。「显示线框」在背景选项之后，可叠加每个精灵的外轮廓。工程引用原始素材，移动或分享时请保留工程与图片之间的相对目录。不同磁盘上的图片使用绝对路径。

棋盘格、灰色和自定义背景色由程序统一保存。打开其他图集或把工程发给同事时，预览会采用当前电脑的背景设置。

从图片工具栏打开「序列图集」。拆分序列和制作序列按网格操作。三个模式都可以点击列表前的「当前数量」按钮收起或展开列表。拆分模式列出待输出帧，支持点击文件名选择对应格子。选择「制作图集」后，可以拖入图片或整个目录。勾选「目录文件」再点「自动加入」，会扫描当前打开图片所在的目录。两种目录导入默认只扫描当前层，勾选「包含子目录」后递归。MaxRects 有短边、面积和左下优先三种策略，自动择优会比较三种策略的结果。快速矩形适合快速试排。Polygon 默认用凸包快速排布。勾选「启用凹多边形」后，会沿可见像素拟合斜边和凹口，L 型内角和门框开口可容纳其他精灵，排布时保留图块间距和双方的边缘扩展。拟合斜边时会给可见像素留出 1 px 采样余量，保留双线性过滤的柔和边缘。完全封闭的透明孔洞仍由原精灵占用。近共线的顶点和像素阶梯形成的微小切角会自动合并。需要包住边缘像素的短边会保留。新建工程默认每张精灵最多 8 个顶点，可填 4–64，也可以对选中的源图片单独指定上限。相同来源的重复项共用此设置。直角 L 型需要 6 个顶点，三边门框需要 8 个。顶点不足时会尝试保留部分凹口；在上限内找不到合适的凹轮廓时使用凸轮廓。所有非零 Alpha 像素都会保留。

图集按原像素大小排布。最小宽、高默认各 16 px，最大宽、高默认各 1024 px。每个值都有独立的预设下拉菜单和滑杆，最大宽高的预设为 256、512、1024、2048、4096 px。新建图集默认勾选「4 的倍数」，宽高在该范围内分别补齐到 4 的倍数。可同时勾选「4 的倍数」「正方形」「2 的幂」，三项都不勾选时只受宽高上下限约束。例如 164 × 378 在「正方形」和「4 的倍数」同时启用时补为 380 × 380。可选透明裁边。图块间距与每侧透明扩边默认各 2 px。打包保留源图 Alpha。Polygon 排布也复制源图矩形内的透明 RGB，勾选裁边时使用裁后的矩形。矩形重叠处优先保留可见像素，其次保留轮廓内像素。勾选「减少边缘色晕（Alpha Bleed）」后，图集从可见像素（Alpha 大于 0）向周围八个方向同步逐圈扩色，每个新增像素取上一轮已填色邻居的 RGB 平均值，覆盖图块间距、页面四角和留白。Alpha 保持为 0。「预乘 Alpha」会将 PNG 的 RGB 乘以 Alpha，供直接读取预乘纹理的材质使用。Unity 内置管线的 `Sprites/Default` 会在着色器内预乘，适合使用普通 Alpha，可按需开启 Bleed。「清除透明像素 RGB」在合成时跳过 Alpha 为 0 的源像素。空白处解码为 `(0, 0, 0, 0)`，半透明像素保留原色，可供外部工具重新扩色。清除后，直通 Alpha 纹理在双线性过滤下可能出现暗边。三个导出选项互斥。新建工程默认开启 Alpha Bleed，全部关闭可保留源图透明像素的 RGB。打开已有工程会恢复保存的设置。点选精灵可查看实际顶点数与独立预览。在「适应窗口」右侧点击 RGBA / A 按钮，整张图集与选中精灵会同步切换。A 通道从黑到白显示透明到不透明。「导出图集 PNG」默认同时生成同名 Unity `.tpsheet`，记录矩形、轴心与三角网格。不裁边时轴心（Pivot）为 (0.5, 0.5)。裁去透明边缘后，导出时按原图中心在裁后矩形中的位置重算轴心，所有精灵保持原朝向。本工具导出的 `.tpsheet` 仅支持 Unity 的 TexturePacker Importer。将两个文件放在 Unity 工程的同一目录导入。单页容量不足时，请调整宽高上限、尺寸约束或素材数量。

Choose **File → Create atlas** to start an empty atlas. Use **Save Project** or **Save As** in the right panel to save a `.uyatlas` file. Opening or dropping a project shows its preview tab. Click **Edit atlas** beside the filename to continue editing. The tab has the image viewer’s channels, backgrounds, zoom and pan. Hover to see the scale. **Show outlines** follows the background controls and overlays each sprite’s boundary. The project references the source images. Keep their relative folder layout when moving or sharing the project. Images on another drive use absolute paths.

Open **Sequences & Atlases** from the image toolbar. Split and Compose use a grid. In all three modes, click **Count** to collapse or expand the list. In Split, click an output filename to select its frame. In **Create atlas**, drop images or folders. Enable **Folder files** and click **Auto add** to scan the open image’s folder. Enable **Include subfolders** to scan nested folders with either folder import method. MaxRects offers best short side fit, best area fit and bottom left. Auto compares all three, and fast rectangle packing offers a quicker alternative. Polygon packing uses fast convex outlines by default. Select **Enable concave polygons** to follow sloped edges and place smaller sprites in L-shaped notches and open doorways, allowing for sprite spacing and both sprites’ edge padding. Fitted sloped edges leave a one-pixel sampling margin around visible pixels to preserve their soft edges with bilinear filtering. Fully enclosed transparent holes stay reserved. Nearly collinear vertices and tiny bevels from pixel steps merge automatically. Short edges needed to cover visible texels stay in the outline. New projects default to 8 vertices per sprite. Set any limit from 4 to 64, or override it for a selected source image. Repeated instances of that source share its override. A right-angled L takes 6 vertices and a three-sided doorframe takes 8. With a low limit the packer tries a simpler concave mesh, then falls back to a convex outline if needed. All nonzero-alpha pixels are preserved.

Sprites keep their source pixel size and orientation. Minimum width and height default to 16 px each. Maximum width and height default to 1024 px each. Each has a preset menu and a slider. Maximum-size presets are 256, 512, 1024, 2048 and 4096 px. New atlases enable **Multiple of 4** by default, rounding up each dimension within those bounds. Combine **Multiple of 4**, **Square** and **Power of two** as needed, or leave all three unchecked to use only the width and height limits. With **Square** and **Multiple of 4**, a 164 × 378 layout pads to 380 × 380. Transparent trimming is optional. Sprite spacing and transparent padding on each edge both default to 2 px. The atlas uses the original alpha. Polygon packing also copies hidden RGB from each source rectangle after optional trimming. Where rectangles overlap, visible pixels take precedence, followed by pixels inside a sprite mesh. **Reduce border artifacts (Alpha Bleed)** spreads color from visible pixels across the packed atlas one ring at a time. Each new pixel averages the RGB of previously filled neighbors in eight directions. This fills gaps, corners and unused space while keeping alpha at zero. **Premultiplied Alpha** multiplies the PNG color channels by alpha for materials that expect premultiplied textures. Unity’s built-in `Sprites/Default` shader performs this multiplication itself. Use straight alpha with that shader and enable Bleed if needed. **Clear transparent pixel RGB** skips source pixels with zero alpha when composing the atlas. Empty pixels decode as `(0, 0, 0, 0)`. Partially transparent pixels retain their colors for external bleed tools. Bilinear sampling of the cleared straight-alpha texture can show dark edges. The three export options are mutually exclusive. New atlases enable Alpha Bleed by default. Turn all three off to preserve source colors in transparent pixels. Existing projects retain their saved settings. Select a sprite for its vertex count and isolated preview. Click RGBA / A beside **Fit to window** to switch both previews. The alpha view shows full transparency as black and full opacity as white. **Export atlas PNG** also writes a matching Unity `.tpsheet` by default, with sprite rectangles, pivots and triangle meshes. The pivot is (0.5, 0.5) for an untrimmed sprite. After trimming, the exported pivot locates the original image center within the trimmed rectangle. The exported `.tpsheet` targets only TexturePacker Importer for Unity. Place both files in the same project folder for import. If the sprites exceed a single page, adjust the width or height limit, size constraints or number of images.

多图浏览底部的缩略图框大小固定。图片按原始宽高比完整居中，横图上下留空，竖图左右留空。点击框内任意位置即可切图。

In multi-image browsing, each thumbnail is centered inside a fixed square. Landscape images leave space above and below, portrait images on either side. Click anywhere in the frame to select the image.


绘Tile绘制工具行按铅笔／画笔、颜色、不透明度、笔尖尺寸排列；尺寸预览为固定外框内的单个笔尖，随尺寸滑块或数值变化，亦支持 [ / ] 调整。

Tile Painter places pencil/brush tabs, color, Opacity and tip size on one drawing-tools row. A single fixed-frame tip indicator grows or shrinks with the size slider, numeric input or [ / ] keys.


绘Tile画笔模式中，笔尖尺寸图标旁的下拉可选择柔边圆／硬边圆，并调节 0–100% 硬度；对应画笔橡皮也使用该硬度。硬度会随工程保存，旧工程默认为 0%。画笔支持流量、间距、压感预设及七种基础混合模式。

In Tile Painter brush mode, the dropdown beside the tip-size indicator offers soft/hard round presets and 0–100% hardness, also applied to the brush eraser. Hardness is saved in projects; older projects default to 0%. Brushes support flow, spacing, pressure presets and seven basic blend modes.


绘Tile画笔的模式下拉位于大小数值框之后，支持正常、正片叠底、滤色、叠加、变暗、变亮和差值。模式仅与当前绘画层已有像素混合，透明区域使用原画笔色；不采样 BaseLayer 或其他图层，橡皮不使用混合模式。模式随工程保存，旧工程默认正常。

Tile Painter places the blend-mode dropdown after the size value. Normal, Multiply, Screen, Overlay, Darken, Lighten and Difference mix with pixels on the active drawing layer; transparent regions retain the brush color. Other layers and BaseLayer are not sampled, and erasers ignore blend modes. Projects save the mode; older projects default to Normal.


绘Tile取色工具（I）与 Alt 临时取色吸取可见图层的合成 RGBA，不限于当前绘画层；有边界与无边界一致，隐藏图层不参与，透明区域仍返回透明色。取色时显示吸管光标。

Tile Painter’s eyedropper (I) and temporary Alt picking sample the visible-layer RGBA composite in bounded and unbounded views, including beneath empty drawing layers. Hidden layers are excluded; transparent areas remain transparent. Picking shows an eyedropper cursor.


画笔使用边缘抗锯齿与硬度衰减，同一笔内按流量累积覆盖，受压力不透明度与整笔不透明度限制；抬笔后可继续叠色。铅笔独立使用无抗锯齿的硬边像素笔尖。

Brushes use antialiased tip coverage and hardness falloff. Within one stroke, flow accumulates coverage up to pressure-opacity and stroke-opacity limits; a new stroke can add color again. Pencils independently retain hard pixel tips without antialiasing.


绘Tile画笔样式菜单包含柔边／硬边圆的压力大小和压力不透明度预设，也可独立勾选两项并设置最小直径。支持驱动提供的 Windows Ink 压力；使用 Wacom 时须让驱动向程序提供 Windows Ink 输入。WinTab专用输入暂不支持。菜单显示接触时检测到的压力；鼠标或无压力数据时保持固定尺寸与不透明度。压感参数保存于工程，只作用平面画笔和画笔橡皮；铅笔和带高度单像素路径不使用压力。流量与间距在同一样式菜单调节，也可启用压力控制流量。

Tile Painter’s brush-style menu includes soft/hard round pressure-size and pressure-opacity presets. Both controls can be enabled independently, with a minimum diameter setting. Pressure uses driver-provided Windows Ink input, including Wacom configurations that expose Windows Ink; WinTab-only input is unsupported. The menu shows pressure while in contact. Mouse or missing pressure uses fixed settings. Projects save pressure options, applied only to planar brushes and brush erasers, not pencils or raised single-pixel drawing. Flow and spacing are available in the same style menu, with optional pressure-controlled flow.


工程素材库中的缩略图保持原始宽高比并在单元中居中完整显示。列表底部大小滑条从最小每行5个逐步放大到最大每行1个，超出区域可滚动；缩略图大小只在本次会话保留。

Project-library thumbnails fit centrally within each cell while preserving the original aspect ratio. The bottom size slider grows from five thumbnails per row to one; overflow scrolls. Thumbnail size is retained only for the current session.


图层复制：选中 BaseLayer 后按 Ctrl+J，仅将当前选中格复制到新的普通绘画层；右键 BaseLayer 可改选“复制所有格为图层”，保留各格位置。普通图层无选区时 Ctrl+J／右键复制整个图层，有选区时仅保留选区像素。副本位于源层上方并自动选中、显示与解锁，支持撤销；复制受现有图层数量和内存上限限制。

Layer duplication: Ctrl+J on BaseLayer copies only the selected cell into a new drawing layer. Its context menu also offers all cells, preserving their positions. Ctrl+J and Duplicate layer copy an ordinary layer in full without a selection, or only selected pixels when a selection exists. Copies appear above their source, selected, visible and unlocked, with undo support and existing layer/memory limits.


绘Tile选取工具共用 M：切入时保留上次矩形／椭圆／套索／多边形模式，已在选取工具时再次 M 才循环切换。前三种拖动建立，多边形逐点点击后双击、点击起点或 Enter 完成。Ctrl+D取消，Escape取消未完成选取；选区限制绘画、擦除和填充，不限制取色。选区不保存于工程，结构变化会清除，撤销恢复对应选区，带高度模式暂不支持。无边界重复格共用对应像素选区。

已选中的选取工具或铅笔／画笔工具再次点击可展开带图标的模式菜单。拖动手柄右键可选择横向／竖向排列，并随工具栏位置保留；横向菜单上下展开，竖向左右展开，靠边时换侧避让。

Tile Painter selections share M: entering recalls the last rectangle/ellipse/lasso/polygon mode; pressing M while selected cycles modes. Drag the first three; click polygon vertices and finish with a double-click, the first vertex or Enter. Ctrl+D deselects; Escape cancels a draft. Selection limits paint, erase and fill, not picking. It is session-only, clears on structural changes while undo restores its saved state and is unsupported in raised mode. Repeated cells share the corresponding pixel mask.

Click an active selection or pencil/brush tool again to open its icon menu. Right-click the drag handle for horizontal/vertical layout, saved with toolbar position. Menus open vertically for horizontal bars and sideways for vertical bars, reversing near edges.


选区工作：切换图层时选区保留，绘制、擦除和填充作用于当前选中层，Ctrl+J／右键复制图层只保留选区内像素。选取工具下，Shift拖动增选，Alt拖动减选；选区内普通拖动移动轮廓，Ctrl拖动进入持续剪切移动当前层像素状态（锁定或隐藏层不可用），有限边界外内容裁切，无边界使用重复映射。单击外部取消选区，外部拖动建立新选区；在选区内右键可取消。普通轮廓移动不改图像，Ctrl移动支持一次撤销；撤销后恢复操作前的选区。多边形增减模式由首个顶点的修饰键确定。

Selection editing: selections survive layer changes; painting, erasing and filling affect the active layer, and layer copies keep only selected pixels. With the selection tool, Shift adds and Alt subtracts. Drag inside to move the outline; Ctrl-drag enters persistent cut-pixel movement on the active layer, with one-step undo (locked/hidden layers are protected). Finite boundaries clip destinations, while unbounded views map repeats. Click outside to deselect, drag outside to replace, or right-click inside to deselect. Moving outlines does not alter pixels; undo restores the saved selection. Polygon add/subtract mode follows the modifiers at its first vertex.


### 绘Tile工程预览 / Tile Painter project previews

打开 .uytile 后，主窗口显示独立工程标签、文件名及“绘Tile”入口；基本信息显示布局与形状（如“2×2 菱形 Tile”）、单格像素尺寸、图层与素材数量。工程读取和带网格预览在后台生成，预览等比居中适应可用区域；当前会话缓存结果，编辑后后台刷新，不向工程追加预览图片。点击“绘Tile”才进入编辑，已有编辑实例会唤回，不重新加载覆盖修改。高度工程显示类型及只读提示，并禁用编辑入口；本版不提供高度Tile新建与编辑。

Opening .uytile creates a project-preview tab with its filename and a Tile Painter entry. Information includes layout and shape (for example, “2×2 Diamond Tile”), cell pixel size, layers and material count. Reading and rasterizing the grid preview run in the background; it fits centrally with preserved aspect ratio. A session cache refreshes after edits without embedding an image in the project file. The entry opens or recalls that project’s editor without reloading over edits. Raised projects are labeled read-only with editing disabled; raised Tile creation and editing are unavailable.


### 子组绕回 / Subgroup wrap

工程素材库和图层之间的“子组绕回”默认关闭，仅支持多格矩形／菱形。子组行列必须整除整体布局，例如4×4工程可设2×2子组；选中Slot决定当前子组。开启后，跨子组边缘的笔触在抬笔时绕回并联动其他组的对应边缘，内部绘制独立；只影响当前绘画层，一笔可整体撤销，选区仍限制目标写入。请先选中正确子组内的Slot；在该组外绘制会按其周期映射。六边形暂不支持；子组设置随工程保存，尺寸不整除时恢复1×1。

Subgroup wrap sits between the project library and layers, off by default, for multi-cell rectangle/diamond layouts. Group dimensions must divide the overall layout, such as 2×2 groups within 4×4. The selected Slot determines the active group. Crossing strokes wrap and link equivalent edges of all groups on release, while interiors stay independent. Only the active drawing layer changes, with one-stroke undo and selection-constrained destinations. Select a Slot in the intended group first; drawing outside it follows that group’s period. Hexagons are unsupported. Projects save subgroup settings; incompatible dimensions reset to 1×1.

打开 Image 或绘 Tile 顶部的「快捷键设置」，点击命令对应的按键后输入新的组合键。点击「确定」保存，两个编辑器共用配置。「恢复默认设置」可还原整套按键，点击「确定」后生效。

Open Keyboard Shortcuts at the top of the Image or Tile editor. Click the key next to a command, then press its new shortcut. Select OK to save the shared settings. Restore Defaults resets the shortcuts after you confirm.

多选图层后，Ctrl+E 用合成结果替换所选层，Ctrl+Alt+E 在所选层上方生成合成层并保留源层。Ctrl+Shift+E 保留 BaseLayer 并合并其余层，在 Image 模式下保留最底层。合并使用可见像素、支持撤销。所选层须在同一父组，剪贴蒙版和对应底层须一并选中。画布缩放可用 Ctrl++（或 Ctrl+=）、Ctrl+- 和 Ctrl+0。

Use Ctrl+E to replace the selected layers with their composite or Ctrl+Alt+E to add the composite above them and preserve the source layers. Ctrl+Shift+E retains BaseLayer, or the bottom layer in Image mode, and merges the other layers. Merging uses visible pixels and supports undo. Selected layers must share a parent, and clipping masks must be selected with their base. Use Ctrl++ (or Ctrl+=), Ctrl+- and Ctrl+0 to control canvas zoom.

图层快捷键：Delete删除当前未锁定普通层；BaseLayer不能删除，只能右键“清空当前格素材”。Ctrl+J按选区拷贝新层；Ctrl+Shift+J在有选区时剪切到新层，同时清除原层选区内容，一次撤销恢复。BaseLayer、锁定／隐藏层不允许剪切，无选区不执行剪切。

Layer shortcuts: Delete removes the active unlocked ordinary layer. BaseLayer cannot be deleted; use its context menu to clear the selected cell material. Ctrl+J copies selected pixels to a new layer; Ctrl+Shift+J cuts a selection to a new layer and clears those source pixels, with one-step undo. BaseLayer and locked/hidden layers are protected from cutting; cutting requires a selection.

压感状态菜单：接触时显示当前压力，抬笔后显示本会话上次压力；尚未收到过数据时提示按笔测试。抬笔无当前压力不代表设备未识别。

Pressure status shows current pressure while in contact, then the last received value after lifting. If no data has ever arrived, it prompts a pen test. No current pressure after pen-up does not mean the device was undetected.


### Tile画笔流量 / Tile brush flow

画笔样式菜单提供流量0–100%（默认100%）和笔触间距1–100%笔径（默认10%），只作用于画笔与画笔橡皮。流量控制每个落点的累积，整笔不透明度控制上限：降低流量后同一笔往返可逐步变实，但不会超过设定的不透明度；抬笔后的新笔可以继续叠加。压力可分别控制大小、不透明度、流量，并新增柔圆／硬圆压力不透明度和流量预设。鼠标无压力仍用固定参数。参数随工程保存，旧工程默认100%流量、10%间距、压力流量关闭。

输入按图像空间的距离采样，保留指针亚像素位置并插值压力，间距随压力笔径变化；静止且压力不变时不按帧率堆积，不提供按住不动持续喷涂的喷枪行为。铅笔仍是独立像素硬边，不使用流量、压感或抗锯齿。此工具面向Tile绘制，不提供完整Photoshop/PhotoCraft笔刷系统。

Brush styles offer Flow 0–100% (default 100%) and spacing 1–100% of diameter (default 10%), for brushes and brush erasers. Flow controls per-dab buildup; stroke opacity sets its upper limit. Repeated passes within one stroke build gradually without exceeding that limit; new strokes can add more. Pressure can separately control size, opacity and flow, with soft/hard round opacity-and-flow presets. Mouse input uses fixed parameters. Projects save these settings; older projects default to full flow, 10% spacing and pressure flow off.

Dabs follow image-space distance, subpixel pointer positions and interpolated pressure, with spacing adapting to pressure diameter. Stationary input with unchanged pressure does not accumulate per frame; timed airbrush spraying is unsupported. Pencils remain independent hard pixel tips without flow, pressure or antialiasing. This remains a Tile tool, not a complete Photoshop/PhotoCraft brush system.


画笔样式菜单上排的8枚圆形图标与“常规画笔”笔触预览列表双向联动。点击任一图标会选择同一预设、展开列表并定位；点击列表同样更新上排高亮和硬度／压力开关。卡片笔触仅作类型示意，实际效果还受当前颜色、大小、不透明度、流量和间距影响，这些用户参数不会因选择预设而重置。

The eight round icons and General Brushes stroke-preview list select the same presets in both directions. Clicking an icon expands and scrolls the list to its preset; list clicks update the icon highlight and hardness/pressure settings. Cards illustrate preset types; actual strokes also depend on current color, size, opacity, flow and spacing, which preset selection does not reset.


Ctrl在选区内移动一次后，松开Ctrl或鼠标，再普通拖动选区仍移动同一内容，直至取消／重新建立选区。途中实时显示，背景不会被重新截取带走；每次拖动可撤销。切换图层不把原层剪切内容带至新层。

Once Ctrl moves pixels inside a selection, later drags keep moving that same content after releasing Ctrl or the mouse, until deselection or a new selection. Movement previews live without picking up the traversed background, with undo per drag. Changing layers does not transfer the original layer’s cut content.


Ctrl+J复制或Ctrl+Shift+J剪切选区到新层后，Ctrl+Z同时恢复源层及操作前的选区；Ctrl+Y重做也恢复对应选区，持续剪切移动内容一并保留。选区计入撤销内存预算，但仍不保存到工程文件。

After Ctrl+J copies or Ctrl+Shift+J cuts a selection to a new layer, Ctrl+Z restores both the source layer and its prior selection. Redo restores the corresponding selection and persistent cut content too. Selection data counts toward history memory limits but remains excluded from saved project files.

### 绘Tile图层组、链接与蒙版

图层面板可设置混合模式、不透明度、填充和锁定，添加基础样式、像素蒙版或调整层。先选中图层或组，Ctrl点击增减多选，Shift点击选择可见列表中的连续范围。点击“编组”将选中对象放入新组；组图标菜单中的“移动到组”可移入或移出组，箭头折叠成员。复制和Delete支持多选，BaseLayer始终受保护。

组默认“穿透”，允许组内调整影响下方图层；选择具体混合模式会关闭穿透，先合成组内内容。组不透明度和蒙版作用于整体结果。“解散组”保留成员，但移除组自身蒙版和外观设置，必要时先保存工程。

“链接图层”让选中对象一起移动，“取消链接”解除该链接组。V移动当前图层／组、多选和链接对象，空格加左键或右键拖动平移画布。父组锁定会限制成员操作。

点击内容或蒙版缩略图选择编辑目标；两者间的链接按钮控制联动。链接时一起移动，断开后选中蒙版只移动蒙版、选中内容只移动内容。组蒙版同样支持独立移动。蒙版菜单支持反相、启用和删除；“应用蒙版”仅适用于像素层。普通图层和组的效果按格裁切，当前不提供蒙版羽化、密度和矢量蒙版。

点击图层面板顶部的 fx，勾选要叠加的效果。点击效果名称可查看该项参数。描边可放在内部、居中或外部。内阴影和投影可直接拖动角度盘，再用距离控制偏移。阴影和斜面可选择使用工程的全局光，修改光照后，所有勾选该项的效果一起更新。

填充控制图层内容。设为 0% 后，启用的描边、阴影等样式仍按各自的不透明度绘制。图层不透明度控制内容和全部样式，适合将它们一起淡出。可从图层行的 fx 右键复制、粘贴或清除样式，也可在参数页单独重置当前效果。

fx 打开独立的置顶窗口，可以拖到画布旁或另一台显示器。描边、内阴影、颜色叠加、渐变叠加和投影的第一行有 **+**，新增行有 **−**。每类最多十项，同类中上方的项覆盖下方的项。普通图层和组按格裁切效果。文字图层的描边、阴影和发光会跨格回绕。

**矩形文字水印**　选矩形 Tile，按 **T** 或点工具栏的 **T** 添加文字。新建窗口显示 3×3 平铺预览。已有文字层点行末箭头或双击 **T** 缩略图，切换“字符”和“段落”，有效修改立即反映在画布。可以选系统字体，调字号、字距、颜色、角度及不透明度，也可以设置对齐、段落宽度、缩进和段前段后间距。段落宽度为 0 时采用自然宽度，大于 0 时自动换行。每个矩形格使用相同的水印，字形超出格边会从对侧接回。若只导出透明水印，隐藏底图和其他背景层，再导出 PNG。

字体选择器在后台为可见字体生成样张并缓存到本机。缺少原字体时，T 图标有黄色叹号，展开后可看到缺少的字体名。工程保留已渲染的外观，可以正常预览和导出。安装字体后点 **刷新字体** 即可重新识别。文字图层也可右键栅格化，便于逐像素编辑。

**自由变换**　在移动（V）或选区（M）工具下按 **Ctrl+T**。也可以勾选“显示变换控件”，直接拖动控点进入。四角和边中点缩放，角外旋转，框内移动。顶部可输入中心位置、宽高百分比和角度，选择等比缩放或平滑插值。双击画布或按 Enter 确认，Esc 取消。确认后按结果重算边界，切换其他绘制工具会提交本次变换并显示其选项。支持活动像素层、选区内像素、像素蒙版和完整矩形文字层。若只变换文字的一部分，请先栅格化。

工程含可编辑文字时保存为格式 12，含同类多项 fx 时至少为 11，普通图层样式为 10。现版本可读取格式 1～12。

### Tile groups, links and masks

Ctrl-click toggles layer/group selection; Shift-click selects a range in the visible list. Group the selection, choose its parent from the folder icon’s Move to group menu, or collapse its children. Duplicate and Delete support multiple objects; BaseLayer stays protected. Ungroup preserves children but removes the container's mask and appearance.

Groups default to pass-through, allowing internal adjustments to affect the backdrop. Choosing a blend mode isolates the group. Group masks and opacity affect the combined result. Link layers to move them together; V moves layers/groups and linked or selected objects, while Space+left drag or right drag pans the canvas.

Select a content or mask thumbnail as the editing target. Their link button controls joint movement; unlink to move the selected mask or content independently. This also applies to group masks. The appearance panel edits the active layer or group. Mask density, feathering and vector masks are unavailable.

Open fx at the top of the Layers panel. Check an effect to enable it and select its name to inspect its settings. Place a stroke inside, outside, or centered on the edge. Drag the angle dial and adjust distance to position a shadow. Shadows and bevels can share the project's global light. Changing that light updates every effect that uses it.

Fill controls the layer content. At 0% fill, strokes, shadows and other enabled styles retain their own opacity. Layer opacity fades the content and all its styles together. Right-click the fx badge on a layer to copy, paste or clear styles. Each effect also has its own reset button.

The fx window stays on top and can be moved beside the canvas or to another monitor. Stroke, inner shadow, color overlay, gradient overlay and drop shadow have a **+** on the first row and a **−** on each added row. Each supports up to ten instances. Higher rows cover lower rows of the same effect. Ordinary layer and group effects are clipped per cell. Text outlines, shadows and glows wrap across edges.

**Rectangular text watermarks.** Press **T** or click the toolbar’s **T** on a rectangular tile. The creation dialog previews a 3×3 repeat. Use the layer’s arrow or double-click its **T** thumbnail to edit its Character and Paragraph tabs. Valid changes appear on the canvas. Set the installed font, size, letter spacing, color, angle and opacity, or change paragraph alignment, width, indents and spacing. A width of 0 uses the natural text width. Positive widths enable wrapping. Each rectangular cell repeats the same watermark and carries overflowing glyphs onto its opposite edge. Hide the base image and other backgrounds before exporting a transparent watermark PNG.

Font samples for visible rows render in the background and are cached locally. A yellow warning on the **T** thumbnail marks a missing font. Open the layer to see its name. Saved artwork can still be previewed and exported. After installing the font, click **Refresh fonts**. The layer menu can also rasterize text for pixel editing.

**Free transform.** Press **Ctrl+T** in Move (V) or Selection (M), or enable **Show transform controls** and drag a handle. Resize with corners or edge midpoints, rotate outside the corners and move inside the frame. The options bar provides center position, width and height percentages, rotation, proportional scaling and smooth pixel interpolation. Double-click the canvas or press Enter to commit. Escape cancels. The handles follow the new bounds after confirmation. Choosing another drawing tool commits the transform and restores that tool’s options. The target can be an active pixel layer, selected pixels, a pixel mask or an entire rectangular text layer. Rasterize text first to transform only part of it.

Projects with editable text use format 12. Repeated effects require format 11 or later, and ordinary styles use format 10. Formats 1 through 12 can be opened.

### 图层面板图标

图层标题旁依次为链接、fx、蒙版、调整、组、方框加号（新增图层）和垃圾桶（删除）。鼠标悬停查看说明；锁定使用棋盘格、画笔、移动箭头与锁图标。不透明度和填充可直接输入百分比或左右拖动输入框。清空当前图层位于图层右键菜单。

The layer header shows Link, fx, Mask, Adjustments, Group, boxed plus (new layer), and Trash (delete). Hover for descriptions. Lock controls use transparency, brush, movement and padlock icons. Enter opacity/fill percentages directly or drag their fields horizontally. Clear layer is available from the layer context menu.

右键点击蒙版缩略图可启用／停用、删除、应用、反相、切换与内容的链接，也可转成选区或与已有选区做加、减和交叉。普通像素层可应用蒙版，组与调整层保留非破坏性蒙版。当前选区为硬边，灰度蒙版按50%阈值转换，柔边选择尚不支持。

Right-click a mask thumbnail to enable/disable, delete, apply, invert, link/unlink, or combine it with a selection. Applying is limited to ordinary pixel layers. Mask-to-selection uses a 50% threshold because selections currently have hard edges.

开启“锁定绘制”会清除并禁用“锁定透明度”；解除绘制锁后可重新开启透明度锁。透明度锁用于绘制时保留图层原Alpha，不会改变原有透明度。

Lock Painting clears and disables Lock Transparency. After unlocking painting, transparency locking can be enabled again. Lock Transparency preserves the layer's existing alpha while painting.

绘制区第二行是当前工具的选项栏：切换工具会显示对应设置。移动选择图层／组；选区选择模式或取消；吸管显示可见合成取样结果；缩放提供100%重置。画笔／擦子保留各自适用的笔触参数，填充显示颜色与不透明度。

The second drawing-area row follows the active tool. Move selects layer/group targets; Selection shows its modes and deselect; Eyedropper displays the visible-composite sample; Zoom offers a 100% reset. Brush/eraser controls show applicable stroke settings, while Fill shows color and opacity.

绘制时主窗口保留上一张工程预览，后台静默刷新。更新最多每秒启动一次，并等待内容稳定约250毫秒及当前笔画结束，因此预览会有短暂延迟，避免影响绘制。

While drawing, the main window keeps the previous project preview and refreshes silently. Updates start at most once per second, after roughly 250 ms without content changes and after the stroke ends. A short preview delay reduces drawing overhead.

绘Tile的背景使用独立的“棋盘格／自定义”Tab，颜色控件紧接自定义。改色会切换至自定义，切回棋盘格仍保留所选颜色；此设置仅属于当前绘Tile工程，不与其他功能的背景显示共用。

Tile Painter has independent Checkerboard/Custom background tabs with a color control beside Custom. Editing the color activates Custom; returning to Checkerboard preserves it. This project setting is separate from other preview backgrounds.

图层操作栏的擦子图标用于一键清空当前像素图层，保留图层，可撤销；垃圾桶用于删除图层。编辑蒙版时请先点内容缩略图再清空图层。

The eraser icon in the layer header clears the active pixel layer without deleting it and supports undo. The trash icon deletes the layer. Select the content thumbnail before clearing while editing a mask.

点击图层栏的蒙版图标可直接添加白色蒙版并进入蒙版编辑；已有蒙版时该添加按钮禁用。管理蒙版请右键点击其缩略图。

Click the layer-header mask icon to add a white mask and edit it immediately. The add button is disabled when a mask exists; use the mask thumbnail’s context menu to manage it.

图层或组锁定后仍可点击眼睛切换显示／隐藏；父组隐藏时其成员仍随组隐藏。

Locked layers and groups can still be shown or hidden using their eye icons. Children remain hidden while their parent group is hidden.

移动工具可勾选“自动选择”，并用“图层／组”Tab选择画布点击目标；按下后拖动可先选中再移动。关闭自动选择时只移动当前选择的对象。自动选择会跳过透明处、蒙版隐藏内容、BaseLayer和全部锁定对象；组模式选择最外层组。独立移动蒙版时，请关闭自动选择并点击蒙版缩略图。

Enable Auto selection in the Move tool and choose the Layer/Group tab to select objects on the canvas before moving them. With it off, movement uses the current selection. Transparent or masked pixels, BaseLayer and fully locked objects are skipped; Group selects the outermost group. Turn Auto selection off to move an unlinked mask independently.

### 曲线和剪贴调整

曲线可切换RGB及各通道。点击空白添加控制点，拖动控制点或选中点的圆形手柄编辑贝塞尔曲线；双击内部点删除。“平滑曲线”重算当前通道切线，“重置曲线”恢复四通道恒等曲线。旧五点曲线会转换为可编辑节点，起初保留折线形状。

按住Alt点击同父级相邻图层之间的空隙，可切换上层剪贴到下方基底；右键图层也可创建／释放剪贴蒙版。连续剪贴的曲线、色阶等共用同一个基底，其透明区域不受影响。基底需为像素层或组；调整层不能作基底，剪贴组暂按隔离方式合成。

调整层显示各自图标；点击图标或内容缩略图编辑内容，点击蒙版缩略图编辑蒙版，选中边框显示当前目标。横竖工具栏切换会重新适配尺寸。打开工程若有未保存修改，必须先确认替换，取消会保留内容。

### Curves and clipping adjustments

Choose RGB or a channel, click to add points, and drag anchors or their round handles to edit cubic Bezier curves. Double-click an interior point to remove it. Smooth curve recalculates the current channel’s tangents; Reset restores all channels. Legacy five-point curves become editable nodes while initially retaining their piecewise-linear shape.

Alt-click the gap between sibling layers, or use the layer context menu, to toggle clipping. Consecutive clipped adjustments share the nearest underlying base and leave its transparent area unaffected. Pixel layers and groups can be bases; adjustments cannot. Clipped groups use isolated composition.

Adjustment layers show type icons, and selection borders distinguish content from mask editing. Toolbar orientation changes resize its frame. Opening another project with unsaved changes requires confirmation; Cancel retains the current contents.

图层行的眼睛始终位于最前面，后方是层级缩进、展开箭头和内容图标。组展开／收起时文件夹外观同步变化，不显示透明棋盘格。

拖动图层或组的名称到目标组行中间可放入组；拖到行上／下边缘可调整位置或移到该行所属层级。拖动期间出现的“拖到此处移出组”区域可移到根级。高亮框表示进入组，横线表示插入位置。选中组后新增图层或调整层会位于组内最上方，并展开组显示。

Eye icons stay in a fixed leading column, followed by hierarchy indentation, disclosure arrows and content icons. Folder appearance follows expansion and does not use a transparency checkerboard. Drag names onto a group’s center to enter it, or onto row edges to reorder or move to that sibling level. The root drop area moves objects out of groups. Adding a layer while a group is selected inserts it at the top and expands the group.

矩形工具勾选“填充”后会填满内部，使用当前颜色与不透明度；取消勾选恢复描边。填充受选区和图层锁定限制，并可撤销。启用了图层样式的对象在名称右侧显示fx。

清空或删除图层／组前会显示目标和确认提示，取消不改动内容，确认后仍可撤销。

Enable Fill in the Rectangle tool to fill its interior using the current color and opacity; disable it for outlines. Selections and locks still apply, and the operation supports undo. Layers/groups with enabled styles show fx beside their names. Clearing or deleting requires confirmation of the displayed targets; cancellation leaves contents intact.

多边形选区第一下点击后即可移动鼠标预览首条边。逐点点击后，起点的小圆圈提示闭合位置；至少三个点时靠近起点会高亮，点击即可闭合，也可双击或按Enter完成。草稿不自动画回起点的边，套索操作保持不变。

Polygon selections preview an edge immediately after the first click. A small start-point ring indicates closure; after at least three points, moving near it highlights and snaps the preview so clicking closes the polygon. Double-click or Enter also completes it. Drafts remain open polylines; lasso behavior is unchanged.

缩放工具提供常用百分比下拉，显示值与顶部缩放输入框一致；拖拽缩放、输入或选择预设均同步更新。

The Zoom tool offers common percentage presets and shows the same value as the top zoom field. Dragging, manual entry and preset selection stay synchronized.

在画笔模式下，Ctrl+A 全选后，Alt+Delete 用前景色填充，Ctrl+Delete 用背景色填充。绘画色板获得焦点时也可使用这三个快捷键。输入颜色数值时按键用于文本编辑。填充保留选区，无选区时作用于整个普通像素层，支持撤销。智能对象可先通过图层右键菜单栅格化，再填色。

In brush mode, press Ctrl+A to select all, then Alt+Delete for the foreground color or Ctrl+Delete for the background color. These shortcuts also work in the drawing palette. When a color text field has focus, keystrokes edit the field. Fill preserves the selection, covers the whole raster layer if there is no selection, and supports undo. To fill a smart object, rasterize it first from the layer context menu.

点击调整层或文字层行末的三角箭头，选中该层并展开属性。再次点击或切换图层即可收起。图层或组行末的 fx 打开置顶样式窗口。

Click the triangle on an adjustment or text layer to select it and expand its properties. Click again or switch layers to close the properties. A layer or group’s fx badge opens the always-on-top style window.

亮度／对比度调整提供数值框和滑条：亮度-150～150，对比度-50～100。两者同步更新；旧工程超出新对比度范围的值会保留到主动编辑。

Brightness/Contrast offers synchronized fields and sliders: brightness −150 to 150, contrast −50 to 100. Legacy out-of-range contrast values remain unchanged until edited.

色阶框提供输入直方图及黑场、Gamma、白场滑块，下方可调输出黑白值；数值框和滑块相互同步。直方图在展开时按输入内容生成，重新展开可刷新。色相／饱和度／明度通过对应彩色滑条或数值编辑。

Levels provides an input histogram, black/Gamma/white handles and output black/white controls, all linked to numeric fields. The input histogram is generated on opening; reopen to refresh it. Hue, saturation and lightness use colored sliders with numeric entry.

父组隐藏时，子图层和嵌套组的眼睛显示灰色、不高亮；各对象自身的显示开关仍保留，恢复父组后按自身标记显示。

When a parent group is hidden, children’s eye icons turn gray without highlighting. Their own visibility flags remain intact and take effect when the parent is shown again.

### 普通图片与 PSD / Images and PSD

看图时切到 **RGB**，带独立 Alpha 通道的静态 PNG 或 TGA 会在图片信息行显示 **Alpha Bleed**。点击即可把边缘颜色扩到全透明像素，原位保存并刷新预览，可用同一行的「撤销」还原。只有调色板或色键透明的 PNG 不提供此操作。

In **RGB** view, static PNG and TGA files with a separate alpha channel show **Alpha Bleed** in the image information row. It extends edge colors into fully transparent pixels, saves the file in place and refreshes the preview. Use **Undo** in the same row to restore the original. Palette transparency and PNG color keys do not qualify.

打开普通图片或 PSD 后点“编辑图像”，默认进入 **Image**。左上角 **Image / Tile** 切换会保留两边的编辑和撤销记录。打开 `.uytile` 工程只进入 Tile。Image 中的画布使用原图尺寸，文字到边缘裁切。需要四方连续文字水印时切到 Tile 并选择矩形。

窗口标题随 Image / Tile 和文件名变化。可以把一张或多张本地图片拖到画布或图层列表，每张成为一个普通图层。小图居中，超出画布时等比缩小。Tile 中拖到素材库边框内会加入素材库，拖到画布则放入当前格。只切页、选格或调整预览后可直接退出。新建画布、落笔、编辑图层或应用拆分后，关闭时会提示未保存的修改。

**画布尺寸**和**图像大小**均可按百分比或像素输入目标宽高。锁定比例时宽高联动，解锁后可分别设置。切换单位会保留目标尺寸。

**画布尺寸**默认使用像素，宽高独立。勾选“相对”后，比例锁自动解锁并禁用，宽高分别表示增减量。以 128 × 64 px 的画布为例，宽填 +32 px、高填 −16 px，结果是 160 × 48 px。改用百分比时，同一组增减量显示为 +25% 和 −25%。填 0 保留该方向尺寸。取消“相对”会显示目标宽高，此时可手动重新锁定比例。九点锚点决定哪一侧固定，默认居中。新扩展的区域透明，已有像素保持原大小。

**图像大小**默认按百分比等比缩放整张图。“邻近（硬边缘）”适合像素画，“两次线性”（Bilinear）、“两次立方”（Bicubic，默认）和“兰佐斯（Lanczos3）”可平滑插值。两种尺寸操作都在点击“确定”后更新图层及其蒙版，一次撤销即可恢复。图层样式保留原有像素参数。

**透明度** 默认勾选。取消勾选后，画布按背景色预览，旁边的提示显示实际填充色。保存普通图片时，透明像素填为该色，半透明边缘按透明度混合。分层 PSD 和合成 PSD 始终保留透明度。重新勾选可恢复编辑中的透明内容。JPEG 始终输出不透明图像，勾选 透明度 时使用白底。

**保存**（Ctrl+S）写回当前文件。**另存为**（Ctrl+Shift+S）可选择 PNG、JPEG、WebP、BMP、TGA 或 PSD，之后的保存会写回新文件。“PSD（像素图层）”保留像素图层、受支持的可编辑样式和合成预览，同类描边与投影按原顺序保存。含调整层时可另存为合成 PSD。有可用像素缓存的 Photoshop 原生文字会作为独立像素图层打开，编辑后需另存。嵌入或链接的智能对象使用 PSD 内的缓存显示。可移动、显示或隐藏、锁定、修改混合模式，并在编辑其他图层后保存。右键图层名称选择「栅格化智能对象」并确认，可将画布内的像素转换成普通图层。内部编辑与普通图层转智能对象暂不支持。若文档只能读取合成图，或保存会合并现有智能对象，可导出 PNG 等普通图片，PSD 写入会停止。分层 PSD 支持 8 位 RGB。

Image 和 Tile 的主绘制区支持像素标尺。按 **Ctrl+R** 开关标尺，从顶部拖出水平辅助线，从左侧拖出垂直辅助线。使用移动工具调整已有辅助线，拖回标尺可删除。按 **Ctrl+;** 开关青色辅助线的显示。辅助线随当前会话保留。文字工具 **T** 位于缩放工具之前。

按 **T** 后单击画布可在点击位置开始输入文字，单击已有文字则编辑原图层。点击输入框外确认，新文字会放到图层列表最上方。段落页使用对齐、缩进和间距图标，悬停可查看名称。

画布文字沿基线输入。新建点文字按 **Enter** 手动换行，多行使用段落对齐设置。文字层的整个内容外框都可以点击，包括字间空白。

Image 中按 **U** 拖出矢量矩形，可调整宽高、统一圆角和填充颜色。按 **A** 切换「路径选择」和「直接选择」。用路径选择点中一个形状，从内部、边缘或锚点拖动可平移整条子路径。同层有多个形状时，**Ctrl+J** 将选中形状原位复制到新层，**Ctrl+Shift+J** 将它从原层剪切到新层。

用直接选择单击一个锚点，或从锚点外拖框选择多个。实心点表示已选，按住 **Shift** 可加选。拖动任一已选点可一起移动这些点。单独改变参数矩形的部分锚点或曲线手柄时会提示转换；取消可保留矩形和圆角。按 **P** 点击放置钢笔锚点，点回第一个锚点或按 Enter 闭合。**K** 用于像素框画，Image 拖矩形，菱形 Tile 拖菱形。

Open an ordinary bitmap or PSD and choose **Edit Image**. **Image / Tile** keeps each tab’s edits and undo history. A `.uytile` project opens only in Tile. Image uses the original canvas size and clips text at its edges. Use a rectangular Tile to make a seamless watermark.

The title shows the active tab and filename. Drop local images on the canvas or layer list to add one pixel layer per file. Images are centered and scaled down proportionally when needed. In Tile, dropping on the canvas adds content to the selected cell. Dropping inside the material library adds a material. Switching tabs, selecting cells and adjusting previews alone lets you close directly. Creating a canvas, painting, editing layers or applying a split prompts for unsaved changes on close.

In Tile settings, **Multi-Tile** arranges cells for repeating and painting. **Split Tile** starts at 1×1 with the original image intact. Select 2×2 to preview guides, then choose **Apply split** to create four independently editable regions. Rectangles split across rows and columns. Diamonds split equally along both diagonal axes. A 64×32 diamond yields four 32×16 diamonds. Cell widths and heights must be even. Pixel layers and masks split individually. Documents with text or active FX offer **Merge visible layers and split**. Undo restores the complete original.

**Canvas size** and **Image size** accept target dimensions in pixels or percentages. Link the dimensions to maintain the original aspect ratio, or unlink them to set each independently. Switching units preserves the target dimensions.

**Canvas size** starts in pixels with independent dimensions. Select **Relative** to unlock and disable the aspect ratio control. Enter the amount to add or remove on each axis. For a 128 × 64 px canvas, +32 px in width and −16 px in height gives 160 × 48 px. Switching to percentages shows the same changes as +25% and −25%. Zero keeps that dimension. Clearing **Relative** shows the target dimensions and lets you relink them manually. The nine-point anchor determines which side stays fixed and defaults to the center. New space is transparent and existing pixels retain their size.

**Image size** scales the entire image and starts in percentages with the aspect ratio locked. Nearest Neighbor preserves hard pixel edges. Bilinear, Bicubic (default) and Lanczos3 provide smooth interpolation. Choose **OK** in either panel to update layers and masks in one undo step. Layer styles retain their pixel settings.

**Transparency** is on by default. Turn it off to preview the background color and fill transparent areas with that color when saving a flat image. Both layered and composite PSDs always retain transparency. Partially transparent edges blend with the background. Turning Transparency back on restores the transparency in the editable document. JPEG is always opaque and uses white when Transparency is on.

**Save** (Ctrl+S) writes to the current file. **Save As** (Ctrl+Shift+S) changes the current path and offers PNG, JPEG, WebP, BMP, TGA and PSD. Choose **PSD (pixel layers)** to preserve raster layers, supported editable styles and a composite preview. Multiple strokes and drop shadows retain their order. Documents with adjustment layers can be saved as a composite PSD. Native Photoshop text with usable cached pixels opens as separate pixel layers and requires Save As. Embedded and linked smart objects use their cached PSD pixels. Move them, toggle visibility or locks, change their blend mode, and save after editing other layers. Right-click a layer name and confirm Rasterize smart object to turn its on-canvas pixels into a raster layer. Editing the source or converting a raster layer to a smart object is currently unavailable. If the document opens as a composite or saving would flatten a smart object, PSD writing stops. You can still export PNG or another flat image. Layered PSD supports 8-bit RGB.

The main Image and Tile canvases have pixel rulers. Use **Ctrl+R** to toggle the rulers. Drag from the top ruler for a horizontal guide or from the left ruler for a vertical guide. Use Move to reposition an existing guide and drag it onto a ruler to delete it. **Ctrl+;** toggles the cyan guides. Guides belong to the current editing session. The Text tool (**T**) sits before Zoom.

Press **T** and click the canvas to enter text at that position, or click existing text to edit its layer. Click outside the field to confirm and place new text at the top of the layer list. Hover over the paragraph alignment, indent and spacing icons to see their labels.

Type along the baseline on the canvas. Press **Enter** to add a line to point text. Paragraph alignment applies to multiple lines. Click anywhere inside a text layer’s content bounds, including the spaces between letters, to edit it.

In Image, press **U** to draw a vector rectangle with adjustable width, height, corner radius and fill color. Press **A** to switch between Path Selection and Direct Selection. With Path Selection, drag inside a shape, on its edge or from an anchor to move that subpath. In a layer with several shapes, **Ctrl+J** copies the selected shape in place to a new layer. **Ctrl+Shift+J** cuts it to a new layer.

With Direct Selection, click an anchor or drag a box from outside an anchor to select several. Selected anchors are solid, and **Shift** adds to the selection. Drag any selected anchor to move the selected set. Editing part of a live rectangle or dragging a curve handle asks for confirmation before conversion. Cancel to keep its rectangle properties. Press **P** to place Pen anchors and click the first anchor or press Enter to close the path. **K** draws pixel rectangles in Image and pixel diamonds in diamond Tile mode.

### 录屏设备选择 / Recording devices

摄像头、麦克风列表显示设备名称，可选择“无”。麦克风选“无”或设备不存在时，“录制麦克风”自动取消并禁用。连接设备后点击扫描，再选择设备并勾选录制；不会自动改用其他麦克风。开始录制前会再次检查设备。系统声音由独立开关控制。

Camera and microphone lists show friendly device names and offer None. Choosing None or losing the selected microphone disables microphone recording. After connecting a device, scan, select it and enable recording; another microphone is never selected automatically. Devices are checked again before recording. System audio has an independent switch.

## 悬浮视频关闭与快捷键 / Floating video close controls

悬浮视频开启置顶及鼠标穿透后，左上三横线和右上关闭按钮保持显示并可点击，视频和其他区域继续穿透；菜单打开时菜单本身可操作。全屏仍按原有布局隐藏小窗 X。

With always-on-top and click-through enabled, the top-left menu and top-right close button remain visible and clickable. Video and other regions remain click-through, while an open settings menu stays interactive. Fullscreen retains its existing layout without the floating X.

三横线菜单最后一行为“老板键”，默认 Ctrl+Q：按一次最小化悬浮窗并暂停，再按恢复原位置、尺寸和全屏状态；原来在播放则继续播放，原来已暂停则保持暂停。右上角 × 仍关闭并暂停，不改变主窗口状态。点击组合键按钮后直接按新组合键，按 Esc 取消设置而不返回页签；有效修改即时生效并自动保存。字母／数字需 Ctrl 或 Alt，也支持功能键；单独 F11 保留给全屏，F12 不可使用。设置期间暂时停用已注册老板键，避免误触发。旧的关闭快捷键自定义组合自动迁移为老板键，修改仍即时生效并自动保存。

The final menu row configures the boss key, default Ctrl+Q. Press once to minimize and pause the floating player; press again to restore its position, size and fullscreen state, resuming only if it was previously playing. The top-right X still closes and pauses without changing the main window. Click the binding and press a new combination; Esc cancels editing without returning to the tab. Valid changes apply immediately and save automatically. Letters/digits require Ctrl or Alt; function keys are supported, with bare F11 reserved for fullscreen and F12 unavailable. The boss key is suspended while editing. Existing custom close bindings migrate automatically to the boss key.

Windows 下只在悬浮播放器存在期间注册为全局快捷键，因此穿透、失去焦点及最小化后仍可用老板键切换。关闭小窗会暂停并保留播放位置，不退出主程序、不唤醒主窗口；返回页签／关闭小窗会释放注册。若组合键被其他程序占用，菜单显示不可用提示，可悬停查看原因并更换组合键。其他平台仅窗口内响应，不宣称全局支持。

On Windows the binding is registered globally only while the floating player exists, so it also toggles while unfocused, click-through or minimized. Closing pauses and retains playback position without quitting or restoring the main window. Returning to the tab or closing releases registration. An occupied binding shows an unavailable warning in the menu; hover for details and choose another combination. Other platforms provide window-local handling only.

### 网络播放等待与选集面板 / Network buffering and episode panels

若网络视频在播放中断流或缓冲长时间没有新数据，程序会有限重连；同一位置附近最多自动重连 3 次，之后保留错误并提供重试，避免一直转圈。手动暂停时不会自动恢复播放。兼容的 FFmpeg 会对失败的 HLS 分片额外重试 2 次；这不能修复永久缺失、过期或无权访问的分片。

Network video uses bounded reconnection if playback stalls or buffering receives no new data for an extended period. It attempts at most three automatic reconnections near the same position, then leaves an error for manual retry. Manual pause never triggers automatic playback. Compatible FFmpeg versions retry failed HLS segments twice; this cannot repair permanently missing, expired or unauthorized segments.

播放使用解码帧的真实呈现时间，并按音频输出进度调度画面；字幕预览保留原始时间偏移。网络进度跳转仍需重新打开输入，实际等待受线路、分片和关键帧位置影响。

Playback schedules decoded frames by their presentation timestamps against audio output progress; subtitle previews preserve the original timing offsets. Network seeks still reopen the input, so their latency depends on the source, segments and keyframe positions.

网络视频在数据不足时保留画面，积累储备后自动继续。普通网络视频显示缓冲转圈，TVBox 保留静止画面。手动暂停不会被缓冲完成打断；暂停或分片间歇时显示 0 KB/s 不代表故障。持续或反复缓冲时显示短暂的慢源提示，可尝试其他线路。首播和进度跳转以约 0.25 秒的音画共同储备为恢复目标；断流恢复目标从约 0.5 秒开始，短时间反复断流时增至 1、2 秒，不额外强制等待固定秒数。这里的秒数是媒体储备目标，不是加载耗时保证；音频预读与播放队列各最多 4 秒，视频解码队列上限 64 MiB／2 秒／120 帧，高分辨率下实际时长会缩短。短片尾允许提前排空。兼容的 FFmpeg 另设 512 包压缩输入预读，缓存时长取决于源，并非一分钟保证。

TvBox 播放页使用与播放列表一致的侧栏和全宽底部控制栏。侧栏可以收起，边缘可拖动调整；全屏时使用右侧半透明面板，并随控制栏自动隐藏。影片名称后的收藏按钮即时保存到当前工程；历史／收藏卡片显示来源，红色关闭图标分别删除历史或取消收藏。

Network playback retains the last frame while refilling, then resumes automatically. Standard network videos show a spinner. TVBox keeps the frame still. Refilling never cancels a manual pause; zero throughput while paused or between segment downloads is normal. Sustained or repeated buffering shows a brief slow-source notice. Startup and seeking target roughly 0.25 seconds of joint audio/video reserve. Recovery starts with about 0.5 seconds, rising to one or two seconds for repeated underruns, without an additional fixed waiting period. These are media reserve targets, not loading-time guarantees. Audio read-ahead and playback queues are each capped at four seconds; decoded video is capped at 64 MiB, two seconds or 120 frames, so higher resolutions may shorten its reserve. Short final tails can drain without a full reserve. Compatible FFmpeg versions also use a 512-packet compressed input queue, without a guaranteed duration or one-minute cache.

TvBox playback shares the playlist sidebar layout and full-width transport bar. The sidebar collapses and resizes; fullscreen uses a translucent panel that follows control visibility. Favorites beside the film title save immediately to the project. History and favorite cards show their sources; red close icons remove the corresponding history or favorite entry.

### TVBox 播放出错后如何继续 / Resuming TVBox playback after an error

TVBox 解析播放地址、播放出错或重连时，底部控制栏仍可使用。可以切到上一集或下一集（如有）、退出全屏、调节音量或倍速。

重连同一集时，播放器会静止显示最后一帧，直到收到新画面。等待期间不在画面上循环播放加载动画。

- 点击“播放”会尝试重新连接，从中断处继续播放。
- 点击进度条，或拖动后松开，可从指定位置重试。重连期间可再次调整，以最后一次选择为准。
- 尚未取得总时长时，播放器会先记住所选比例，取得时长后再换算成播放时间。没有固定时长的直播只能重连，无法定位到指定时间。

The TVBox control bar stays active while a playback URL loads, after a playback error and during reconnection. You can switch to the previous or next episode if available, exit full screen, or adjust the volume or speed.

When reconnecting to the same episode, TVBox keeps the last frame on screen until a new one arrives. No loading animation plays over the image while you wait.

- Press Play to reconnect and resume where playback stopped.
- Click the timeline or drag and release to retry from a specific point. If you change the position while reconnecting, the last selection takes effect.
- Until the duration is known, TVBox keeps the selected percentage and converts it to a time once the duration becomes available. Live streams with no fixed duration can reconnect but cannot seek to a specific time.

### 影视主页与搜索返回 / Film home and search return

“主页”优先显示订阅已有的豆瓣推荐；点击推荐海报按片名跨站搜索，当前播放站点优先。搜索侧栏“全部显示”右侧的“返回影视”恢复之前的浏览列表。普通站点分类影片仍进入详情。

第一排显示当前阶段及等待用时，可区分订阅准备、站点读取、详情和海报加载。站点切换先显示已有缓存并后台刷新，刷新失败保留缓存；等待超过 10 秒可手动停止并返回上一页，不再到 15 秒就强制失败。首次订阅准备可能更久，单批最多并发启动 3 个来源，整体准备期限按来源批数计算，每批约 60 秒。失败状态悬停显示原因。

Home prefers the subscription's existing Douban recommendations. Clicking a recommendation searches by title across sites, prioritizing the selected playback site. Back to films, beside Show all in the search sidebar, restores the previous catalog. Ordinary site entries still open their details.

The top status area identifies the current stage and elapsed time. Switching catalogs displays cached content first and refreshes it in the background. Failed refreshes retain the cache. After ten seconds, Stop loading returns to the previous view; there is no automatic fifteen-second cutoff. Initial subscription preparation can take longer, with up to three source startups in parallel and an approximately 60-second preparation budget per source batch. Hover over a failure status for its reason.

点击工程左上标题可直接编辑，修改即时保存；按回车或点击别处结束，空白名称恢复 TvBox。此操作只修改工程内部标题，不重命名文件或页签。

Click the project heading to edit its title. Changes save immediately; Enter or clicking elsewhere ends editing. Blank titles fall back to TvBox. The file and tab names stay unchanged.

### TvBox 页面缓存与悬浮选集 / Catalog cache and floating episodes

成功加载的站点分类会缓存已加载页和滚动位置，再次切换先显示缓存，再后台刷新。刷新失败继续使用缓存。等待超过 10 秒后可点击“停止加载”恢复上一个页面，完成或失败后不显示该按钮；不再因为达到 15 秒就强制失败。缓存保存轻量列表信息，不能代替影片播放地址或视频文件。

详情页在中间区域统一滚动简介与全部剧集，顶部操作与底部设置固定。播放侧栏独立使用纵向片头片尾设置；订阅与站点管理位于“设置”页。悬浮窗默认收起选集，展开后在窗口中部显示分段和固定编号按钮，其他设置需回普通页签或全屏操作。

Successful site catalogs retain loaded pages and scroll positions. Revisiting shows cached results while refreshing in the background; refresh failures keep the cache. After ten seconds, Stop loading returns to the previous view. The action disappears on completion/failure, and there is no automatic fifteen-second cutoff. Catalog metadata does not replace playback URLs or downloaded video files.

Details use one middle scroll region for the synopsis and all episodes, with fixed top and bottom controls. Playback sidebars use separate vertical intro/outro controls, and subscription and site management live under Settings. Floating episode selection starts collapsed and expands over the middle of the window, showing only ranges and numbered buttons. Use the regular tab or fullscreen for other settings.

切换视频页签（含组内成员）会独立暂停并保留解码器 5 分钟，超时释放；返回按原播放状态和进度恢复。悬浮播放保持独立。

Switching video tabs, including group members, pauses each independently and retains its decoder for five minutes before releasing it. Returning restores its previous playback state and position. Floating playback remains independent.


### 影视来源、过刻与海报 / Film sources, Guoke and posters

- 最多保存并启用 16 条来源，每批并发准备 3 条。CatPaw JS 与 CMS / JSON 使用独立卡片；名称、地址、启用状态即时自动保存，地址变化的后台重载短暂防抖。各卡片可单独刷新／删除，也可刷新全部。不同订阅的同名站点和后台数据按来源身份隔离，旧工程首次读取会迁移原订阅并保留旧站点身份、收藏和观看历史。
- CMS 单接口直接加入一个站点；多站点 JSON 导入 `sites` 中兼容的 HTTP/HTTPS CMS 条目，可携带站点名称与请求头。支持分类、分页、关键词搜索、详情、现有多播放线路与剧集直链。XML、加密配置、JAR／DEX 与普通 JS Spider 不在此支持范围；播放地址可使用配置中的 JSON 解析与 WebView2 网页嗅探；普通 `urls` 多仓导航也不是 `sites` 多站点列表。不能仅凭文件后缀是 JSON 判断兼容。
- 本地 CatPaw `.js`／`.cjs` 需要同名 `.config.js`／`.config.cjs` 伴随配置；可选 MD5 旁文件存在时必须验证，远程订阅仍验证脚本与伴随配置。来源的基本启用开关只控制本程序使用，不替代提供者的账号、验证码或高级网站配置。
- “过刻”记住本次打开时最近选择的收藏／历史子页签，数量实时按工程记录更新；删除历史不删除收藏，取消收藏不删除历史。回到影视时恢复之前浏览位置。
- 海报复用 HTTP 连接，最多 8 个并发，虚拟网格只为可见行及下一行排队；滚动后优先新视口，尚未发送的旧任务会丢弃。按行等图片就绪后一起显示，最多等待约 600ms，随后已有图片和失败占位可先显示，避免单个慢源卡住整行。每图请求最长 12 秒、连接最长 4 秒。
- 海报内存缓存最多 200 张；缩略图最长边界 280×420。应用网络缓存中的 `tvbox-posters` 保存最多 256 个 PNG／64MiB，最长 7 天，可由现有缓存清理入口清理。原图响应上限 8MiB、解码宽高上限 8192、解码分配上限 64MiB；不缓存原视频或自动下载影片。

- Store and enable up to 16 sources, preparing at most three in parallel. CatPaw JS and CMS / JSON have separate cards. Names, addresses and enable switches save immediately; address-triggered service reloads use a short debounce. Refresh/delete individual sources or refresh all. Source identities isolate duplicate site names and backend data. Legacy projects migrate their original subscription while preserving site identities, favorites and history.
- A CMS API creates one site. Multi-site JSON imports compatible HTTP/HTTPS CMS entries from sites, including names and request headers. Categories, paging, keyword search, details, existing playback lines and direct episode media URLs are supported. XML, encrypted configs, JAR/DEX and ordinary JS spiders are excluded; configured JSON resolvers and WebView2 webpage sniffing are supported. A urls warehouse-navigation JSON is not a sites document; a JSON extension alone does not establish compatibility.
- Local CatPaw .js/.cjs entries need matching .config.js/.config.cjs companions. Optional MD5 sidecars are verified when present; remote script and companion MD5 checks remain required. Native enable switches control this app, not provider accounts, captchas or advanced website settings.
- Guoke retains the last selected Favorites/Watch history subtab during the current opening, with live project counts. Removing history and removing favorites remain independent. Returning to films restores the earlier browse state.
- Posters reuse HTTP connections with at most eight concurrent requests. Only visible rows and the next row are queued; scrolling prioritizes the new viewport and discards unsent obsolete work. Rows reveal together when ready or after about 600ms, allowing ready images and failure placeholders through if a source is slow. Requests time out after 12 seconds, with a four-second connection limit.
- Memory holds at most 200 thumbnails, bounded to 280×420. The managed network-cache tvbox-posters directory holds at most 256 PNG files/64MiB for seven days and is covered by cache cleanup. Original responses are limited to 8MiB, dimensions to 8192 per axis and decode allocation to 64MiB. Posters do not download or cache films.

重新打开影视工程或新建影视页签时直接进入站点主页，不恢复上次搜索。搜索旁的 × 清空关键词并退出当前搜索，返回搜索前列表；搜索历史保留。

Reopening a film project or opening a new film tab starts at the site home page. The × beside Search clears the query and exits the current search, returning to the previous catalog while keeping search history.

搜索历史每条后的 × 仅删除该条并自动保存。The × after each search history item deletes only that entry and saves immediately.

网络播放工具栏的“播放地址”悬浮显示当前视频输入地址，点击复制；缓存播放可显示本地路径。

In the network playback toolbar, hover over Playback URL to view the current video input address and click to copy it. Cached playback may show a local path.

### 视频速率、恢复与站点管理 / Video speed, recovery and site management

- 视频底部点击当前倍速，选择 1、1.25、1.5、1.75、2、2.5、3、4 倍，即时生效并保持当前位置。暂停时切换仍保持暂停；影视／列表换集及同集故障恢复保留本次倍速。编辑预览、图片序列和 GIF 保持原速；非 1 倍暂不接入实时语音识别，普通字幕仍随媒体时间显示。
- 影视播放失败时会有限尝试重新向站点解析同集地址，保留目标进度与暂停状态。“重试”会重新解析并从原位置播放；故障后点同集也保留进度。正常换集仍从开头；源失效或索引不准时可能仍需换线路。
- “站点管理”入口单独管理筛选和启用，设置页保留订阅与组件。名称模式剧集按区域宽度多列排列，长名称省略，悬浮查看全文。

- Click the current playback speed to choose 1, 1.25, 1.5, 1.75, 2, 2.5, 3 or 4x. Changes apply at the current position and preserve pause state. Episode/playlist switches and recovery retain the session speed. Editing, image sequences and GIF remain at normal speed; live speech recognition does not receive playback PCM at non-unit speeds. Ordinary subtitles still follow media time.
- Film playback failures can trigger a bounded request for a fresh address for the same episode, retaining position and pause state. Retry resolves the episode again and plays from the retained position. Selecting the same failed episode also keeps position; a normal episode switch starts at the beginning. Unavailable sources and inaccurate seek indexes may require switching lines.
- Site management has its own entry for filtering and enabling sites; subscriptions and components remain in Settings. Episode names use responsive columns with truncated long labels and full hover text.

站点管理随可用窗口宽度排列为 1–4 列，滚动条在页面最右侧；标题与站点搜索在顶部同排居中，长名称悬浮查看全文。

Site management uses 1–4 columns according to the available width, with the scrollbar at the right edge. The heading and site search share a centered row; hover over truncated names to see the full text.

### 网络后台缓冲 / Network read-ahead

普通点播 HLS 会按当前媒体进度在磁盘预取约 30 秒的压缩分片，并边下载边播放，不要求等满 30 秒再起播。高码率占用更多磁盘，内存保留原解码帧上限；整段分片可使窗口略超 30 秒。播放前进或跳转后清理旧缓存，暂停时补齐当前窗口后停止预取。直播、字节范围／变量清单、特殊 Cookie 及其他协议保留原方式；网速持续低于码率时仍可能卡顿。

Regular VOD HLS prefetches about 30 seconds of compressed segments on disk relative to the current media position. Playback can read while downloading and does not wait for a full window at startup. Higher bitrates use more disk; decoded-frame memory limits remain unchanged. Whole segments can extend the window slightly. Old files are removed as playback advances or seeks; pausing fills the current window and then stops prefetching. Live streams, byte-range/variable playlists, special Cookie rules and other protocols retain their existing path. Sustained bandwidth below the bitrate can still cause stalls.

倍速菜单在按钮上方展开，再次点按钮或点击外部关闭。全屏／悬浮的返回按钮位于模式按钮之后；悬浮剧集面板限宽、限高并贴在右侧。
The speed popup opens above its button and closes on another click or an outside click. Return follows the fullscreen/floating controls; the floating episode panel has bounded dimensions and sits against the right edge.

### 多视频悬浮 / Multiple floating videos

不同视频可各自打开独立悬浮窗，主窗口切页后继续播放。每个窗口分别保留音量、倍速、进度、位置和尺寸。第二个视频进入全屏时，前一个全屏视频会恢复到原悬浮窗并继续播放；任意时刻只有一个视频全屏。关闭某个悬浮窗只暂停该视频，返回页签不关闭其他窗口。

老板键全体共用：按一次隐藏并暂停所有悬浮窗，再按一次恢复全部，分别恢复原来的播放／暂停状态及原全屏窗口。任一悬浮窗修改快捷键都会同步共用；置顶和透明度仍按窗口独立使用。

Different videos can use independent floating windows and continue playing while the main tab changes. Each retains its volume, speed, position and geometry. Entering fullscreen for a second video restores the previous fullscreen video to its original floating window without stopping playback; only one video is fullscreen at a time. Closing one floating window pauses only its video; returning to a tab leaves the others open.

The boss key is shared by all floating windows: hide and pause all, then restore all with their individual prior play/pause states and the previous fullscreen window. Changing the shortcut in any window updates the shared binding. Topmost and opacity remain window-specific.

缓存桥接不兼容时会从原进度自动尝试直读；原始源本身失效仍可能需要重新解析或换线路。搜索框内右侧图标清除当前搜索，历史删除使用矢量图标；点击历史词条后收起建议面板。
An incompatible buffering bridge can fall back to direct playback at the retained position. An unavailable origin may still require resolving the source or switching lines. The icon inside the search field clears the current search; history delete controls use vector icons and selecting a history item closes suggestions.


### 播放地址解析与恢复 / Playback resolution and recovery

- 兼容订阅中的 parses／flags、站点或播放结果中的 playUrl、json: 与 parse:名称；JSON 解析读取 url 或 data.url 并保留请求头。WebView2 后台加载播放页，按视频 URL 或响应 MIME 嗅探，保留 UA、Referer、Cookie、Origin、Authorization，执行配置的 click 脚本。按站点选择解析器；聚合类型只兼容依次尝试已有 JSON／网页解析项，不执行安卓 JS 扩展。
- 网页嗅探需安装 Microsoft Edge WebView2 Runtime，一次只运行一个隐藏会话，每个候选最长 15 秒，整体最长 30 秒／最多 8 个候选；站点本身取址请求另有超时。停止或关闭播放页会取消嗅探；不自动安装运行时。浏览器配置保存在应用配置目录的 webview2-video，源站失效、登录／验证码、DRM／blob-only 媒体仍可能不可用。
- 错误后的重试、中央播放和重新点当前集数统一重新取址并保留当前进度、倍速及音量。长暂停（约 60 秒）恢复、长时间离开页签或后台连接已结束时，影视播放重新取址；短暂停正常恢复。重新解析成功不代表源站一定可用。
- 每个视频保持独立音量与静音状态；页签转悬浮／全屏沿用同一播放器的当前音量。调整仅更新该视频；最近一次主动调整仍用于新播放器的默认音量。
- 普通／全屏／悬浮列表最小宽度按四个数字按钮计算；实际窗口不足时服从可用空间。悬浮列表展开也显示播放线路。缓存已有分片且暂未发生新下载时显示 0 KB/s，不将磁盘读取虚报为网络速度。

- Subscription parses/flags and site/result playUrl support json: and parse:name selection. JSON resolvers accept url or data.url and retain playback headers. Hidden WebView2 sessions detect media URLs or video response MIME types, retain UA/Referer/Cookie/Origin/Authorization and execute configured click scripts. Aggregate modes sequentially try compatible JSON/web entries; Android JS extensions are not executed.
- Web sniffing requires Microsoft Edge WebView2 Runtime. One hidden session runs at a time, with at most 15 seconds per candidate and 30 seconds/eight candidates overall; the site's own play request has a separate timeout. Stop/close cancels sniffing. The runtime is not installed automatically. The browser profile lives in webview2-video under the app configuration directory. Failed sources, login/challenges, DRM and blob-only media may remain unavailable.
- After an error, Retry, the central Play button and selecting the current episode obtain a fresh URL while retaining position, speed and volume. Resuming a long pause (about 60 seconds), a long tab absence or a closed background stream refreshes film playback; short pauses resume normally. A successful resolver does not guarantee that the source is available.
- Volume and mute are independent per video. Moving a tab to floating/fullscreen retains its current volume. Only that player changes; the last deliberate adjustment remains the default for new players.
- Normal, fullscreen and floating episode panels reserve a minimum width for four numbered buttons when space permits. Floating panels also show playback lines. A warm cache without new traffic displays 0 KB/s; disk reads are not counted as downloads.


播放错误详情默认隐藏，发生错误时在播放地址旁显示红框红字按钮，点击后可查看详情及重试；恢复后按钮隐藏。悬浮剧集列表只显示线路、分组和数字按钮，设置仍在普通／全屏面板中。面板收起只横向滑动裁剪，不缩窄内容使其增高。影视同位置失败会有限重新取址（最多 3 次并退避），探测等待不视为用户暂停。

Playback error details are hidden behind a red outlined/text button beside the playback address; the button disappears after recovery. Floating episode panels show only lines, groups and numbered buttons, with settings retained in normal/fullscreen panels. Collapse slides and clips fixed-size content. Film recovery retries a failed position at most three times with backoff; metadata waits preserve playback intent.

鼠标穿透生效时，悬停悬浮窗设置／关闭按钮不会唤出播放控制或剧集箭头；解除穿透后恢复。切换穿透开关会立即收起设置菜单。

While floating click-through is active, hovering Settings or Close does not reveal playback controls or the episode arrow. Disabling click-through restores normal behavior. Toggling click-through closes Settings immediately.


### 播放字幕开关 / Playback subtitle toggles

普通播放字幕采用独立透明层，不因开关、换轨或改字幕样式停止音视频。字幕按已显示视频帧的媒体时间定位，拖动重新定位，暂停停在当前时点，倍速随视频推进。加载字体时可能暂时没有字幕，视频继续播放；字幕绘制失败在字幕状态中提示。字幕层目前最高 1920×1080／30fps，高帧率 ASS 动效受此限制；视频编辑预览和导出继续使用原字幕烧录流程。字幕关闭时释放独立绘制进程。

Normal playback subtitles use a separate transparent layer, so toggling, changing tracks or styles does not stop audio/video. Timing follows the displayed video frame, seeks reset the subtitle position, pauses hold it, and speed follows media progress. Font loading may briefly leave subtitles absent while video continues; rendering failures appear in subtitle status. The overlay is currently capped at 1920×1080/30 fps, limiting high-frame-rate ASS effects. Editing previews and exports retain the burn-in pipeline. Disabling subtitles releases the rendering process.


### 独立搜索页签 / Dedicated Search tab

顶部快捷搜索与搜索页内输入共用关键词，提交后自动进入搜索页签。未搜索或点击输入框 × 清空后，页面平铺所有已保存搜索历史（沿用最多 20 条），随后显示当前源的推荐及热门词。历史自动保存在工程中，可单删或清空；清除当前搜索只清关键词和结果。搜索与影视等导航分开，切换保留结果及筛选，后台搜索不会抢回页签。通过影视页签返回浏览，不再使用返回影视按钮。推荐／热门来自源站，没有数据时不伪造近期榜单。

Header and Search-page fields share their keyword; submitting opens the Search tab. Before searching or after clearing with ×, the page shows all saved history (up to the existing 20-entry limit), then source-provided recommendations and hot words. History saves to the project and supports individual deletion or clearing. Clearing the current search removes only keyword/results. Tab switching retains results and filters, and background replies do not steal navigation. Use the Films tab to return to browsing. Missing source trend data is not replaced with invented rankings.

### 视频解码尺寸 / Video decode resolution

视频按源分辨率解码输出，适应窗口、原尺寸与自由缩放沿用现有显示插值。高分辨率视频及多开窗口会增加内存／显存开销；网络预缓冲仍保存压缩分片。

Video decoding preserves source resolution. Fit, native size and free zoom retain the existing display interpolation. High-resolution videos and multiple windows use more memory/VRAM; network prebuffering still stores compressed segments.

视频 GPU 显示低于 50% 时使用抗锯齿缩小采样；门槛按物理像素计算，50%及以上保持原采样。此处理不包含降噪、锐化或超分辨率。

GPU video display uses antialiased reduction below 50%, measured in physical pixels. Sampling at 50% or above stays unchanged. This does not add denoising, sharpening or super resolution.

### 独立影片详情 / Separate film details

影视或搜索列表点击影片后，详情显示在独立片名页签；列表保留，切回可继续浏览。详情页签复用并显示最后选择的影片，长标题截断且可悬浮查看全名。收藏按钮在片名后。过刻打开播放不会替换详情。首次未打开影片及重开工程时不显示此详情页签。

Selecting a film from browsing or search opens a separate title tab while preserving the list. This tab shows the last selected film; long titles are truncated with a tooltip. Favorites appears beside the title. Guoke playback leaves details unchanged. The details tab stays hidden until a film is opened and is not restored when reopening the project.

### 首页与搜索推荐来源 / Home and search recommendation source

影视设置中可选首页／推荐页数据来源：自动优先启用的豆瓣来源、跟随当前站点，或指定已启用站点。设置自动保存并同时控制首页推荐海报及搜索页推荐／热门；播放站点和分类继续独立。未提供豆瓣接口的订阅无法凭空获取豆瓣数据。选定站点被禁用或删除时回退当前站点；源接口故障仍可能无法加载推荐。

Film settings let you choose an enabled recommendation site, automatically prefer an enabled Douban source, or follow the current site. The choice saves automatically and controls home recommendation cards and search recommendations/trends; playback sites and categories remain independent. Douban data requires a subscription providing it. Disabled or removed sources fall back to the current site; source failures may still prevent recommendations from loading.

直播和时长未知媒体不显示缓存到本地。该功能不提供直播录制。

Save locally is hidden for live streams and media of unknown duration. This feature does not support live recording.

选择“跟随当前站点”时，影视主页优先使用本站推荐；没有内容或请求失败时临时回退自动来源（优先已启用豆瓣），不改变设置、站点或分类。仍需订阅提供可用的推荐源。

With Follow current site, the film home prefers that site’s recommendations. Empty or failed home responses temporarily fall back to automatic selection (preferring an enabled Douban source), without changing the setting, site or categories. A usable recommendation source must be supplied by the subscription.

详情中的长介绍默认显示三行，点击尾部“展开”查看全文，尾部“收起”恢复简短显示；切换到其他影片时默认重新收起。未选中的详情页签带白色细线框。

Long descriptions default to three lines. Use Expand at the end to show the full text and Collapse to shorten it again; opening another film resets the collapsed view. Inactive detail tabs have a thin white outline.

顶部搜索框点击或输入时显示历史下拉，选择记录后自动收起并搜索；历史支持清空及逐条删除。页内搜索框宽窗口保持紧凑，窄窗口的搜索按钮对齐右侧。搜索热门为空时会临时尝试自动推荐来源，保留原设置；数据仍依赖订阅提供。

Header search displays history when focused or edited, closing and searching after a selection; history supports clearing and individual deletion. The in-page field stays compact on wide windows and aligns its search button to the right on narrow windows. Empty trends temporarily try the automatic recommendation source without changing your preference; data still depends on the subscription.

选择剧集后先打开播放页，再获取播放地址。地址失败时可直接在该页重试、换线或选其他集数；手动选择优先于进行中的自动恢复。仍需详情接口提供剧集列表。悬窗线路过多时可滚动线路区，分页横向滚动、剧集纵向滚动，面板左边缘可拖动调宽。

Selecting an episode opens its playback tab before resolving the URL. If resolution fails, retry, switch playback lines or select another episode there; manual selections supersede ongoing recovery. Episode metadata must still be supplied by the details endpoint. Floating panels scroll routes separately, pagination horizontally and episodes vertically; drag the panel’s left edge to resize its width.

点击线路只更新可选剧集列表，不改变播放或跳转页签；点选具体剧集后才切换。选择其他线路的同一集时保留进度，选择不同集数不沿用上一集时间。

Clicking a playback line only updates the episode list without changing playback or tabs. Select an episode to switch playback; the same episode on another line retains position, while a different episode does not reuse the previous time.

浏览其他线路时，列表默认高亮并定位当前同号剧集；没有同号项时不选中任何剧集，不使用同索引兜底。这只是待选状态，点具体剧集后才切换播放。

Browsing another line highlights and locates the matching episode. If no episode number matches, no episode is selected; equal counts do not trigger an index fallback. This is a browsing selection only: playback changes after clicking an episode.

### 影视分类筛选 / Film category filters

站点提供当前分类的有效筛选项时，分类旁显示漏斗。筛选面板以半透明悬浮层覆盖海报，不挤占列表空间。选择立即刷新列表；再次点击已选项取消，底部固定“收起过滤器”和“清除全部筛选”：收起只关闭面板，清除会清空选择、关闭面板并刷新列表；无选值时清除按钮禁用但不隐藏。顶部过滤器图标仍可切换展开与收起。各分类选项由站点决定，切换分类会清空先前选择；切站或恢复缓存不沿用其他站点选项，无有效定义时隐藏入口。苹果秒播支持从真实分类元数据获取类型、地区、语言、年份与排序；只有排序的分类不会补造其他选项。演员、导演等尚未接入该源分类请求的字段不显示。其他源兼容标准筛选定义及分类扩展定义；未返回或暂不识别的格式不显示空入口。

A funnel appears when the site supplies usable filters for the current category. The filters appear in a translucent overlay without reducing poster space. Selecting an option reloads the list immediately; select it again to deselect. The fixed footer has Collapse filters and Clear all filters: collapse only closes the panel; reset clears selections, closes the overlay and reloads the list. Reset remains visible but disabled with no selections. The top filter icon still toggles the overlay. Categories have their own options, and switching categories clears selections. Site changes and cache restoration keep definitions separate; sites without usable definitions hide the filter entry. The Apple source uses actual category metadata for genre, area, language, year and sorting; missing groups are not invented. Fields such as actors and directors are hidden where its category adapter does not forward them. Other sites support standard and class-extension definitions; absent or unrecognized definitions do not show an empty entry.
目录栏可拖动分隔线收窄至48逻辑像素；窄栏顶部只显示刷新图标，目录树可横向滚动查看被遮住的名称和根目录设置按钮。悬停条目可查看完整路径，根目录右键仍可打开设置。

Drag the folder sidebar divider to reduce it to 48 logical pixels. At narrow widths, its header shows a compact refresh icon; scroll horizontally to reveal clipped names and root settings buttons. Hover an entry for its full path, or right-click a root to open its settings.

目录栏宽度和主窗口大小会自动保存并在重启时恢复，包含最大化状态；窗口位置不记录。最小化或全屏不会覆盖普通窗口大小。

Folder width and main-window size save automatically and restore on restart, including maximized state. Window position is not stored, and minimizing or fullscreen does not replace the normal window size.

### 重复影片与列表末尾 / Duplicate films and list ending

目录仅合并片名、海报地址及完整播放列表均一致的不同ID条目。仅片名海报相同还不够，程序在后台核验详情；线路、集名、顺序或地址不同均保留，核验失败或信息缺失也保留。重新加载可重新核验。显示去重不删除原目录，不改变收藏和历史。确认末页并滚到底时显示“人家也是有底线的”；加载失败不等于列表结束。

Catalog entries merge only when title, poster URL and complete playlist match. Matching title and poster triggers background detail verification; different sources, episode names, order or addresses remain separate. Missing data and failures stay visible and can be checked again after reloading. Display filtering keeps original entries and leaves favorites/history intact. A confirmed final page shows an end message when scrolled to the bottom; a loading failure is not treated as the end.
### 源内播放标识 / Source-specific playback IDs

苹果源部分线路返回hongguo-剧集ID-集数而不是视频网址时，程序可调用当前订阅自带的红果接口，按剧集ID和集数取回播放地址。接口需正常可用，当前支持已核对的本地CatPaw苹果/红果路由；未知内部协议不会伪装成网页地址。清晰度数组按来源推荐顺序选取首个有效地址。此路径不代表所有红果来源或所有片源都可播放。

For the verified local CatPaw Apple source, a Hongguo series/episode token can be resolved through the Hongguo provider in the same subscription. Its upstream service must remain available; unknown internal tokens are not treated as webpage URLs. Quality arrays use the first valid URL in source-preferred order. This does not guarantee every Hongguo source or title will play.
苹果红果内部标识失效时，程序可在同一订阅内查找替代：仅在片名、完整简介、集数与连续集号均匹配、候选唯一时使用。无法确认版本时保留错误，不仅凭同名切换。

If an Apple-source Hongguo ID is stale, the app may look for a replacement within the same subscription. It requires a unique match of title, full synopsis, episode count and sequential episode labels. A title match alone does not trigger a switch.
源把网页误标为直链时，可依据HTML响应进入网页解析。若原始选集保留已知平台播放页，而源返回的代理明确无效，可回退到该原始页面；不猜测缺失的网址，也不保证上游403、TLS故障或未支持内部标识可恢复。探测只请求响应头，最多等待4秒。

Mislabeled direct links can enter webpage resolution when their response is HTML. If an episode retains a known original platform page and its proxy is explicitly invalid, resolution can return to that page. Missing URLs are not guessed; upstream 403 responses, TLS failures and unsupported private IDs may remain unavailable. Header inspection is limited to four seconds.
橘汁VIP短剧可能把多个原生剧集拼在同一条线路中。能够完整识别原始剧集ID的线路会按ID拆组，并显示原始集号；分组标签显示为“原线路名(集数)”，悬停显示完整原始剧集ID。混合未知标识的线路保持原样，其他线路的合集不拆分。取址仍使用原线路名和播放ID，不改订阅数据。旧选集和续播索引先对应到原播放ID，再迁移到新分组，收藏归属与播放进度保留；若原播放ID已不存在，不把旧进度套到其他内容。自动换线避开不同原始ID的组以及集数不对应的合集，仍可手动切换。

A Juzhi VIP route may concatenate multiple native series. Routes whose original series IDs can be fully recognized are displayed as separate groups with native episode numbers. Group labels use the original route name followed by the episode count in parentheses; hovering shows the full native series ID. Mixed unknown IDs and collections on other routes stay unchanged. Requests retain the original route name and playback ID; subscription data is not rewritten. Legacy selections and resume positions migrate through the original playback ID, preserving favorites and progress. Missing IDs do not inherit another episode's progress. Automatic failover skips different native series and collections with incompatible episode counts; manual switching remains available.

全站搜索独立于当前浏览站点。搜索框的清空按钮只清除搜索文字与结果，不恢复旧站点、不改变当前分类、海报和滚动位置，也不中断当前目录加载。

Global search is independent of the browsing site. Clearing its input removes search text and results without restoring an old site, changing the current category, posters or scroll position, or interrupting catalog loading.
### 播放失败自动换线 / Automatic line failover

TVBox设置的“播放失败自动换线”默认开启，修改即时生效并自动保存到当前工程。旧工程缺少该字段时按开启处理，后续正常保存会写入；关闭值会保留。取址或播放失败后仅尝试当前影片的备用线路，按唯一名称或明确集号对齐，尽可能保留进度和暂停状态。缺集或编号不明确的线路会跳过，每轮最多涉及16条线路且每条只尝试一次；全失败后可手动重试。手动切线/选集优先，关闭开关会取消待完成的自动换线。不同版本的剪辑差异可能影响进度对齐。只有一条线路或关闭自动换线时，保留原有同线路有界重试。

TVBox settings enable automatic line failover by default. Changes take effect immediately and save with the current project. Older files without this field default to on and gain it during a normal save; an explicit off value persists. Address-resolution or playback failures try alternate lines of the current title, matching unique episode names or explicit numbers and retaining available progress and pause state. Missing or ambiguous episodes are skipped. Each round covers up to 16 lines, each at most once, then stops for manual retry. Manual choices take priority; disabling the setting cancels pending automatic switches. Different edits can affect time alignment. Single-line titles and disabled failover retain bounded retries on the same line.
播放失败自动换线开启时，实际播放错误会先为当前线路重取一次地址，以恢复可能过期的临时链接；仍失败再试备用线路。详情页大背景使用单独的高斯模糊副本，前方海报保持清晰。已核对原生ID的VIP剧集可兼容片名标点及“第三季／第3季”等格式差异，不跨季模糊匹配。

With automatic line failover enabled, a playback error first refreshes the current line once to recover potentially expired URLs before trying alternatives. Detail backdrops use a separate Gaussian-blurred copy; foreground posters remain sharp. Verified native VIP series IDs accept punctuation and equivalent season-number formatting without fuzzy matching across seasons.
部分HLS服务会把真实TS分片包装在PNG头后，或把文本清单误标为图片。播放器仅在PNG后验证到连续TS包时去除包装，不改真正图片；受支持的包装同时用于媒体信息探测与播放。该兼容不解决服务端403的来源IP限制。次元动漫的取址需要有效登录授权，401/403会显示对应提示；没有授权时不能仅靠解码兼容恢复播放。

Some HLS services place a PNG header before real TS segments or label playlists as images. Packaging is removed only after repeated TS packets are verified, in both probing and playback; genuine images stay unchanged. This does not solve server-side source-IP restrictions. Ciyuan playback requires valid authorization and exposes its 401/403 status instead of a generic internal-server error.

## TVBox 订阅备份与分享 / TVBox subscription backup and sharing

1. 在 TVBox 设置中找到已加载过的订阅，点击「导出订阅」。原网址失效时仍可使用现有缓存。分享前检查脚本和地址是否含有密钥或个人信息。导出不打包工程、播放历史或收藏。
2. 在另一台电脑的 TVBox 设置中，点击 CatPaw JS 下的「导入订阅」选择 ZIP，或在 CMS / JSON 下导入多站点 JSON。导入会新增订阅，文件保存在本机组件目录的 utvbox-imports 下。要替换已有 CatPaw 订阅，可用该行的「选择文件」选择 ZIP。
3. ZIP 根目录仅放 index.cjs 和 index.config.cjs，每个文件最多 16 MiB。脚本通过 Node.js 在本机执行，请仅导入可信文件。CMS JSON 最大 8 MiB，导出不保留 Cookie、Authorization 等认证请求头。导入的是本地副本，更新时需重新获取文件。站点服务仍需可用。

1. In TVBox settings, export a previously loaded subscription from its cache, even if the original URL is unavailable. Check scripts and URLs for secrets before sharing. The project, watch history and favorites are excluded.
2. On the other computer, use Import subscription under CatPaw JS for ZIP or CMS / JSON for multi-site JSON. This adds a subscription and stores a local copy under utvbox-imports in the components directory. To replace an existing CatPaw subscription, select a ZIP in its file picker.
3. The ZIP must contain only index.cjs and index.config.cjs at its root, up to 16 MiB each. Only import trusted scripts as Node.js runs them locally. CMS JSON is limited to 8 MiB. Exports omit authentication headers such as Cookie and Authorization. Updates require a new copy. Sites must still be reachable.

## 歌单与音乐悬窗 / Playlists and the floating music player

- 在音乐页签开启「保持运行」，切换或新建页签后音乐继续播放。♫ 标出正在后台播放的页签。一次只能保留一个，改在另一页签开启会暂停原后台页签。关闭或重载页签后需重新开启。
- 在歌单播放器选择「缓存本曲」或「缓存整个歌单」。在 TVBox 设置中调整「批量缓存线程数」（默认 4，可选 1–8）。用「打开缓存目录」查看同一歌单的歌曲和歌词。清理缓存前请另存需要保留的文件。
- 中断后重新缓存同一歌单会跳过已完成的歌曲，未完成的歌曲从头下载。自动重试两次仍失败时，可在当前播放会话中点击「重试」。失败不影响已完成的歌曲。
- 悬窗音量滑块可直接调整当前歌曲的音量。点击扬声器可静音，再次点击恢复音量。
- Enable **Keep playing** on a music tab to continue playback when switching or opening tabs. ♫ marks the tab playing in the background. Enabling this option on another tab pauses the previous one. Closing or reloading the tab resets the option.
- Cache the current track or the whole playlist. In TVBox settings, select 1–8 simultaneous downloads (default 4). Open the cache folder to find songs and lyrics grouped by playlist. Copy files you want to keep before clearing the cache.
- Restarting a playlist skips completed tracks and downloads incomplete tracks from the beginning. After two automatic retries, use Retry in the current playback session. Completed tracks are kept.
- The floating volume slider adjusts the current track. Click the speaker to mute or restore the volume.

## 在线书籍下载与导出 / Downloading and exporting online books

- 「原站下载」保存网站提供的文件。「缓存全书」按章节保存。「导出 TXT」先补齐缓存，再按目录顺序合并。可在后台任务中心查看进度或取消任务。如有缺章，可在阅读页查看清单并重试，或确认跳过后导出。导入本地 TXT 不会修改原文件。
- Source downloads save the file provided by the site. Whole-book caching saves individual chapters. TXT export fetches missing chapters and merges them in catalog order. Track or cancel jobs in the background task center. Review missing chapters in the reading view and retry or confirm skipping them. Importing a local TXT leaves the original unchanged.
