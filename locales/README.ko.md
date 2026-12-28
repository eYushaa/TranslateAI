<div align="center">

# 🌐 TranslateAI

### **No Barrier, No Border**

*Windows 10 & 11을 위한 시스템 전역 AI 번역, 화면 OCR 및 문장 다듬기 비서.*

[![Platform](https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011-0078D6?logo=windows&logoColor=white)](https://microsoft.com/windows)
[![Release](https://img.shields.io/badge/Release-v1.0.2-success?logo=github)](https://github.com/eYushaa/TranslateAI/releases)
[![Rust](https://img.shields.io/badge/Rust-Tauri%202-0e7a66?logo=rust&logoColor=white)](https://tauri.app/)
[![License](https://img.shields.io/badge/License-MIT-blue.svg)](../LICENSE)

---

**[English](../README.md) • [Türkçe](README.tr.md) • [Español](README.es.md) • [Français](README.fr.md) • [Deutsch](README.de.md) • [Русский](README.ru.md) • [العربية](README.ar.md) • [עברית](README.he.md) • [简体中文](README.zh.md) • [日本語](README.ja.md) • [한국어](README.ko.md)**

---

</div>

## 🌟 개요

**TranslateAI**는 윈도우 환경 어디서나 고품질 AI 번역, 내장 `.gguf` 오프라인 엔진, 화면 캡처 텍스트 인식(OCR), 그리고 세련된 문장 다듬기를 전역 단축키로 손쉽게 호출할 수 있는 생산성 데스크톱 유틸리티입니다.

Outlook에서 이메일을 작성하거나, Slack/Discord에서 대화할 때, VS Code에서 코딩하거나 웹 서핑 중일 때도 작업 흐름을 끊지 않고 자연스럽게 번역할 수 있습니다.

> **"No Barrier, No Border"** — 언어의 장벽과 국경을 넘어 데스크톱 위에서 완벽한 개인정보 보호와 함께 자유롭게 소통하세요.

---

## 🆕 v1.0.2 새로운 기능

### 🎙️ 실시간 번역 받아쓰기 — `Alt + D`

![](../docs/screenshots/10_dictation_panel.png)

- **내 언어로 말하고 다른 언어로 쓰세요.** 입력란을 클릭하고 `Alt + D`를 누른 뒤 말하면, 말하는 동안 번역이 커서 위치에 입력됩니다.
- **스스로 고칩니다.** 문장이 끝나면 번역 전체를 말한 내용과 비교해 틀린 부분만 다시 씁니다.
- **잠시 멈춰도 문장이 끊기지 않습니다.** 생각한 뒤 이어서 말하면 두 부분을 함께 듣고 한 문장으로 번역합니다.
- **음성 명령:** 삭제, 모두 삭제, 실행 취소, 다시 실행, 새 줄, 보내기, 받아쓰기 종료. ‘보내기’가 Enter와 Ctrl + Enter 중 무엇을 누를지 고를 수 있습니다.
- **내가 쓴 글은 안전합니다.** 직접 고친 내용은 받아쓰기가 건드리지 않습니다.
- **개인 정보 보호.** 음성은 내 컴퓨터의 로컬 Whisper 모델이 인식하며, 그래픽 카드가 있으면 사용합니다. 오디오는 어디에도 전송되지 않습니다.
- **원하는 대로:** 말하는 언어와 대상 언어, 마이크, 멈춤 길이, 실시간 입력, 번역 없는 받아쓰기.

### ✨ 그 밖의 새로운 점

- **완전히 새로운 디자인:** 라이트와 다크 테마, 빠른 번역을 위한 홈, 자동으로 저장되는 설정.
- **Rust로 다시 작성.** Python이 더 이상 필요 없으며 기존 설정, 키, 기록은 그대로 유지됩니다.
- **흐르는 팝업:** 로컬 엔진에서는 `Alt + N` 번역이 단어 단위로 나타납니다.
- **모델 라이브러리:** 앱 안에서 번역 모델을 다운로드하세요. LM Studio에 있는 모델은 다운로드 없이 추가됩니다.
- **더 빠른 로컬 엔진:** 그래픽 카드에서 실행되며 모델의 가속 레이어(MTP)를 사용합니다.
- **모든 문자를 읽는 화면 인식:** 일본어, 중국어, 한국어, 러시아어, 그리스어, 히브리어, 힌디어 등을 여전히 오프라인으로 읽습니다.

---

## 🆕 v1.0.1 새로운 기능

- **🧠 내장 TranslateAI Engine (`.gguf` 실행 및 자동 컨텍스트 확장):** 앱 실행 폴더 옆에 `models/` 폴더를 자동 생성하고 `.gguf` 모델을 100% 오프라인 실행합니다. 긴 텍스트 번역 시 설정 가능한 상한(기본 **10K**)까지 **자동 컨텍스트 확장(`4K → 8K → 16K → 50K`)**과 **동적 컨텍스트 축소**를 지원합니다.
- **💬 문맥 인식 번역 (Context-Aware Translation):** 최근 번역 기록(기본 최근 5개 메시지, RAM에만 30분 보관)을 AI 제공자에게 참고 문맥으로 전달하여 대화 내 대명사, 고유명사, 용어 및 어조의 일관성을 유지합니다.
- **🔌 OpenAI Compatible 제공자:** 로컬 호환 제공자 이름을 **OpenAI Compatible**로 통일하고, 스크롤 화살표나 크기 흔들림이 없는 깔끔한 필(Pill) 탭 UI를 적용했습니다.
- **🇮🇱 히브리어 UI 및 RTL 완벽 지원 (`עברית`):** 아랍어에 이어 오른쪽에서 왼쪽(RTL) 레이아웃이 적용된 히브리어 UI가 추가되었습니다 (총 11개 UI 언어).
- **🎨 UI 및 사용성 개선:** 선명한 벡터 체크박스 아이콘, 괄호 설명이 제거된 깔끔한 언어 이름, 각 단축키 제목 아래 회색 안내 문구를 추가했습니다.
- **🏷️ 공식 이름 TranslateAI 변경:** 앱 브랜드, 실행 파일(`TranslateAI.exe`), 설정 경로를 **TranslateAI**로 통일했습니다.

---

## 📥 다운로드 및 빠른 시작

파이썬 설치나 복잡한 명령어 설정이 필요 없습니다:

1. GitHub의 **[Releases (릴리스)](https://github.com/eYushaa/TranslateAI/releases)** 페이지로 이동합니다.
2. **`TranslateAI-Setup.exe`**를 다운로드하여 설치 프로그램을 실행합니다.
3. 앱을 열고 *제공자* 페이지에서 모델을 다운로드하세요. 받아쓰기를 쓰려면 *받아쓰기* 페이지에서 Whisper 모델을 다운로드하세요.
4. 이제 **윈도우 시스템 트레이**에서 바로 **TranslateAI**를 사용할 수 있습니다!

---

## ✨ 주요 기능

### 🎙️ 음성 입력과 실시간 번역
- 입력란에서 `Alt + D`를 누르고 말하면 말하는 동안 번역이 입력됩니다.
- 문장이 끝나면 원래 문장과 비교해 잘못된 부분만 고칩니다.
- 문장 중간에 멈춰도 괜찮습니다. 이어서 말한 내용이 합쳐져 한 문장으로 번역됩니다.
- 잠시 멈춘 뒤 삭제, 보내기, 실행 취소, 새 줄 같은 음성 명령을 말하면 실행됩니다.
- 음성은 컴퓨터의 Whisper 모델로 인식되며 어디로도 전송되지 않습니다.

---

### 🚀 1. 시스템 전역 단축키 & 원본 대체 번역
- **`Alt + B` — 제자리 번역 (In-Place):** 텍스트를 선택하고 `Alt + B`를 누르면 즉시 번역문으로 대체됩니다.
- **`Alt + N` — 플로팅 팝업 번역:** 원본을 변경하지 않고 커서 옆에 나타나는 깔끔한 팝업창에서 번역을 확인합니다. 로컬 엔진이 작성하는 대로 번역이 단어 단위로 나타납니다.
- **`Alt + O` — 화면 캡처 및 OCR 번역:** 화면의 이미지, 영상, 문서 속 글자를 마우스로 드래그하여 즉시 인식하고 번역합니다.
- **`Alt + M` — 빠른 목표 언어 변경:** 중앙 검색창을 통해 목표 번역 언어를 실시간으로 손쉽게 전환합니다.
- **`Alt + V` — 문장 다듬기 & 자연스러운 표현:** 원본 언어를 유지하며 더 명확하고 전문적인 어조로 문장을 리라이팅합니다.
- **`Alt + C` — 맞춤법 및 문법 교정:** 오타와 문법 오류를 원클릭으로 수정합니다.

---

### 📸 2. 듀얼 OCR 엔진 (Windows 네이티브 & AI Vision)
- **초고속 오프라인 인식:** 인터넷 연결 없이 윈도우 내장 `Windows.Media.Ocr`을 활용하여 빠르고 정확하게 텍스트를 추출합니다.
- **모든 문자를 오프라인으로:** Windows 언어 팩이 없는 문자(일본어, 중국어, 한국어, 러시아어, 그리스어, 히브리어, 힌디어 등)는 로컬 Gemma 4 모델이 읽으며, 이미지는 PC 밖으로 나가지 않습니다.
- **AI 비전 보조:** 복잡한 폰트나 인식 불가 텍스트의 경우 자동으로 **Google Gemini Vision**으로 전환됩니다.

---

### 🤖 3. 로컬 및 클라우드 AI 모델 + 내장 GGUF 엔진 지원
- **TranslateAI Engine (내장 `.gguf`):** `models/` 폴더에 있는 `.gguf` 모델을 외부 서버 없이 100% 오프라인으로 직접 실행하며, *제공자 → TranslateAI Engine*에서 설정 가능한 최대 한도(기본 **10K**) 내 **자동 컨텍스트 확장(`4K → 8K → 16K → 50K`)** 및 **동적 컨텍스트 축소**를 제공합니다.
- **모델 라이브러리:** 제공자 페이지에서 Hugging Face의 번역 모델을 내려받습니다(Index-Translate 2B, Gemma 4 E2B/E4B, Translate Gemma 4 sub-E2B, Hy-MT3 1.8B, Qwen3.5 0.8B, 체크섬 검증). LM Studio에 있는 모델은 다운로드 없이 추가됩니다.
- **OpenAI Compatible (Ollama / LocalAI / vLLM):** OpenAI 호환 API(`http://localhost:11434/v1`)를 통해 100% 오프라인 비공개 추론.
- **LM Studio:** 로컬 모델 환경과 간편 연결(`http://localhost:1234/v1`).
- **Google Gemini:** Gemini 3.8 Flash, Gemini 3.5 Flash-Lite 및 Gemini 4(Argon / Hydrogen / Carbon)를 통한 초고속 클라우드 번역.
- **Google Translate:** API 키 없이 즉시 사용 가능한 기본 엔진 제공.

---

## 📸 스크린샷

<img src="../docs/screenshots/11_home.png" width="49%" alt="TranslateAI"> <img src="../docs/screenshots/12_dark.png" width="49%" alt="TranslateAI">

| 음성 입력 | 음성 입력 패널 |
|:---:|:---:|
| ![음성 입력](../docs/screenshots/9_dictation.png) | ![음성 입력 패널](../docs/screenshots/10_dictation_panel.png) |

| 언어 설정 & 사용자 지정 프롬프트 | 화면 캡처 & OCR 설정 |
|:---:|:---:|
| ![언어 설정](../docs/screenshots/1_languages.png) | ![OCR 설정](../docs/screenshots/2_ocr.png) |

| AI 제공자 및 엔드포인트 | 시스템 전역 단축키 |
|:---:|:---:|
| ![AI 제공자](../docs/screenshots/3_providers.png) | ![단축키 설정](../docs/screenshots/4_shortcuts.png) |

| 빠른 언어 전환 HUD (Alt+M) | 플로팅 번역 팝업창 (Alt+N) |
|:---:|:---:|
| ![언어 전환](../docs/screenshots/7_language_picker.png) | ![번역 팝업](../docs/screenshots/8_translation_popup.png) |

| 일반 설정 & 인터페이스 언어 바 | 개인정보 및 기록 관리 |
|:---:|:---:|
| ![일반 설정](../docs/screenshots/0_general.png) | ![개인정보](../docs/screenshots/6_history.png) |

---

## ⌨️ 단축키 안내

| 단축키 | 기능 | 설명 |
|:---|:---|:---|
| <kbd>Alt</kbd> + <kbd>B</kbd> | **제자리 번역** | 선택한 텍스트를 번역문으로 바로 바꿉니다. |
| <kbd>Alt</kbd> + <kbd>N</kbd> | **팝업 번역** | 원본 변경 없이 팝업창에 번역을 표시합니다. |
| <kbd>Alt</kbd> + <kbd>O</kbd> | **화면 OCR 번역** | 화면 영역을 지정하여 텍스트를 읽고 번역합니다. |
| <kbd>Alt</kbd> + <kbd>M</kbd> | **언어 변경** | 목표 번역 언어를 빠르게 변경합니다. |
| <kbd>Alt</kbd> + <kbd>V</kbd> | **문장 다듬기** | 문장의 표현을 자연스럽고 매끄럽게 교정합니다. |
| <kbd>Alt</kbd> + <kbd>C</kbd> | **문법/맞춤법 교정** | 오탈자와 문법 오류를 자동으로 바로잡습니다. |
| <kbd>Alt</kbd> + <kbd>D</kbd> | **음성 입력** | 말하면 번역이 커서 위치에 입력됩니다. |

---

## 📄 라이선스

이 프로젝트는 [MIT 라이선스](../LICENSE)를 따릅니다.
