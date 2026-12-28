<div align="center">

# 🌐 TranslateAI

### **No Barrier, No Border**

*专为 Windows 10 与 11 打造的现代全局 AI 翻译、屏幕 OCR 与写作润色助手。*

[![Platform](https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011-0078D6?logo=windows&logoColor=white)](https://microsoft.com/windows)
[![Release](https://img.shields.io/badge/Release-v1.0.2-success?logo=github)](https://github.com/eYushaa/TranslateAI/releases)
[![Rust](https://img.shields.io/badge/Rust-Tauri%202-0e7a66?logo=rust&logoColor=white)](https://tauri.app/)
[![License](https://img.shields.io/badge/License-MIT-blue.svg)](../LICENSE)

---

**[English](../README.md) • [Türkçe](README.tr.md) • [Español](README.es.md) • [Français](README.fr.md) • [Deutsch](README.de.md) • [Русский](README.ru.md) • [العربية](README.ar.md) • [עברית](README.he.md) • [简体中文](README.zh.md) • [日本語](README.ja.md) • [한국어](README.ko.md)**

---

</div>

## 🌟 简介

**TranslateAI** 是一款功能强大、响应极速的 Windows 系统级翻译工具，可在操作系统任意角落为您提供高质量的 AI 翻译、本地 `.gguf` 离线推理、屏幕截屏文字识别（OCR）以及地道的文本润色与纠错。

无论您是在 Outlook 中撰写邮件、在 Slack/Discord 聊天、在 VS Code 中编写代码，还是在浏览器中阅读文献，TranslateAI 都能通过简单顺手的全局快捷键无缝融入您的工作流。

> **“No Barrier, No Border”** —— 跨越语言障碍，畅通无阻，保障极致隐私。

---

## 🆕 v1.0.2 更新内容

### 🎙️ 听写与实时翻译 — `Alt + D`

![](../docs/screenshots/10_dictation_panel.png)

- **说母语，写外语。** 点击任意文本框，按 `Alt + D` 开始说话，译文会在您说话的同时输入到光标处。
- **自动修正。** 句子结束后，整句译文会与您所说的内容对照，只重写有误的部分。
- **停顿不会打断句子。** 停下来想一想再继续：前后两部分会一起识别，并作为一句话翻译。
- **语音命令：** 删除、全部删除、撤销、重做、换行、发送、结束听写。“发送”按 Enter 还是 Ctrl + Enter 由您决定。
- **您的文字不会被改动。** 如果您手动编辑了文本框，听写不会触碰您写的内容。
- **保护隐私。** 语音由您电脑上的本地 Whisper 模型识别，有显卡时使用显卡。音频不会发送到任何地方。
- **自由设置：** 口语和目标语言、麦克风、停顿时长、实时输入，或不翻译的普通听写。

### ✨ 其他新功能

- **全新设计：** 浅色和深色主题、用于快速翻译的主页、自动保存的设置。
- **使用 Rust 重写。** 不再需要 Python；现有的设置、密钥和历史记录都会保留。
- **逐词显示的弹窗：** 使用本地引擎时，`Alt + N` 的译文会逐词出现。
- **模型库：** 在应用内下载翻译模型。LM Studio 中已有的模型无需下载即可添加。
- **更快的本地引擎：** 在显卡上运行，并使用模型的加速层（MTP）。
- **支持所有文字的屏幕识别：** 日语、中文、韩语、俄语、希腊语、希伯来语、印地语等，仍可离线使用。

---

## 🆕 v1.0.1 更新内容

- **🧠 内置 TranslateAI Engine（`.gguf` 推理与自动扩展上下文）：** 在应用目录自动创建 `models/` 文件夹并 100% 离线运行 `.gguf` 模型。支持**自动扩展上下文（`4K → 8K → 16K → 50K`）**至可配置上限（默认 **10K**），并在长文本超出上限时自动进行**动态上下文缩减**。
- **💬 上下文感知翻译（Context-Aware Translation）：** 仅在内存中保留近期翻译（默认最近 5 条消息，有效期 30 分钟），作为参考发送给 AI 提供方，从而在对话中保持代词、专有名词、术语与语气的一致性。
- **🔌 OpenAI Compatible 提供方：** 将本地/兼容接口提供方统一命名为 **OpenAI Compatible**，并采用无滚动箭头、等宽稳定的胶囊选项卡。
- **🇮🇱 新增希伯来语界面与完整 RTL 支持（`עברית`）：** 新增完整的希伯来语界面及原生从右到左（RTL）排版，共支持 11 种界面语言。
- **🎨 界面细节全面打磨：** 复选框采用清晰矢量勾选图标、语言选择器移除冗余括号后缀，并在快捷键标题下方展示灰色说明注释。
- **🏷️ 正式更名为 TranslateAI：** 统一应用名称、数据路径及可执行文件（`TranslateAI.exe`）。

---

## 📥 下载与快速开始

无需安装 Python、打开终端或进行复杂的命令行配置：

1. 前往 GitHub 仓库的 **[Releases (发布页面)](https://github.com/eYushaa/TranslateAI/releases)**。
2. 下载 **`TranslateAI-Setup.exe`** 并运行安装程序。
3. 打开应用，在 *服务商* 页面下载一个模型。如需听写，请在 *听写* 页面下载 Whisper 模型。
4. 就是现在，**TranslateAI** 已在您的 **Windows 系统托盘** 中准备就绪！

---

## ✨ 核心特性

### 🎙️ 语音听写与实时翻译
- 在任意输入框中按 `Alt + D` 并开始说话，译文会在您说话时同步写入。
- 整句说完后，译文会与原句对照，只修正有误的部分。
- 可以在句子中间停顿：后面说的内容会与前面合并，作为一句话翻译。
- 稍作停顿后说出删除、发送、撤销、换行等语音命令即可执行。
- 语音由本机的 Whisper 模型识别，音频不会发送到任何地方。

---

### 🚀 1. 全局快捷键与原地替换翻译
- **`Alt + B` — 原地翻译：** 选中文本后按下 `Alt + B`，所选文字会直接被目标语言的翻译替换。
- **`Alt + N` — 悬浮弹窗翻译：** 在光标附近优雅地弹出带阴影的气泡窗口显示翻译，不更改您的原文。本地引擎生成译文时，会逐词显示。
- **`Alt + O` — 屏幕截图与 OCR 翻译：** 框选屏幕任意区域（图片、视频、PDF、网页等），自动识别并翻译文字。
- **`Alt + M` — 快捷切换目标语言：** 唤出 Spotlight 风格的居中搜索栏，随心切换目标翻译语言。
- **`Alt + V` — AI 文本润色与表达增强：** 在不改变原始语言和含义的前提下，将句子重构得更加地道、流畅和专业。
- **`Alt + C` — 拼写与语法自动纠错：** 一键修正错别字、标点符号及语法瑕疵。

---

### 📸 2. 双引擎 OCR 识别（Windows 本地与 AI 视觉模型）
- **极速与离线可用：** 优先调用原生硬件加速的 `Windows.Media.Ocr`，无需网络也能瞬间识别屏幕文字。
- **支持所有文字，依然离线：** Windows 未安装语言包的文字（日语、中文、韩语、俄语、希腊语、希伯来语、印地语等）由您本地的 Gemma 4 模型识别，图像不会离开电脑。
- **AI Vision 深度备用：** 若本地 OCR 遇到艺术字体或未检出文本，将自动调用 **Google Gemini Vision** 进行识别。
- **顺畅的截屏交互：** 屏幕变暗、十字光标与像素尺寸标注，支持鼠标右键或 Esc 键快速取消。

---

### 🤖 3. 多模型提供方与内置 GGUF 离线引擎
- **TranslateAI Engine（内置 `.gguf`）：** 直接调用 `models/` 文件夹内的 `.gguf` 模型实现 100% 离线翻译，支持**自动扩展上下文（`4K → 8K → 16K → 50K`）**、在*提供方 → TranslateAI Engine*中自定义最大上下文上限（默认 **10K**）以及**动态上下文缩减**。
- **模型库：** 在服务商页面从 Hugging Face 下载翻译模型（Index-Translate 2B、Gemma 4 E2B/E4B、Translate Gemma 4 sub-E2B、Hy-MT3 1.8B、Qwen3.5 0.8B），并校验文件完整性。LM Studio 中已有的模型无需下载即可添加。
- **OpenAI Compatible（Ollama / LocalAI / vLLM）：** 通过 OpenAI 兼容 API (`http://localhost:11434/v1`) 实现 100% 离线、纯私密推理。
- **LM Studio：** 一键直连本地部署的模型服务 (`http://localhost:1234/v1`)。
- **Google Gemini：** 支持 Gemini 3.8 Flash、Gemini 3.5 Flash-Lite 与 Gemini 4（Argon / Hydrogen / Carbon）高速云端翻译（使用个人 API 密钥）。
- **Google Translate：** 开箱即用，无需配置任何 API 密钥。

---

## 📸 界面截图

<img src="../docs/screenshots/11_home.png" width="49%" alt="TranslateAI"> <img src="../docs/screenshots/12_dark.png" width="49%" alt="TranslateAI">

| 语音听写 | 听写面板 |
|:---:|:---:|
| ![语音听写](../docs/screenshots/9_dictation.png) | ![听写面板](../docs/screenshots/10_dictation_panel.png) |

| 语言与自定义提示词 | 屏幕截图与 OCR 设置 |
|:---:|:---:|
| ![语言设置](../docs/screenshots/1_languages.png) | ![OCR 设置](../docs/screenshots/2_ocr.png) |

| AI 模型提供方与终端 | 全局快捷键设置 |
|:---:|:---:|
| ![AI 提供方](../docs/screenshots/3_providers.png) | ![快捷键](../docs/screenshots/4_shortcuts.png) |

| 快捷语言切换菜单 (Alt+M) | 悬浮翻译提示框 (Alt+N) |
|:---:|:---:|
| ![语言切换](../docs/screenshots/7_language_picker.png) | ![翻译弹窗](../docs/screenshots/8_translation_popup.png) |

| 常规设置与语言切换栏 | 隐私与历史记录控制 |
|:---:|:---:|
| ![常规设置](../docs/screenshots/0_general.png) | ![隐私控制](../docs/screenshots/6_history.png) |

---

## ⌨️ 快捷键速查

| 快捷键 | 功能 | 说明 |
|:---|:---|:---|
| <kbd>Alt</kbd> + <kbd>B</kbd> | **原地翻译** | 直接将划词选中的文本替换为翻译结果。 |
| <kbd>Alt</kbd> + <kbd>N</kbd> | **弹窗翻译** | 在优雅的悬浮提示框中查看翻译，不修改原文。 |
| <kbd>Alt</kbd> + <kbd>O</kbd> | **屏幕 OCR 翻译** | 截取屏幕任意区域并提取、翻译其中文字。 |
| <kbd>Alt</kbd> + <kbd>M</kbd> | **快速切换语言** | 打开目标翻译语言快捷切换搜索窗。 |
| <kbd>Alt</kbd> + <kbd>V</kbd> | **润色与修饰** | 优化选中文本的文风与表达，使其更自然流畅。 |
| <kbd>Alt</kbd> + <kbd>C</kbd> | **纠正语法拼写** | 自动修复所选文字中的错别字与语法错误。 |
| <kbd>Alt</kbd> + <kbd>D</kbd> | **语音听写** | 说话即可将译文写入光标处。 |

---

## 📄 开源许可证

本项目基于 [MIT 许可证](../LICENSE) 开源。
