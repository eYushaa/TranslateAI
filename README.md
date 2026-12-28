<div align="center">

# 🌐 TranslateAI

### **No Barrier, No Border**

*A modern, system-wide AI translation, OCR, and writing assistant for Windows 10 & 11.*

[![Platform](https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011-0078D6?logo=windows&logoColor=white)](https://microsoft.com/windows)
[![Release](https://img.shields.io/badge/Release-v1.0.2-success?logo=github)](https://github.com/eYushaa/TranslateAI/releases)
[![Rust](https://img.shields.io/badge/Rust-Tauri%202-0e7a66?logo=rust&logoColor=white)](https://tauri.app/)
[![License](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

---

**[English](README.md) • [Türkçe](locales/README.tr.md) • [Español](locales/README.es.md) • [Français](locales/README.fr.md) • [Deutsch](locales/README.de.md) • [Русский](locales/README.ru.md) • [العربية](locales/README.ar.md) • [עברית](locales/README.he.md) • [简体中文](locales/README.zh.md) • [日本語](locales/README.ja.md) • [한국어](locales/README.ko.md)**

---

</div>

## 🌟 Overview

**TranslateAI** is an intelligent, blazing-fast Windows desktop utility that brings high-quality AI translation, screen OCR capture, offline `.gguf` local models, and writing enhancement across your entire operating system.

Whether composing emails in Outlook, chatting in Slack/Discord, coding in VS Code, reading PDFs, or browsing the web, TranslateAI seamlessly integrates with your workflow through simple global shortcuts.

> **"No Barrier, No Border"** — Communicate effortlessly in any language, anywhere on your desktop, with zero friction and total privacy.

---

## 🆕 What's New in v1.0.2

### 🎙️ Dictation with live translation — `Alt + D`

![](docs/screenshots/10_dictation_panel.png)

- **Speak in your language, write in another.** Click into any text field, press `Alt + D` and talk. The translation is typed at the cursor while you are still speaking.
- **It corrects itself.** When the sentence ends, the whole translation is compared with what you said and only the wrong parts are rewritten.
- **A pause does not break the sentence.** Stop to think and carry on: both halves are heard together and translated as one sentence, and the text already in the field is corrected.
- **Voice commands:** “delete”, “delete all”, “undo”, “redo”, “new line”, “send”, “stop dictation”. You choose whether “send” presses Enter or Ctrl + Enter.
- **Your text is safe.** If you edit the field by hand, dictation leaves what you wrote alone.
- **Private.** Speech is recognised on your computer with a local Whisper model, on the graphics card if you have one. Audio is never sent anywhere.
- **Your choice:** spoken and target language, microphone, pause length, live typing on or off, or plain dictation without translation.

### ✨ Everything else that is new

- **Completely new design** with light and dark themes, a home page for quick translation and settings that save themselves.
- **Rewritten in Rust.** Python is no longer needed. Your existing settings, keys and history are kept.
- **Streaming popup:** with the local engine, the `Alt + N` translation appears word by word instead of all at once.
- **Model library:** download translation models inside the app (Index-Translate 2B, Gemma 4 E2B/E4B, Translate Gemma 4 sub-E2B, Hy-MT3 1.8B, Qwen3.5 0.8B). Models you already have in LM Studio are added without downloading.
- **Faster local engine:** runs on the graphics card and uses the models' speed-up layers (MTP).
- **Screen reading for every script:** Japanese, Chinese, Korean, Russian, Greek, Hebrew, Hindi and more, still offline with your local Gemma 4 model.

---

## 🆕 What's New in v1.0.1

- **🧠 Built-in TranslateAI Engine (`.gguf` Runner & Auto-Expanding Context):** Automatically creates a `models/` directory next to the application and runs pre-installed `.gguf` models 100% offline. Features **auto-expanding context (`4K → 8K → 16K → 50K`)** up to a configurable limit (default **10K**) and **dynamic context trimming** for long documents.
- **💬 Context-Aware Translation:** Remembers your recent translations (in RAM only, default last 5 messages for 30 minutes) and passes them as reference to AI providers so pronouns, names, terminology, and tone stay consistent across conversations.
- **🔌 OpenAI Compatible Provider:** Renamed and streamlined local/custom endpoint provider (`OpenAI Compatible`) alongside LM Studio, Google Gemini, and Google Translate.
- **🇮🇱 Hebrew UI & Full RTL Support (`עברית`):** Added complete Hebrew interface localization with native Right-to-Left (RTL) layout alongside Arabic (11 UI languages total).
- **🎨 UI & Usability Overhaul:** Crisp vector checkmarks on checkboxes, clean pill tabs without overflow scroll arrows, cleaner native language names (without parenthetical translations), and descriptive helper notes under shortcut labels.
- **🏷️ Official Rebrand to TranslateAI:** Unified branding, executable naming, and app settings under **TranslateAI**.

---

## 📥 Download & Quick Start

You don't need Python, terminals, or complex configurations:

1. Go to the **[Releases](https://github.com/eYushaa/TranslateAI/releases)** section on GitHub.
2. Download **`TranslateAI-Setup.exe`** and run the installer.
3. Open the app and download a model on the *Providers* page. For dictation, download a Whisper model on the *Dictation* page.
4. That's it — **TranslateAI** is ready to use in your **Windows System Tray** (near the clock)!

---

## ✨ Features

### 🎙️ Dictation with Live Translation
- Press `Alt + D` in any text field and speak: the translation is typed while you are still talking.
- When the sentence is complete, it is compared with what you said in your own language and only the wrong parts are rewritten.
- Pausing in the middle of a sentence is fine: what you say next is joined to it and translated as one sentence.
- Say “delete”, “send”, “undo”, “redo”, “new line”, “delete all” or “stop dictation” after a short pause to run it as a command.
- Speech is recognised on your computer with a local Whisper model; audio is never sent anywhere. Download a model once on the *Dictation* page.

---

### 🚀 1. Universal Hotkeys & In-Place Replacement
- **`Alt + B` — In-Place Translation:** Select any text and press `Alt + B`. The selected text is instantly replaced by its translation directly where you typed it.
- **`Alt + N` — Floating Popup Tooltip:** Translates selected text in an elegant, shadow-cast floating HUD next to your cursor without altering your original text. The translation appears word by word while the local engine writes it.
- **`Alt + O` — Screen Snip & OCR Translation:** Snip any region of your screen; detected text is recognized and translated instantly.
- **`Alt + M` — Quick Language Switcher:** Change your target translation language on-the-fly via a Spotlight-style HUD with instant search.
- **`Alt + V` — Polish & Enhance Fluency:** Rephrases selected text to sound natural, eloquent, and professional without altering language or core intent.
- **`Alt + C` — Spelling & Grammar Fix:** Automatically corrects typos, punctuation, and grammatical mistakes in-place.

---

### 📸 2. Dual OCR Engine (Native Windows & AI Vision)
- **Fast & Offline:** Uses hardware-accelerated native `Windows.Media.Ocr` for instant offline text recognition.
- **Every Script, Still Offline:** Text Windows has no language pack for (Japanese, Chinese, Korean, Russian, Greek, Hebrew, Hindi…) is read by your local Gemma 4 model; the image never leaves your PC.
- **AI Vision Fallback:** If native OCR cannot detect text or encounters complex fonts/images, it automatically falls back to **Google Gemini Vision**.
- **Crosshair Screen Snipper:** Dimmed overlay with pixel dimension badge and right-click/Esc quick cancel.
- **Clipboard Integration:** Option to automatically copy recognized text straight to your clipboard.

---

### 🤖 3. Multi-Provider AI & Offline GGUF Engine
Choose and switch between built-in offline inference, local servers, and cloud providers:
- **TranslateAI Engine (Built-in `.gguf`):** Runs `.gguf` models placed inside the `models/` folder 100% locally with zero external dependencies or servers. Includes **auto-expanding context (`4K → 8K → 16K → 50K`)** up to a configurable max limit (default **10K** in *Providers → TranslateAI Engine*) and **dynamic context trimming** when translating long texts.
- **Model library:** Download translation models on the *Providers* page (Index-Translate 2B, Gemma 4 E2B/E4B, Translate Gemma 4 sub-E2B, Hy-MT3 1.8B, Qwen3.5 0.8B) from Hugging Face, checksum-verified. Models already in LM Studio are added without downloading.
- **OpenAI Compatible (Ollama / LocalAI / vLLM):** Offline or self-hosted inference via any OpenAI-compatible API endpoint (`http://localhost:11434/v1`).
- **LM Studio:** Direct local model integration (`http://localhost:1234/v1`).
- **Google Gemini:** High-speed cloud translations using Gemini 3.8 Flash, Gemini 3.5 Flash-Lite, or Gemini 4 (Argon / Hydrogen / Carbon) with your own API key.
- **Google Translate:** Zero-config translation with no API key required, plus optional official Google Cloud Translation API support.
- **Automatic Fallback Chain:** If your active provider goes offline or exceeds quota, requests seamlessly fall back to your secondary providers.

---

### 🎨 4. Writing Styles & Custom Prompts
Choose between tailored preset modes or create your own:
- **Natural / Standard:** Fluent everyday phrasing.
- **Formal & Corporate:** Professional tone for business emails and official correspondence.
- **Casual & Friendly:** Conversational flow for social media and chat.
- **Academic & Technical:** High rigor and terminology preservation for scientific papers.
- **Concise Summary:** Condenses foreign text into essential key points.
- **Custom System Prompt:** Fully customize prompts using `{target}` and `{source}` placeholders.
- **Context-Aware Memory:** Optionally send recent translations (2–10 messages, 30-minute RAM-only TTL) to AI providers (*TranslateAI Engine, Gemini, LM Studio, OpenAI Compatible*) for consistent pronouns, terms, and tone, with one-click memory reset.

---

### 🌍 5. 11 UI Languages & Native RTL Layout
Change the app's interface language anytime from the persistent bottom-left bar:
- 🇹🇷 Türkçe • 🇬🇧 English • 🇫🇷 Français • 🇩🇪 Deutsch • 🇪🇸 Español • 🇷🇺 Русский • 🇸🇦 العربية *(Full RTL)* • 🇮🇱 עברית *(Full RTL)* • 🇨🇳 简体中文 • 🇯🇵 日本語 • 🇰🇷 한국어

---

### 🛡️ 6. Privacy & Safety by Design
- **Complete Clipboard Protection:** Backs up and restores all clipboard formats (text, HTML, images, file lists) with zero pollution.
- **DPAPI Key Encryption:** API keys are encrypted via **Windows Credential Locker (DPAPI)** and never saved in plaintext files.
- **Focus Guard:** Translations abort safely if the active window changes during processing, preventing unintended paste actions.

---

## 📸 Screenshots

<img src="docs/screenshots/11_home.png" width="49%" alt="TranslateAI"> <img src="docs/screenshots/12_dark.png" width="49%" alt="TranslateAI">

| Dictation | Dictation Panel |
|:---:|:---:|
| ![Dictation](docs/screenshots/9_dictation.png) | ![Dictation Panel](docs/screenshots/10_dictation_panel.png) |

| Languages & Dedicated Prompts | OCR & Screen Snip Settings |
|:---:|:---:|
| ![Languages](docs/screenshots/1_languages.png) | ![OCR Settings](docs/screenshots/2_ocr.png) |

| AI Providers & TranslateAI Engine | System-Wide Shortcuts |
|:---:|:---:|
| ![Providers](docs/screenshots/3_providers.png) | ![Shortcuts](docs/screenshots/4_shortcuts.png) |

| Quick Language Switcher (Alt+M) | Floating Translation Popup (Alt+N) |
|:---:|:---:|
| ![Language Switcher](docs/screenshots/7_language_picker.png) | ![Popup](docs/screenshots/8_translation_popup.png) |

| General Settings & Multi-Language Bar | Privacy & History Control |
|:---:|:---:|
| ![General](docs/screenshots/0_general.png) | ![Privacy](docs/screenshots/6_history.png) |

---

## ⌨️ Shortcut Reference

| Shortcut | Feature | Description |
|:---|:---|:---|
| <kbd>Alt</kbd> + <kbd>B</kbd> | **In-Place Translation** | Replaces highlighted text directly with translation. |
| <kbd>Alt</kbd> + <kbd>N</kbd> | **Popup Translation** | Shows translation in a modern floating window. |
| <kbd>Alt</kbd> + <kbd>O</kbd> | **Screen Snip & OCR** | Select any screen area to scan and translate text. |
| <kbd>Alt</kbd> + <kbd>M</kbd> | **Language Switcher** | Opens quick target language selector HUD. |
| <kbd>Alt</kbd> + <kbd>V</kbd> | **Polish & Fluency** | Rephrases text for clarity, style, and fluency. |
| <kbd>Alt</kbd> + <kbd>C</kbd> | **Spelling & Grammar** | Automatically fixes grammar and spelling errors. |
| <kbd>Alt</kbd> + <kbd>D</kbd> | **Dictation** | Speak; the translation is typed at the cursor. |

---

## 🛠️ Build from Source

Requires Rust (MSVC), Visual Studio 2022 Build Tools with C++ and CMake, the Vulkan SDK (`VULKAN_SDK`) and libclang (`LIBCLANG_PATH`).

```powershell
.\build.ps1          # release build in dist\TranslateAI-1.0.2
.\build.ps1 -NoGpu   # CPU only, no Vulkan SDK needed
.\build.ps1 -Test    # run the tests first
```

Keep the three `.exe` files together. Put `.gguf` translation models in `models\` and Whisper models in `models\whisper\`. The previous Python version is still in `src/`.

---

## 📄 License

This project is licensed under the [MIT License](LICENSE).
