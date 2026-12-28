<div align="center">

# 🌐 TranslateAI

### **No Barrier, No Border**

*Ein moderner, systemweiter KI-Übersetzungs-, OCR- und Schreibassistent für Windows 10 & 11.*

[![Plattform](https://img.shields.io/badge/Plattform-Windows%2010%20%2F%2011-0078D6?logo=windows&logoColor=white)](https://microsoft.com/windows)
[![Release](https://img.shields.io/badge/Release-v1.0.2-success?logo=github)](https://github.com/eYushaa/TranslateAI/releases)
[![Rust](https://img.shields.io/badge/Rust-Tauri%202-0e7a66?logo=rust&logoColor=white)](https://tauri.app/)
[![Lizenz](https://img.shields.io/badge/Lizenz-MIT-blue.svg)](../LICENSE)

---

**[English](../README.md) • [Türkçe](README.tr.md) • [Español](README.es.md) • [Français](README.fr.md) • [Deutsch](README.de.md) • [Русский](README.ru.md) • [العربية](README.ar.md) • [עברית](README.he.md) • [简体中文](README.zh.md) • [日本語](README.ja.md) • [한국어](README.ko.md)**

---

</div>

## 🌟 Überblick

**TranslateAI** ist ein intelligentes, blitzschnelles Windows-Dienstprogramm, das erstklassige KI-Übersetzung, Texterkennung vom Bildschirm (OCR), lokale `.gguf`-Offline-Modelle und Textoptimierung direkt auf Tastendruck bereitstellt.

Ganz gleich, ob Sie E-Mails in Outlook verfassen, in Slack/Discord chatten, in VS Code programmieren oder im Internet surfen: TranslateAI funktioniert überall über intuitive Tastenkombinationen.

> **„No Barrier, No Border“** — Grenzenlos und barrierefrei in jeder Sprache kommunizieren, mit maximalem Datenschutz.

---

## 🆕 Neu in v1.0.2

### 🎙️ Diktat mit Live-Übersetzung — `Alt + D`

![](../docs/screenshots/10_dictation_panel.png)

- **In Ihrer Sprache sprechen, in einer anderen schreiben.** In ein beliebiges Textfeld klicken, `Alt + D` drücken und sprechen. Die Übersetzung erscheint am Cursor, während Sie noch reden.
- **Korrigiert sich selbst.** Am Satzende wird die ganze Übersetzung mit dem Gesagten verglichen; nur falsche Stellen werden neu geschrieben.
- **Eine Pause zerreißt den Satz nicht.** Sprechen Sie nach einer Denkpause einfach weiter: Beide Teile werden zusammen gehört und als ein Satz übersetzt.
- **Sprachbefehle:** löschen, alles löschen, rückgängig, wiederholen, neue Zeile, senden, Diktat beenden. „Senden“ drückt wahlweise Enter oder Strg + Enter.
- **Ihr Text bleibt sicher.** Was Sie von Hand ändern, lässt das Diktat in Ruhe.
- **Privat.** Die Sprache wird mit einem lokalen Whisper-Modell auf Ihrem Computer erkannt, wenn möglich auf der Grafikkarte. Audio wird nirgendwohin gesendet.
- **Einstellbar:** Sprech- und Zielsprache, Mikrofon, Pausenlänge, Live-Schreiben oder reines Diktat ohne Übersetzung.

### ✨ Weitere Neuerungen

- **Komplett neues Design** mit hellem und dunklem Thema, Startseite für schnelle Übersetzungen und automatisch gespeicherten Einstellungen.
- **In Rust neu geschrieben.** Python ist nicht mehr nötig; vorhandene Einstellungen, Schlüssel und Verlauf bleiben erhalten.
- **Fließendes Popup:** Mit der lokalen Engine erscheint die `Alt + N`-Übersetzung Wort für Wort.
- **Modellbibliothek:** Übersetzungsmodelle direkt in der App laden. Modelle aus LM Studio werden ohne Download hinzugefügt.
- **Schnellere lokale Engine:** läuft auf der Grafikkarte und nutzt die Beschleunigungsschichten der Modelle (MTP).
- **Texterkennung für alle Schriften:** Japanisch, Chinesisch, Koreanisch, Russisch, Griechisch, Hebräisch, Hindi und mehr, weiterhin offline.

---

## 🆕 Neu in v1.0.1

- **🧠 Integrierte TranslateAI Engine (`.gguf`-Laufzeit & automatische Kontexterweiterung):** Erstellt automatisch einen `models/`-Ordner im Anwendungs­verzeichnis und führt `.gguf`-Modelle 100 % offline aus. Mit **automatischer Kontexterweiterung (`4K → 8K → 16K → 50K`)** bis zu einem konfigurierbaren Limit (Standard **10K**) sowie **dynamischer Kontextkürzung** für lange Texte.
- **💬 Kontextbewusste Übersetzung (Context-Aware):** Merkt sich die letzten Übersetzungen (Standard: letzte 5 Nachrichten für 30 Minuten ausschließlich im RAM), um Pronomen, Namen, Fachbegriffe und Tonfall konsistent zu halten.
- **🔌 Anbieter OpenAI Compatible:** Einheitliche Benennung als **OpenAI Compatible** sowie moderne Tab-Buttons ohne Scrollpfeile oder Breitensprünge.
- **🇮🇱 Hebräische UI & volle RTL-Unterstützung (`עברית`):** Vollständige hebräische Oberfläche mit nativem Rechts-nach-Links-Layout (insgesamt 11 UI-Sprachen).
- **🎨 UI- und Detailverbesserungen:** Scharfe Vektor-Häkchen für Checkboxen, saubere Sprachnamen ohne Klammerzusätze und graue Hinweistexte unter den Tastenkombinationen.
- **🏷️ Offizieller Name TranslateAI:** Einheitliche Umbenennung von Anwendung und ausführbarer Datei in `TranslateAI.exe`.

---

## 📥 Download & Schnelleinrichtung

Keine technischen Kenntnisse oder Python-Installationen erforderlich:

1. Besuchen Sie den Bereich **[Releases](https://github.com/eYushaa/TranslateAI/releases)** auf GitHub.
2. Laden Sie **`TranslateAI-Setup.exe`** herunter und führen Sie das Setup aus.
3. Öffnen Sie die App und laden Sie auf der Seite *Anbieter* ein Modell. Für das Diktat laden Sie auf der Seite *Diktat* ein Whisper-Modell.
4. Und schon ist **TranslateAI** im **Windows-Systemabschnitt** startklar für Sie!

---

## ✨ Wichtigste Funktionen

### 🎙️ Diktat mit Live-Übersetzung
- Drücken Sie in einem beliebigen Textfeld `Alt + D` und sprechen Sie: Die Übersetzung wird schon während des Sprechens geschrieben.
- Ist der Satz vollständig, wird er mit dem Gesagten verglichen; nur falsche Stellen werden korrigiert.
- Pausen mitten im Satz sind kein Problem: Die Fortsetzung wird angefügt und als ein Satz übersetzt.
- Sprachbefehle wie Löschen, Senden, Rückgängig oder Neue Zeile werden nach einer kurzen Pause ausgeführt.
- Die Spracherkennung läuft mit einem lokalen Whisper-Modell auf Ihrem Computer; Audio wird nirgendwohin gesendet.

---

### 🚀 1. Globale Tastenkombinationen & Direkt-Ersetzung
- **`Alt + B` — Direkt-Übersetzung (In-Place):** Beliebigen Text markieren und `Alt + B` drücken. Der Text wird sofort an Ort und Stelle durch die Übersetzung ersetzt.
- **`Alt + N` — Schwebendes Popup-Fenster:** Zeigt die Übersetzung in einem eleganten Infofenster neben dem Mauszeiger an, ohne das Original zu verändern. Die Übersetzung erscheint Wort für Wort, während die lokale Engine sie schreibt.
- **`Alt + O` — Bildschirmschnitt & OCR:** Beliebigen Bildschirmbereich markieren; erkannter Text wird sofort ausgelesen und übersetzt.
- **`Alt + M` — Schnelle Zielsprachauswahl:** Ändern Sie Ihre Zielsprache jederzeit blitzschnell über ein zentriertes Suchfenster.
- **`Alt + V` — Text polieren & optimieren:** Formuliert den markierten Text um, damit er flüssiger, professioneller und stilistisch eleganter klingt.
- **`Alt + C` — Grammatik- & Rechtschreibkorrektur:** Korrigiert Tippfehler und Grammatikfehler direkt an Ort und Stelle.

---

### 📸 2. Duale OCR-Engine (Natives Windows & KI-Vision)
- **Schnell & Offline:** Nutzt hardwarebeschleunigtes natives `Windows.Media.Ocr` für sofortige Offline-Texterkennung ohne Internetverbindung.
- **Alle Schriften, weiterhin offline:** Schriften ohne Windows-Sprachpaket (Japanisch, Chinesisch, Koreanisch, Russisch, Griechisch, Hebräisch, Hindi…) liest Ihr lokales Gemma-4-Modell; das Bild verlässt Ihren PC nicht.
- **KI-Vision-Fallback:** Erkennt das lokale OCR keinen Text, wechselt das System automatisch zu **Google Gemini Vision**.
- **Fadenkreuz-Auswahl:** Abgedunkelter Bildschirm mit Pixelgrößenanzeige; Abbruch jederzeit mit Escape oder Rechtsklick.

---

### 🤖 3. Multi-Provider-KI & Integrierte GGUF-Engine
- **TranslateAI Engine (Integriertes `.gguf`):** Führt `.gguf`-Modelle aus dem Ordner `models/` 100 % offline direkt in der App aus – inklusive **automatischer Kontexterweiterung (`4K → 8K → 16K → 50K`)**, konfigurierbarem Max-Limit (Standard **10K** unter *Anbieter → TranslateAI Engine*) und **dynamischer Kontextkürzung**.
- **Modellbibliothek:** Übersetzungsmodelle auf der Seite *Anbieter* von Hugging Face laden (Index-Translate 2B, Gemma 4 E2B/E4B, Translate Gemma 4 sub-E2B, Hy-MT3 1.8B, Qwen3.5 0.8B), per Prüfsumme verifiziert. In LM Studio vorhandene Modelle werden ohne Download hinzugefügt.
- **OpenAI Compatible (Ollama / LocalAI / vLLM):** 100 % privat und offline über OpenAI-kompatible Schnittstellen (`http://localhost:11434/v1`).
- **LM Studio:** Direkte Integration lokaler Modelle (`http://localhost:1234/v1`).
- **Google Gemini:** Höchste Geschwindigkeit und Präzision mit Gemini 3.8 Flash, Gemini 3.5 Flash-Lite oder Gemini 4 (Argon / Hydrogen / Carbon).
- **Google Translate:** Sofort einsatzbereit ohne API-Schlüssel, optional mit offizieller Google Cloud Translation API.
- **Automatischer Fallback:** Bei Ausfall eines Anbieters springt automatisch die nächste konfigurierte KI ein.

---

## 📸 Screenshots

<img src="../docs/screenshots/11_home.png" width="49%" alt="TranslateAI"> <img src="../docs/screenshots/12_dark.png" width="49%" alt="TranslateAI">

| Diktat | Diktat-Leiste |
|:---:|:---:|
| ![Diktat](../docs/screenshots/9_dictation.png) | ![Diktat-Leiste](../docs/screenshots/10_dictation_panel.png) |

| Sprachen & Eigene Prompts | OCR & Bildschirmschnitt-Optionen |
|:---:|:---:|
| ![Sprachen](../docs/screenshots/1_languages.png) | ![OCR-Einstellungen](../docs/screenshots/2_ocr.png) |

| KI-Anbieter & Endpunkte | Globale Tastenkombinationen |
|:---:|:---:|
| ![Anbieter](../docs/screenshots/3_providers.png) | ![Kombinationen](../docs/screenshots/4_shortcuts.png) |

| Schnellauswahl der Zielsprache (Alt+M) | Schwebendes Infofenster (Alt+N) |
|:---:|:---:|
| ![Schnellauswahl](../docs/screenshots/7_language_picker.png) | ![Infofenster](../docs/screenshots/8_translation_popup.png) |

| Allgemeine Einstellungen & Sprachleiste | Datenschutz & Verlauf |
|:---:|:---:|
| ![Allgemein](../docs/screenshots/0_general.png) | ![Datenschutz](../docs/screenshots/6_history.png) |

---

## ⌨️ Tastaturkürzel

| Tastenkombination | Aktion | Beschreibung |
|:---|:---|:---|
| <kbd>Alt</kbd> + <kbd>B</kbd> | **Direkt übersetzen** | Ersetzt den markierten Text direkt durch die Übersetzung. |
| <kbd>Alt</kbd> + <kbd>N</kbd> | **Im Popup anzeigen** | Öffnet die Übersetzung in einem schwebenden Fenster. |
| <kbd>Alt</kbd> + <kbd>O</kbd> | **OCR-Bildschirmschnitt** | Bildschirmbereich auswählen, Text erkennen und übersetzen. |
| <kbd>Alt</kbd> + <kbd>M</kbd> | **Zielsprache wechseln** | Öffnet die Schnellauswahl für die Übersetzungssprache. |
| <kbd>Alt</kbd> + <kbd>V</kbd> | **Text polieren** | Verbessert Stil und Formulierung in derselben Sprache. |
| <kbd>Alt</kbd> + <kbd>C</kbd> | **Grammatik korrigieren** | Behebt Tipp- und Grammatikfehler automatisch. |
| <kbd>Alt</kbd> + <kbd>D</kbd> | **Diktat** | Sprechen Sie; die Übersetzung erscheint am Cursor. |

---

## 📄 Lizenz

Dieses Projekt ist unter der [MIT-Lizenz](../LICENSE) lizenziert.
