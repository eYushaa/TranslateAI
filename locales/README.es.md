<div align="center">

# 🌐 TranslateAI

### **No Barrier, No Border**

*Asistente moderno de traducción por IA, OCR y escritura para Windows 10 y 11.*

[![Plataforma](https://img.shields.io/badge/Plataforma-Windows%2010%20%2F%2011-0078D6?logo=windows&logoColor=white)](https://microsoft.com/windows)
[![Versión](https://img.shields.io/badge/Versi%C3%B3n-v1.0.2-success?logo=github)](https://github.com/eYushaa/TranslateAI/releases)
[![Rust](https://img.shields.io/badge/Rust-Tauri%202-0e7a66?logo=rust&logoColor=white)](https://tauri.app/)
[![Licencia](https://img.shields.io/badge/Licencia-MIT-blue.svg)](../LICENSE)

---

**[English](../README.md) • [Türkçe](README.tr.md) • [Español](README.es.md) • [Français](README.fr.md) • [Deutsch](README.de.md) • [Русский](README.ru.md) • [العربية](README.ar.md) • [עברית](README.he.md) • [简体中文](README.zh.md) • [日本語](README.ja.md) • [한국어](README.ko.md)**

---

</div>

## 🌟 Resumen

**TranslateAI** es una herramienta de escritorio para Windows que integra traducción inteligente, captura OCR de pantalla, modelos locales `.gguf` sin conexión y mejora de redacción en todo tu sistema operativo.

Ya sea redactando correos en Outlook, chateando en Discord/Slack, programando en VS Code o leyendo artículos en el navegador, TranslateAI funciona al instante mediante cómodos atajos globales.

> **«No Barrier, No Border»** — Comunícate libremente en cualquier idioma, en cualquier lugar de tu escritorio, con total privacidad.

---

## 🆕 Novedades de la versión v1.0.2

### 🎙️ Dictado con traducción en vivo — `Alt + D`

![](../docs/screenshots/10_dictation_panel.png)

- **Habla en tu idioma, escribe en otro.** Haz clic en cualquier campo de texto, pulsa `Alt + D` y habla. La traducción se escribe en el cursor mientras hablas.
- **Se corrige sola.** Al terminar la frase, la traducción completa se compara con lo que dijiste y solo se reescriben las partes incorrectas.
- **Una pausa no rompe la frase.** Para a pensar y continúa: las dos partes se escuchan juntas y se traducen como una sola frase.
- **Comandos de voz:** borrar, borrar todo, deshacer, rehacer, nueva línea, enviar, terminar dictado. Tú eliges si «enviar» pulsa Enter o Ctrl + Enter.
- **Tu texto está a salvo.** Si editas el campo a mano, el dictado no toca lo que escribiste.
- **Privado.** La voz se reconoce en tu ordenador con un modelo Whisper local, en la tarjeta gráfica si la hay. El audio no se envía a ningún sitio.
- **A tu gusto:** idioma hablado y de destino, micrófono, duración de la pausa, escritura en vivo o dictado sin traducción.

### ✨ Otras novedades

- **Diseño totalmente nuevo** con temas claro y oscuro, página de inicio para traducir rápido y ajustes que se guardan solos.
- **Reescrito en Rust.** Ya no hace falta Python; se conservan tus ajustes, claves e historial.
- **Ventana emergente fluida:** con el motor local, la traducción de `Alt + N` aparece palabra por palabra.
- **Biblioteca de modelos:** descarga modelos de traducción desde la app. Los que ya tienes en LM Studio se añaden sin descargar.
- **Motor local más rápido:** funciona en la tarjeta gráfica y usa las capas de aceleración de los modelos (MTP).
- **Lectura de pantalla para todas las escrituras:** japonés, chino, coreano, ruso, griego, hebreo, hindi y más, también sin conexión.

---

## 🆕 Novedades de la versión v1.0.1

- **🧠 Motor integrado TranslateAI Engine (`.gguf` y contexto autoampliable):** Crea automáticamente una carpeta `models/` junto a la aplicación y ejecuta modelos `.gguf` 100 % sin conexión. Incluye **expansión automática de contexto (`4K → 8K → 16K → 50K`)** hasta un límite configurable (por defecto **10K**) y **recorte dinámico de contexto** para textos largos.
- **💬 Traducción sensible al contexto (Context-Aware):** Recuerda tus traducciones recientes (por defecto los últimos 5 mensajes durante 30 minutos solo en RAM) para mantener la coherencia de pronombres, nombres, terminología y tono.
- **🔌 Proveedor OpenAI Compatible:** Proveedor local unificado bajo el nombre **OpenAI Compatible** y pestañas modernas sin flechas de desplazamiento ni saltos de tamaño.
- **🇮🇱 Interfaz en hebreo y soporte RTL (`עברית`):** Traducción completa de la interfaz al hebreo con diseño nativo de derecha a izquierda (RTL), sumando 11 idiomas de interfaz.
- **🎨 Mejoras visuales y de usabilidad:** Marcas de verificación vectoriales nítidas, nombres nativos limpios en los selectores de idioma y notas descriptivas debajo de cada atajo de teclado.
- **🏷️ Renombrado oficial a TranslateAI:** Marca unificada y ejecutable actualizado a `TranslateAI.exe`.

---

## 📥 Descarga e Inicio Rápido

No necesitas Python, consola ni configuraciones complicadas:

1. Visita la sección **[Releases (Versiones)](https://github.com/eYushaa/TranslateAI/releases)** en GitHub.
2. Descarga **`TranslateAI-Setup.exe`** y ejecuta el instalador.
3. Abre la app y descarga un modelo en la página *Proveedores*. Para dictar, descarga un modelo Whisper en la página *Dictado*.
4. ¡Listo, aquí tienes **TranslateAI** en la **bandeja del sistema** de Windows preparado para usar!

---

## ✨ Características Principales

### 🎙️ Dictado con Traducción en Vivo
- Pulse `Alt + D` en cualquier campo de texto y hable: la traducción se escribe mientras habla.
- Al completar la frase, se compara con lo que dijo y solo se corrigen las partes erróneas.
- Puedes hacer una pausa en mitad de la frase: lo que digas después se une a ella y se traduce como una sola frase.
- Los comandos de voz como borrar, enviar, deshacer o nueva línea se ejecutan tras una breve pausa.
- La voz se reconoce en su equipo con un modelo Whisper local; el audio no se envía a ningún sitio.

---

### 🚀 1. Atajos Globales y Reemplazo Directo
- **`Alt + B` — Traducir en el lugar:** Selecciona cualquier texto y presiona `Alt + B`. El texto se sustituye al instante por su traducción.
- **`Alt + N` — Ventana emergente flotante:** Muestra la traducción en un recuadro emergente junto al cursor sin modificar el texto original. La traducción aparece palabra por palabra mientras el motor local la escribe.
- **`Alt + O` — Captura de pantalla y OCR:** Recorta cualquier área de la pantalla; el texto se reconoce y traduce de inmediato.
- **`Alt + M` — Selector rápido de idioma:** Cambia el idioma de destino al instante con una barra de búsqueda rápida.
- **`Alt + V` — Pulir y mejorar fluidez:** Reescribe el texto seleccionado para que suene más profesional y fluido en su mismo idioma.
- **`Alt + C` — Corrector ortográfico y gramatical:** Corrige errores tipográficos y de gramática en un solo clic.

---

### 📸 2. Motor OCR Dual (Windows Nativo e IA Vision)
- **Rápido y sin conexión:** Utiliza `Windows.Media.Ocr` nativo para reconocimiento inmediato sin consumir internet.
- **Todas las escrituras, también sin conexión:** Lo que Windows no puede leer por falta de paquete de idioma (japonés, chino, coreano, ruso, griego, hebreo, hindi…) lo lee su modelo Gemma 4 local; la imagen no sale de su PC.
- **Respaldo con IA Vision:** Si el texto no es legible o tiene tipografías complejas, utiliza automáticamente **Google Gemini Vision**.
- **Herramienta de recorte:** Pantalla atenuada con cruz de selección; cancelación rápida con Escape o clic derecho.

---

### 🤖 3. Múltiples Proveedores de IA y Motor GGUF Integrado
- **TranslateAI Engine (`.gguf` integrado):** Ejecuta modelos `.gguf` desde la carpeta `models/` 100 % sin conexión y sin servidores externos, con **contexto autoampliable (`4K → 8K → 16K → 50K`)**, límite máximo configurable (por defecto **10K** en *Proveedores → TranslateAI Engine*) y **recorte dinámico de contexto**.
- **Biblioteca de modelos:** Descarga modelos de traducción desde Hugging Face en la página de proveedores (Index-Translate 2B, Gemma 4 E2B/E4B, Translate Gemma 4 sub-E2B, Hy-MT3 1.8B, Qwen3.5 0.8B), verificados por suma de comprobación. Los que ya están en LM Studio se añaden sin descargar.
- **OpenAI Compatible (Ollama / LocalAI / vLLM):** 100 % privado y sin conexión mediante API compatible con OpenAI (`http://localhost:11434/v1`).
- **LM Studio:** Integración directa con modelos locales (`http://localhost:1234/v1`).
- **Google Gemini:** Traducciones en la nube con Gemini 3.8 Flash, Gemini 3.5 Flash-Lite o Gemini 4 (Argon / Hydrogen / Carbon).
- **Google Translate:** Listo para usar sin necesidad de clave API.

---

## 📸 Capturas de pantalla

<img src="../docs/screenshots/11_home.png" width="49%" alt="TranslateAI"> <img src="../docs/screenshots/12_dark.png" width="49%" alt="TranslateAI">

| Dictado | Panel de dictado |
|:---:|:---:|
| ![Dictado](../docs/screenshots/9_dictation.png) | ![Panel de dictado](../docs/screenshots/10_dictation_panel.png) |

| Idiomas y Prompts personalizados | Ajustes de OCR y Captura |
|:---:|:---:|
| ![Idiomas](../docs/screenshots/1_languages.png) | ![Ajustes OCR](../docs/screenshots/2_ocr.png) |

| Proveedores de IA y Modelos | Atajos en todo el sistema |
|:---:|:---:|
| ![Proveedores](../docs/screenshots/3_providers.png) | ![Atajos](../docs/screenshots/4_shortcuts.png) |

| Selector rápido de idioma (Alt+M) | Ventana emergente de traducción (Alt+N) |
|:---:|:---:|
| ![Selector](../docs/screenshots/7_language_picker.png) | ![Ventana emergente](../docs/screenshots/8_translation_popup.png) |

| Ajustes generales y Barra de idioma | Privacidad e Historial |
|:---:|:---:|
| ![General](../docs/screenshots/0_general.png) | ![Privacidad](../docs/screenshots/6_history.png) |

---

## ⌨️ Atajos de Teclado

| Atajo | Acción | Descripción |
|:---|:---|:---|
| <kbd>Alt</kbd> + <kbd>B</kbd> | **Traducir en el lugar** | Reemplaza el texto seleccionado directamente con la traducción. |
| <kbd>Alt</kbd> + <kbd>N</kbd> | **Traducir en ventana** | Muestra la traducción en un recuadro flotante. |
| <kbd>Alt</kbd> + <kbd>O</kbd> | **Captura y OCR** | Recorta un área de la pantalla para reconocer y traducir texto. |
| <kbd>Alt</kbd> + <kbd>M</kbd> | **Cambiar idioma** | Abre el menú rápido para elegir el idioma de destino. |
| <kbd>Alt</kbd> + <kbd>V</kbd> | **Pulir estilo** | Mejora la redacción y naturalidad del texto. |
| <kbd>Alt</kbd> + <kbd>C</kbd> | **Corregir gramática** | Soluciona faltas de ortografía y errores gramaticales. |
| <kbd>Alt</kbd> + <kbd>D</kbd> | **Dictado** | Hable; la traducción se escribe en el cursor. |

---

## 📄 Licencia

Este proyecto está bajo la licencia [MIT](../LICENSE).
