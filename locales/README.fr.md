<div align="center">

# 🌐 TranslateAI

### **No Barrier, No Border**

*Assistant moderne de traduction par IA, d'OCR et d'écriture pour Windows 10 & 11.*

[![Plateforme](https://img.shields.io/badge/Plateforme-Windows%2010%20%2F%2011-0078D6?logo=windows&logoColor=white)](https://microsoft.com/windows)
[![Version](https://img.shields.io/badge/Version-v1.0.2-success?logo=github)](https://github.com/eYushaa/TranslateAI/releases)
[![Rust](https://img.shields.io/badge/Rust-Tauri%202-0e7a66?logo=rust&logoColor=white)](https://tauri.app/)
[![Licence](https://img.shields.io/badge/Licence-MIT-blue.svg)](../LICENSE)

---

**[English](../README.md) • [Türkçe](README.tr.md) • [Español](README.es.md) • [Français](README.fr.md) • [Deutsch](README.de.md) • [Русский](README.ru.md) • [العربية](README.ar.md) • [עברית](README.he.md) • [简体中文](README.zh.md) • [日本語](README.ja.md) • [한국어](README.ko.md)**

---

</div>

## 🌟 Présentation

**TranslateAI** est un utilitaire Windows moderne et ultra-rapide qui intègre la traduction par intelligence artificielle, la capture OCR d'écran, des modèles locaux `.gguf` hors-ligne et l'amélioration de vos écrits dans toutes vos applications favorites.

Que vous écriviez un e-mail dans Outlook, discutiez sur Slack/Discord, développiez dans VS Code ou naviguiez sur le Web, TranslateAI s'active partout grâce à des raccourcis clavier universels.

> **« No Barrier, No Border »** — Communiquez librement dans toutes les langues, partout sur votre bureau, en toute confidentialité.

---

## 🆕 Nouveautés de la v1.0.2

### 🎙️ Dictée avec traduction en direct — `Alt + D`

![](../docs/screenshots/10_dictation_panel.png)

- **Parlez dans votre langue, écrivez dans une autre.** Cliquez dans un champ de texte, appuyez sur `Alt + D` et parlez. La traduction s'écrit au curseur pendant que vous parlez.
- **Elle se corrige toute seule.** À la fin de la phrase, la traduction entière est comparée à ce que vous avez dit et seules les parties fausses sont réécrites.
- **Une pause ne coupe pas la phrase.** Réfléchissez puis continuez : les deux parties sont écoutées ensemble et traduites comme une seule phrase.
- **Commandes vocales :** supprimer, tout supprimer, annuler, rétablir, nouvelle ligne, envoyer, arrêter la dictée. « Envoyer » appuie sur Entrée ou Ctrl + Entrée, à votre choix.
- **Votre texte est protégé.** Si vous modifiez le champ à la main, la dictée n'y touche pas.
- **Privé.** La voix est reconnue sur votre ordinateur par un modèle Whisper local, sur la carte graphique si possible. L'audio n'est envoyé nulle part.
- **À votre façon :** langue parlée et langue cible, micro, durée de pause, écriture en direct ou dictée simple sans traduction.

### ✨ Autres nouveautés

- **Design entièrement nouveau** avec thèmes clair et sombre, page d'accueil pour traduire vite et réglages enregistrés automatiquement.
- **Réécrit en Rust.** Python n'est plus nécessaire ; vos réglages, clés et historique sont conservés.
- **Fenêtre fluide :** avec le moteur local, la traduction `Alt + N` apparaît mot à mot.
- **Bibliothèque de modèles :** téléchargez des modèles de traduction dans l'application. Ceux de LM Studio sont ajoutés sans téléchargement.
- **Moteur local plus rapide :** il utilise la carte graphique et les couches d'accélération des modèles (MTP).
- **Lecture d'écran pour toutes les écritures :** japonais, chinois, coréen, russe, grec, hébreu, hindi et plus, toujours hors ligne.

---

## 🆕 Nouveautés de la v1.0.1

- **🧠 Moteur intégré TranslateAI Engine (`.gguf` et contexte auto-extensible) :** Crée automatiquement un dossier `models/` à côté de l'application et exécute vos modèles `.gguf` 100 % hors-ligne. Inclut **l'extension automatique du contexte (`4K → 8K → 16K → 50K`)** jusqu'à une limite configurable (par défaut **10K**) et **la réduction dynamique du contexte** pour les textes longs.
- **💬 Traduction sensible au contexte (Context-Aware) :** Mémorise vos dernières traductions (5 derniers messages pendant 30 minutes en RAM uniquement) afin de préserver les pronoms, les noms, la terminologie et le ton tout au long d'une conversation.
- **🔌 Fournisseur OpenAI Compatible :** Nom unifié en **OpenAI Compatible** et onglets modernes stables sans flèches de défilement.
- **🇮🇱 Interface en hébreu & support RTL complet (`עברית`) :** Ajout complet de l'hébreu avec prise en charge native de droite à gauche (RTL), soit 11 langues d'interface.
- **🎨 Finitions visuelles et ergonomie :** Cases à cocher avec coches vectorielles nettes, noms de langues épurés sans mentions entre parenthèses et notes d'aide grises sous chaque raccourci.
- **🏷️ Identité officielle TranslateAI :** Nommage unifié et exécutable mis à jour vers `TranslateAI.exe`.

---

## 📥 Téléchargement & Démarrage Rapide

Aucune connaissance technique ni installation de Python n'est requise :

1. Rendez-vous dans la section **[Releases (Versions)](https://github.com/eYushaa/TranslateAI/releases)** sur GitHub.
2. Téléchargez **`TranslateAI-Setup.exe`** et lancez l'application d'installation.
3. Ouvrez l'application et téléchargez un modèle sur la page *Fournisseurs*. Pour la dictée, téléchargez un modèle Whisper sur la page *Dictée*.
4. Et voilà **TranslateAI** prêt à l'emploi dans votre **barre des tâches Windows** !

---

## ✨ Fonctionnalités Principales

### 🎙️ Dictée avec Traduction en Direct
- Appuyez sur `Alt + D` dans n'importe quel champ de texte et parlez : la traduction s'écrit pendant que vous parlez.
- Une fois la phrase complète, elle est comparée à ce que vous avez dit et seules les parties erronées sont corrigées.
- Vous pouvez marquer une pause en pleine phrase : la suite y est rattachée et le tout est traduit comme une seule phrase.
- Les commandes vocales (supprimer, envoyer, annuler, nouvelle ligne) s'exécutent après une courte pause.
- La voix est reconnue sur votre ordinateur par un modèle Whisper local ; l'audio n'est envoyé nulle part.

---

### 🚀 1. Raccourcis Universels et Remplacement Direct
- **`Alt + B` — Traduction sur place :** Sélectionnez un texte et appuyez sur `Alt + B`. Le texte est immédiatement remplacé par sa traduction.
- **`Alt + N` — Fenêtre contextuelle flottante :** Affiche la traduction dans une élégante bulle près du curseur sans modifier le texte original. La traduction s'affiche mot à mot pendant que le moteur local l'écrit.
- **`Alt + O` — Capture d'écran et OCR :** Sélectionnez une zone à l'écran ; le texte est instantanément reconnu et traduit.
- **`Alt + M` — Sélecteur rapide de langue :** Changez de langue cible à la volée via une barre de recherche rapide.
- **`Alt + V` — Amélioration et fluidité :** Réécrit le texte sélectionné pour le rendre plus professionnel et naturel, sans changer de langue.
- **`Alt + C` — Correction orthographique et grammaticale :** Corrige toutes les fautes de frappe et de grammaire en un clic.

---

### 📸 2. Moteur OCR Double (Windows Natif & IA Vision)
- **Rapide et Hors-ligne :** Utilise `Windows.Media.Ocr` pour une reconnaissance de texte instantanée et 100 % hors-ligne.
- **Toutes les écritures, toujours hors ligne :** Les écritures sans pack de langue Windows (japonais, chinois, coréen, russe, grec, hébreu, hindi…) sont lues par votre modèle Gemma 4 local ; l'image ne quitte pas votre PC.
- **Secours IA Vision :** Si le texte n'est pas détecté, l'application bascule automatiquement sur **Google Gemini Vision**.
- **Outil de capture fluide :** Écran assombri avec mire de sélection ; annulation facile via Échap ou clic droit.

---

### 🤖 3. Modèles d'IA Multi-Fournisseurs & Moteur GGUF
- **TranslateAI Engine (`.gguf` intégré) :** Exécute les modèles `.gguf` du dossier `models/` 100 % hors-ligne sans serveur externe, avec **contexte auto-extensible (`4K → 8K → 16K → 50K`)**, limite maximale configurable (**10K** par défaut dans *Fournisseurs → TranslateAI Engine*) et **réduction dynamique du contexte**.
- **Bibliothèque de modèles :** Téléchargez des modèles de traduction depuis Hugging Face sur la page des fournisseurs (Index-Translate 2B, Gemma 4 E2B/E4B, Translate Gemma 4 sub-E2B, Hy-MT3 1.8B, Qwen3.5 0.8B), vérifiés par somme de contrôle. Ceux déjà dans LM Studio sont ajoutés sans téléchargement.
- **OpenAI Compatible (Ollama / LocalAI / vLLM) :** Confidentialité totale via API compatible OpenAI (`http://localhost:11434/v1`).
- **LM Studio :** Prise en charge directe des modèles locaux (`http://localhost:1234/v1`).
- **Google Gemini :** Traduction cloud haute fidélité via Gemini 3.8 Flash, Gemini 3.5 Flash-Lite ou Gemini 4 (Argon / Hydrogen / Carbon).
- **Google Translate :** Prêt à l'emploi sans clé API.

---

## 📸 Captures d'écran

<img src="../docs/screenshots/11_home.png" width="49%" alt="TranslateAI"> <img src="../docs/screenshots/12_dark.png" width="49%" alt="TranslateAI">

| Dictée | Panneau de dictée |
|:---:|:---:|
| ![Dictée](../docs/screenshots/9_dictation.png) | ![Panneau de dictée](../docs/screenshots/10_dictation_panel.png) |

| Langues et Prompts personnalisés | Paramètres OCR et Capture |
|:---:|:---:|
| ![Langues](../docs/screenshots/1_languages.png) | ![Paramètres OCR](../docs/screenshots/2_ocr.png) |

| Fournisseurs d'IA et Modèles | Raccourcis universels |
|:---:|:---:|
| ![Fournisseurs](../docs/screenshots/3_providers.png) | ![Raccourcis](../docs/screenshots/4_shortcuts.png) |

| Sélecteur rapide de langue (Alt+M) | Fenêtre flottante de traduction (Alt+N) |
|:---:|:---:|
| ![Sélecteur](../docs/screenshots/7_language_picker.png) | ![Fenêtre flottante](../docs/screenshots/8_translation_popup.png) |

| Paramètres généraux & Barre de langue | Confidentialité & Historique |
|:---:|:---:|
| ![Général](../docs/screenshots/0_general.png) | ![Confidentialité](../docs/screenshots/6_history.png) |

---

## ⌨️ Raccourcis Clavier

| Raccourci | Action | Description |
|:---|:---|:---|
| <kbd>Alt</kbd> + <kbd>B</kbd> | **Traduire sur place** | Remplace le texte sélectionné directement par sa traduction. |
| <kbd>Alt</kbd> + <kbd>N</kbd> | **Traduire dans une bulle** | Affiche la traduction dans une fenêtre flottante. |
| <kbd>Alt</kbd> + <kbd>O</kbd> | **Capture & OCR** | Découpe une zone de l'écran pour en extraire et traduire le texte. |
| <kbd>Alt</kbd> + <kbd>M</kbd> | **Changer de langue** | Ouvre le menu de recherche rapide de langue. |
| <kbd>Alt</kbd> + <kbd>V</kbd> | **Perfectionner le style** | Améliore la fluidité et le vocabulaire du texte. |
| <kbd>Alt</kbd> + <kbd>C</kbd> | **Corriger la grammaire** | Corrige les fautes d'orthographe et de grammaire. |
| <kbd>Alt</kbd> + <kbd>D</kbd> | **Dictée** | Parlez ; la traduction s'écrit au curseur. |

---

## 📄 Licence

Ce projet est sous licence [MIT](../LICENSE).
