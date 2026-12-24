# Argos Translate Desktop（Windows 定制版）

基于开源项目 [Argos Translate](https://github.com/argosopentech/argos-translate) 与 `argostranslate-gui` 改造的 Windows 本地离线翻译工具。在保留 Argos Translate 完全离线翻译能力的基础上，重做了桌面界面、划词翻译、词典查询、翻译历史和本地语音朗读。

> 翻译模型在本地运行，不需要上传文本；词典释义来自在线词典接口，需要联网。

## Rust 原生版（`rust-desktop/`）

仓库同时包含低内存占用的 Rust 原生重写版，界面与功能同 Python 版保持一致，推荐普通用户使用。

- 可执行文件：`ArgosTranslateRust.exe`（约 2.3 MB，需与 `backend/`、`models/piper_voices/`、`python/` 放在同一目录）
- 完整发布包内置 Python 3.12 便携运行时及后端依赖（`python/`），下载解压后即可直接运行，**不需要源码目录或本机另装 Python**
- 翻译与语音模型仍复用内置 Python 后端 worker 与 Piper 模型；划词监听、窗口、绘制、托盘、剪贴板、词典查询均由 Rust 原生实现
- 划词翻译使用全局快捷键：默认 `Alt + X`（左手拇指按 Alt、无名指按紧邻的 X，符合左手操作习惯），可在“设置 → 划词翻译快捷键”中点击按钮后按下新组合键自定义，也可一键恢复默认；不再使用鼠标前进侧键
- 数据路径与 Python 版一致；翻译语言包保存在用户目录 `%USERPROFILE%\.local\share\argos-translate\packages`，可通过“语言包管理”下载安装；开机自启注册表值名为 `ArgosTranslateRust`

构建（需 Rust 工具链）：

```powershell
cd rust-desktop
cargo build --release
# 产物：target\release\argos-translate-rust.exe
```

打包发布目录结构：

```text
ArgosRustRelease/
├─ ArgosTranslateRust.exe
├─ backend/
│  ├─ argos_worker.py
│  ├─ packages_worker.py
│  └─ tts_worker.py
├─ models/piper_voices/...
└─ python/                    # Python 3.12 便携运行时 + argostranslate / ctranslate2 / piper-tts 等依赖
```

## 功能特性

- **暖色无边框界面**：米色背景 `#F6F0E7`、卡片 `#FFFCF8`、陶土橙强调色，右上角仅保留最小化和关闭，支持拖动窗口。
- **自动检测语言**：输入中文自动译为英语，输入英语自动译为中文，也可手动选择语言或交换方向。
- **翻译历史**：窗口左下角显示当天翻译历史，点击即可复用；只保留当天记录，次日自动清理。
- **在线词典释义**：输入单词或中文词语，窗口下方显示词典释义；释义里的英文词条可以点击，直接跳转到该词的翻译和详细释义。
- **划词翻译小窗**：
  - Rust 版使用全局快捷键：默认 `Alt + X`，也可在“设置”中自定义为其他包含 Ctrl 或 Alt 的组合键；无需长按，不占用鼠标侧键。
  - Python 版仍使用鼠标前进侧键长按约 0.5 秒弹出。
  - 小窗可拖动、可点击图钉常驻最前；右上角图钉为自绘图标。
  - 点击小窗外部自动关闭；小窗内多词条词典同样支持点击切换单词。
- **本地语音朗读**：使用 [Piper](https://github.com/OHF-Voice/piper1-gpl) 本地神经网络语音（中文 `zh_CN-huayan-medium`、英文 `en_US-lessac-medium`），先合成完整 WAV 再播放，开头额外补静音并放慢语速，避免吞音；缺少 Piper 语音时自动回退到 Windows SAPI。
- **语言包管理**：全中文界面，支持查看已安装语言包、下载/安装语言包；本地缓存索引，打开更快。
- **低资源占用**：语言模型和语音模型按需加载；监听进程使用原生 Raw Input，空闲 CPU 接近 0。
- **其他**：点击右上角关闭按钮会最小化到系统托盘，划词翻译与全局快捷键监听继续在后台运行；单击托盘图标恢复主界面，右键菜单可退出程序。支持设置中勾选开机自启（写入当前用户注册表 Run 项）；任务栏显示橙色“译”图标。

## 界面与交互说明

1. **主界面**：左侧输入原文，右侧显示译文；输入框下方可朗读原文、清空输入，译文下方可朗读译文、复制译文。点击右上角关闭按钮后主界面隐藏到系统托盘，划词翻译不会中断；需要彻底退出时，在托盘图标上右键选择“退出程序”。
2. **词典面板**：输入非空内容后，下方切换为“词典释义”；点击其中出现的其他英文单词（例如输入“完美的”后出现的 `perfect`、`ideal`）会将该词填入左侧输入框并显示其翻译和词典释义。
3. **翻译历史**：输入框为空时，下方显示当天历史胶囊标签，点击复用。
4. **划词小窗**：
   - Rust 版：在任意程序中选中单词/文本，按全局快捷键（默认 `Alt + X`）即可弹出；可在“设置”中修改快捷键。
   - Python 版：在任意程序中选中单词/文本，长按鼠标前进侧键约 0.5 秒即可弹出。
   - 小窗顶部按住可拖动；右上角图钉用于钉住/取消钉住，关闭按钮为 `✕`。
   - 小窗中的词条列表也可以点击，点击后在小窗内切换为该单词的朗读、翻译和释义。
5. **语言包管理**：右上角“语言包管理”可查看已安装语言包，或切换到“下载语言包”安装新的翻译方向。

## 项目结构

```text
argos-translate-desktop/
├─ argostranslate/             # Argos Translate 核心库（本地离线翻译）
├─ argostranslategui/          # 定制 Windows GUI 源码
│  ├─ gui.py                   # 主窗口、划词弹窗、词典、历史、语言包界面
│  ├─ mouse_hook.py            # 鼠标前进侧键长按监听（调用原生 helper）
│  ├─ speech.py                # Piper 本地语音 + SAPI 回退
│  ├─ dict_lookup.py           # 在线词典查询与缓存
│  ├─ img/icon.png             # 橙色“译”应用图标
│  └─ bin/argos_mouse_hook.exe # Raw Input 原生监听程序
├─ packaging/                  # 打包相关文件
│  ├─ ArgosTranslate.spec      # PyInstaller 打包配置
│  ├─ exe_launcher.py          # exe 入口
│  ├─ mouse_hook_helper.cpp    # 原生监听程序源码
│  ├─ make_icon.py             # 图标生成脚本
│  └─ icon.ico                 # exe 图标
├─ rust-desktop/               # Rust 原生重写版（推荐）
│  ├─ src/main.rs              # 窗口、划词监听、托盘、词典、历史
│  ├─ src/ui.rs                # GDI/GDI+ 自绘界面
│  ├─ backend/*.py             # 翻译 / 语言包 / Piper 语音 worker
│  └─ resources/icon.ico       # 橙色“译”图标
├─ models/piper_voices/        # Piper 语音模型（体积较大，不入库，需自行下载）
├─ 启动Argos翻译.bat            # Windows 一键启动脚本（自动清理旧实例）
├─ requirements.txt            # Argos Translate 核心依赖
├─ requirements-gui.txt        # GUI/语音/打包相关依赖
└─ README.md
```

## 环境要求

- Windows 10/11 64 位
- Python 3.12（推荐）
- 可用的扬声器或音频输出设备（用于朗读）

## 从源码运行

在项目根目录打开 PowerShell：

```powershell
python -m venv env
.\env\Scripts\python -m pip install --upgrade pip
.\env\Scripts\python -m pip install -r requirements.txt
.\env\Scripts\python -m pip install -r requirements-gui.txt
.\env\Scripts\python -m pip install -e .
```

> 说明：`argostranslate` 使用可编辑安装（`-e .`），`argostranslategui` 直接使用仓库根目录下的源码。启动脚本会把项目根目录加入 `PYTHONPATH`。

### 安装翻译语言包

首次使用前需要安装翻译模型。启动程序后点击右上角 **语言包管理 → 下载语言包**，选择需要的语言方向下载并安装；也可以使用命令行：

```powershell
.\env\Scripts\argospm.exe update
.\env\Scripts\argospm.exe install translate-en_zh
.\env\Scripts\argospm.exe install translate-zh_en
```

语言包默认保存在：

```text
%USERPROFILE%\.local\share\argos-translate\packages
```

### 安装 Piper 语音模型（可选但推荐）

中文和英文语音模型约 60 MB/个，不放入 Git 仓库。将以下 4 个文件放入 `models\piper_voices\`：

```text
models/piper_voices/
├─ en_US-lessac-medium.onnx
├─ en_US-lessac-medium.onnx.json
├─ zh_CN-huayan-medium.onnx
└─ zh_CN-huayan-medium.onnx.json
```

使用 Piper 自带下载工具（需要能访问 Hugging Face）：

```powershell
.\env\Scripts\python -m piper.download_voices --download-dir models\piper_voices en_US-lessac-medium zh_CN-huayan-medium
```

国内网络可使用 Hugging Face 镜像手动下载：

- `https://hf-mirror.com/rhasspy/piper-voices/resolve/main/en/en_US/lessac/medium/en_US-lessac-medium.onnx`
- `https://hf-mirror.com/rhasspy/piper-voices/resolve/main/en/en_US/lessac/medium/en_US-lessac-medium.onnx.json`
- `https://hf-mirror.com/rhasspy/piper-voices/resolve/main/zh/zh_CN/huayan/medium/zh_CN-huayan-medium.onnx`
- `https://hf-mirror.com/rhasspy/piper-voices/resolve/main/zh/zh_CN/huayan/medium/zh_CN-huayan-medium.onnx.json`

也可以通过环境变量 `ARGOS_PIPER_VOICES` 指定语音模型目录。没有语音模型时会自动回退到 Windows SAPI 朗读。

### 启动

双击项目根目录的 `启动Argos翻译.bat`，或执行：

```powershell
$env:PYTHONPATH = (Get-Location).Path
.\env\Scripts\pythonw.exe .\env\Scripts\argos-translate-gui
```

`启动Argos翻译.bat` 会在启动前结束旧的 Argos GUI / `argos_mouse_hook.exe` 进程，避免重复实例。

## 打包 exe

使用 PyInstaller 打包单文件 exe（输出目录不要放在代码目录内）：

```powershell
.\env\Scripts\pyinstaller.exe --noconfirm --clean `
  --distpath ..\ArgosTranslateRelease `
  --workpath build\pyinstaller_work `
  packaging\ArgosTranslate.spec
```

打包完成后，将 `models\piper_voices\` 复制到 exe 同级目录：

```text
ArgosTranslateRelease/
├─ ArgosTranslate.exe
└─ models/piper_voices/...
```

即可直接双击 `ArgosTranslate.exe` 运行。翻译语言包仍然读取用户目录下的 Argos 语言包，可通过界面里的“语言包管理”下载。

## 数据与配置路径

| 内容 | 路径 |
| --- | --- |
| Argos 语言包 | `%USERPROFILE%\.local\share\argos-translate\packages` |
| 语言包索引缓存 | `%USERPROFILE%\.local\share\argos-translate\index.json` |
| 翻译历史（仅当天） | `%USERPROFILE%\.argos-translate\gui_history.json` |
| Rust 版划词快捷键配置 | `%USERPROFILE%\.argos-translate\gui_config.json` |
| 语音播放临时文件 | `%USERPROFILE%\.argos-translate\tts\speech.wav` |
| 开机自启注册表项 | `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\ArgosTranslateGUI` |

## 常见问题

**按划词快捷键没有反应？**
- Rust 版默认快捷键为 `Alt + X`，可在“设置 → 划词翻译快捷键”中查看或重新设置；如果快捷键被其他程序占用，设置页会提示重新选择。
- 自定义时建议使用 `Alt + 字母` 等不常用组合，避免与微信、截图工具或系统快捷键冲突。
- 确认程序已启动并在托盘中运行；可先选中文本复制，再按划词快捷键测试。
- Python 版需确认鼠标有前进侧键且按的是前进键（XBUTTON2），任务管理器中能看到 `argos_mouse_hook.exe`。

**划词弹窗没有选中我刚刚选的词？**
- 极少数程序会拦截模拟 `Ctrl+C`。此时程序不会复用上一次的旧单词，而会显示“未检测到选中的文本或剪贴板内容”。
- 可以先手动复制单词，再按划词快捷键（Rust 版默认 `Alt + X`，Python 版长按前进键）。

**点击朗读没有声音或开头不完整？**
- 确认 `models\piper_voices\` 下有对应的 `.onnx` 与 `.onnx.json` 文件。
- 首次使用某种语言会加载语音模型，可能需要约 1 秒；之后会复用缓存。
- 没有 Piper 模型时会自动使用 Windows SAPI 朗读。

**词典没有显示释义？**
- 词典释义来自在线接口，需要联网；翻译功能本身仍是离线的。

**启动后任务栏图标是 Python 图标？**
- 请使用 `启动Argos翻译.bat` 或打包后的 `ArgosTranslate.exe` 启动；程序已设置独立 AppUserModelID 和橙色“译”图标。

## 致谢与许可

- 翻译核心：[Argos Translate](https://github.com/argosopentech/argos-translate)（MIT License）
- 本地语音：[Piper](https://github.com/OHF-Voice/piper1-gpl)
- 词典释义：有道公开词典 JSON 接口
- 本仓库的 GUI 改造与打包脚本基于原作者项目修改，遵循 MIT License，详见 [LICENSE](LICENSE)。