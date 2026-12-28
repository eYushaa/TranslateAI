<div align="center">

# 🌐 TranslateAI

### **No Barrier, No Border**

*Windows 10 ve 11 için modern, sistem geneli yapay zeka çeviri, OCR ve metin asistanı.*

[![Platform](https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011-0078D6?logo=windows&logoColor=white)](https://microsoft.com/windows)
[![Release](https://img.shields.io/badge/Release-v1.0.2-success?logo=github)](https://github.com/eYushaa/TranslateAI/releases)
[![Rust](https://img.shields.io/badge/Rust-Tauri%202-0e7a66?logo=rust&logoColor=white)](https://tauri.app/)
[![Lisans](https://img.shields.io/badge/Lisans-MIT-blue.svg)](../LICENSE)

---

**[English](../README.md) • [Türkçe](README.tr.md) • [Español](README.es.md) • [Français](README.fr.md) • [Deutsch](README.de.md) • [Русский](README.ru.md) • [العربية](README.ar.md) • [עברית](README.he.md) • [简体中文](README.zh.md) • [日本語](README.ja.md) • [한국어](README.ko.md)**

---

</div>

## 🌟 Genel Bakış

**TranslateAI**, yüksek kaliteli yapay zeka çevirisini, ekrandan kırparak metin tanıma (OCR) özelliğini, çevrimdışı `.gguf` yerel modellerini ve profesyonel metin parlatma yeteneklerini Windows sisteminizin her yerine getiren yeni nesil bir masaüstü uygulamasıdır.

Outlook'ta e-posta yazarken, Slack veya Discord'da mesajlaşırken, VS Code'da kod geliştirirken ya da internette gezinirken; kısayol tuşlarıyla işletim sisteminin herhangi bir yerinde doğrudan çalışır.

> **"No Barrier, No Border"** — Dil engellerini ve sınırları ortadan kaldırarak masaüstünüzde tam gizlilik ve sıfır sürtünmeyle özgürce iletişim kurun.

---

## 🆕 v1.0.2 Yenilikleri

### 🎙️ Dikte ile canlı çeviri — `Alt + D`

![](../docs/screenshots/10_dictation_panel.png)

- **Kendi dilinizde konuşun, başka dilde yazın.** Herhangi bir yazı alanına tıklayın, `Alt + D` tuşlarına basıp konuşun. Çeviri, siz konuşurken imlecin olduğu yere yazılır.
- **Kendini düzeltir.** Cümle bitince çevirinin tamamı söylediğiniz cümleyle karşılaştırılır ve yalnızca yanlış kısımlar yeniden yazılır.
- **Duraksamak cümleyi bölmez.** Düşünmek için durup devam edin: iki parça birlikte dinlenir, tek cümle olarak çevrilir ve alandaki metin düzeltilir.
- **Sesli komutlar:** “sil”, “hepsini sil”, “geri al”, “yinele”, “yeni satır”, “gönder”, “dikteyi bitir”. “Gönder” komutunun Enter'a mı Ctrl + Enter'a mı basacağını siz seçersiniz.
- **Yazdıklarınız güvende.** Alanı elle değiştirirseniz dikte sizin yazdığınıza dokunmaz.
- **Gizli.** Konuşma, bilgisayarınızdaki Whisper modeliyle, varsa ekran kartınızda tanınır. Ses hiçbir yere gönderilmez.
- **Seçim sizin:** konuşma ve hedef dil, mikrofon, duraksama süresi, canlı yazma açık ya da kapalı, istenirse çevirisiz düz dikte.

### ✨ Diğer yenilikler

- **Baştan sona yeni tasarım:** açık ve koyu tema, hızlı çeviri için ana sayfa, kendiliğinden kaydedilen ayarlar.
- **Rust ile yeniden yazıldı.** Python gerekmez. Mevcut ayarlarınız, anahtarlarınız ve geçmişiniz korunur.
- **Akan çeviri kutusu:** yerel motorla `Alt + N` çevirisi bir anda değil, kelime kelime görünür.
- **Model kitaplığı:** çeviri modellerini uygulamanın içinden indirin (Index-Translate 2B, Gemma 4 E2B/E4B, Translate Gemma 4 sub-E2B, Hy-MT3 1.8B, Qwen3.5 0.8B). LM Studio'daki modelleriniz indirilmeden eklenir.
- **Daha hızlı yerel motor:** ekran kartında çalışır ve modellerin hızlandırma katmanlarını (MTP) kullanır.
- **Bütün yazı sistemlerinde ekrandan okuma:** Japonca, Çince, Korece, Rusça, Yunanca, İbranice, Hintçe ve diğerleri; yine çevrimdışı, yerel Gemma 4 modelinizle.

---

## 🆕 v1.0.1 Yenilikleri

- **🧠 Dahili TranslateAI Engine (`.gguf` Motoru & Otomatik Artan Bağlam):** Uygulama dizininde otomatik `models/` klasörü oluşturur ve `.gguf` modellerini harici sunucu gerekmeden %100 çevrimdışı çalıştırır. Uzun metinlerde **otomatik artan bağlam (`4K → 8K → 16K → 50K`)**, *Sağlayıcılar → TranslateAI Engine* üzerinden ayarlanabilen üst sınır (varsayılan **10K**) ve **dinamik bağlam kısaltma** sunar.
- **💬 Bağlam Anlama (Context-Aware Translation):** Son çevirilerinizi (varsayılan son 5 mesaj, 30 dakika boyunca yalnızca RAM'de) yapay zeka sağlayıcılarına referans olarak gönderir; böylece sohbet boyunca zamirler, özel isimler, terimler ve üslup tutarlı kalır.
- **🔌 OpenAI Compatible Sağlayıcı:** Yerel/özel uç nokta sağlayıcısı **OpenAI Compatible** adıyla sadeleştirildi; sağlayıcı sekmeleri kaydırma okları ve boyut oynaması olmadan modern hap (pill) tasarımına geçirildi.
- **🇮🇱 İbranice Arayüz ve Tam RTL Desteği (`עברית`):** Arapçanın yanı sıra sağdan sola (RTL) düzen desteğiyle tam İbranice arayüz eklendi (toplam 11 arayüz dili).
- **🎨 Arayüz İyileştirmeleri:** Onay kutularında net vektörel tik işaretleri, dil seçicide gereksiz Türkçe parantezlerin kaldırılması ve Kısayollar sayfasında her başlığın altında bilgilendirici gri açıklamalar eklendi.
- **🏷️ Resmi Ad Güncellemesi (TranslateAI):** Uygulama adı, çalıştırılabilir dosya (`TranslateAI.exe`) ve ayar dizini **TranslateAI** olarak birleştirildi.

---

## 📥 İndirme ve Hızlı Başlangıç

Python, terminal veya karmaşık teknik ayarlarla uğraşmanıza gerek yoktur:

1. GitHub üzerindeki **[Releases (Sürümler)](https://github.com/eYushaa/TranslateAI/releases)** sayfasına gidin.
2. **`TranslateAI-Setup.exe`** dosyasını indirin ve kurulumu çalıştırın.
3. Uygulamayı açın ve *Sağlayıcılar* sayfasından bir model indirin. Dikte için *Dikte* sayfasından bir Whisper modeli indirin.
4. İşte **TranslateAI** karşınızda! Uygulama **Windows Sistem Tepsisi**'nde kullanıma hazırdır.

---

## ✨ Özellikler

### 🎙️ Dikte ile Canlı Çeviri
- Herhangi bir yazı alanında `Alt + D` tuşlarına basıp konuşun: siz konuşurken çeviri yazılır.
- Cümle tamamlanınca çeviri, ana dilinizdeki cümleyle karşılaştırılır ve yalnızca yanlış kısımlar düzeltilir.
- Cümlenin ortasında duraksayabilirsiniz: devamı öncekiyle birleştirilir ve tek cümle olarak çevrilir.
- Kısa bir duraksamadan sonra “sil”, “gönder”, “geri al”, “yinele”, “yeni satır”, “hepsini sil” ya da “dikteyi bitir” deyin; komut olarak uygulanır.
- Konuşma, bilgisayarınızdaki Whisper modeliyle tanınır; ses hiçbir yere gönderilmez. Modeli *Dikte* sayfasından bir kez indirmeniz yeterlidir.

---

### 🚀 1. Sistem Geneli Kısayollar ve Yerinde Değiştirme
- **`Alt + B` — Yerinde Çeviri (In-Place):** Herhangi bir uygulamada bir metni seçin ve `Alt + B` tuşlarına basın. Seçili metin silinip yerine anında çevirisi yazılır.
- **`Alt + N` — Yüzen Açılır Pencere (Popup):** Orijinal metninizi değiştirmeden, çeviriyi imlecinizin hemen yanında beliren şık ve gölgeli açılır kutucukta gösterir. Yerel motor yazdıkça çeviri kelime kelime görünür.
- **`Alt + O` — Ekrandan Kırpma & OCR Çevirisi:** Ekranınızdaki herhangi bir yazı alanını fareyle seçin; sistem metni anında tanır ve seçimin yanında çevirisini gösterir.
- **`Alt + M` — Hızlı Hedef Dil Değiştirici (HUD):** Hedef çeviri dilini anında değiştirmek için Spotlight tarzı hızlı seçim menüsünü açar.
- **`Alt + V` — Metin İyileştirme & Akıcılık:** Seçtiğiniz metni dilini değiştirmeden daha profesyonel, akıcı ve etkileyici bir üslupla yeniden yazar.
- **`Alt + C` — İmla ve Dilbilgisi Düzeltme:** Seçili metindeki tüm yazım yanlışlarını, noktalama hatalarını ve dilbilgisi bozukluklarını tek hamlede düzeltir.

---

### 📸 2. Gelişmiş Ekran OCR (Windows Yerel & Gemini Vision)
- **Ultra Hızlı & Çevrimdışı:** İnternet gerektirmeden, doğrudan Windows'un dahili `Windows.Media.Ocr` motorunu kullanarak donanım hızlandırmalı metin tanıma sağlar.
- **Bütün Yazılar, Yine Çevrimdışı:** Windows'ta dil paketi olmayan yazıları (Japonca, Çince, Korece, Rusça, Yunanca, İbranice, Hintçe…) yerel Gemma 4 modeliniz okur; görüntü bilgisayarınızdan çıkmaz.
- **Yapay Zeka Vision Desteği:** Yerel OCR metin tespit edemediğinde veya stilize fontlarla karşılaşıldığında otomatik olarak **Google Gemini Vision** modeline geçer.
- **Etkileşimli Ekran Kırpıcı:** Karartılmış katman, artı imleç, piksel boyut rozeti; sağ tık veya Esc ile anında iptal.
- **Panoya Otomatik Kopyalama:** Tanınan orijinal metni otomatik olarak panonuza kopyalama seçeneği.

---

### 🤖 3. Çoklu Sağlayıcı Mimarisi ve Dahili GGUF Motoru
İster dahili çevrimdışı modellerle ister yerel sunucu veya bulut modellerinizle çalışın:
- **TranslateAI Engine (Dahili `.gguf`):** `models/` klasöründeki `.gguf` modellerini doğrudan uygulama içinde %100 çevrimdışı çalıştırır. *Sağlayıcılar → TranslateAI Engine* sekmesinden yapılandırılabilen maksimum bağlam sınırı (varsayılan **10K**), **otomatik bağlam genişletme (`4K → 8K → 16K → 50K`)** ve **dinamik bağlam kısaltma** içerir.
- **Model kitaplığı:** Çeviri modellerini *Sağlayıcılar* sayfasından Hugging Face’ten indirin (Index-Translate 2B, Gemma 4 E2B/E4B, Translate Gemma 4 sub-E2B, Hy-MT3 1.8B, Qwen3.5 0.8B); dosyalar özetiyle doğrulanır. LM Studio’da bulunan modeller indirilmeden eklenir.
- **OpenAI Compatible (Ollama / LocalAI / vLLM):** OpenAI uyumlu sunucular (`http://localhost:11434/v1`) üzerinden yerel ve gizli çeviri.
- **LM Studio:** Model listeleme ve bağlantı testi desteğiyle doğrudan entegrasyon (`http://localhost:1234/v1`).
- **Google Gemini:** Kendi API anahtarınızla Gemini 3.8 Flash, Gemini 3.5 Flash-Lite ve Gemini 4 (Argon / Hydrogen / Carbon) modelleriyle ultra hızlı çeviri.
- **Google Translate:** API anahtarı gerektirmeyen hazır çeviri motoru ve resmî Cloud Translation API desteği.
- **Otomatik Yedekleme Zinciri (Fallback):** Bir sağlayıcı çevrimdışı olduğunda istek otomatik olarak belirlediğiniz diğer sağlayıcıya yönlendirilir.

---

### 🎨 4. Çeviri Üslupları ve Özel Prompt Desteği
Çevirilerinizi ihtiyacınıza göre uyarlayın:
- **Doğal / Standart:** Günlük konuşma akışına uygun, doğal ve akıcı ifadeler.
- **Resmi ve Kurumsal:** İş e-postaları ve resmî yazışmalar için kurumsal ve profesyonel ton.
- **Günlük ve Samimi:** Sosyal medya ve sohbet uygulamaları için samimi ve doğal üslup.
- **Akademik ve Teknik:** Bilimsel makaleler, terimler ve kodlar için yüksek hassasiyet.
- **Kısa ve Öz Özetleme:** Uzun yabancı metinleri ana hatlarıyla özetler.
- **Özel Sistem Promptu:** `{target}` ve `{source}` parametreleriyle kendi kurallarınızı belirleyin.
- **Bağlam Anlama Belleği:** Önceki çevirileri (2–10 mesaj, 30 dakika yalnızca RAM'de) yapay zeka sağlayıcılarına (*TranslateAI Engine, Gemini, LM Studio, OpenAI Compatible*) bağlam olarak göndererek zamir ve terim uyumunu korur; tek tıkla sıfırlanabilir.

---

### 🌍 5. 11 Farklı Arayüz Dili ve Sağdan Sola (RTL) Desteği
Ayarlar penceresinin sol altındaki dil seçiciden uygulamanın tüm arayüzünü anında değiştirebilirsiniz:
- 🇹🇷 Türkçe • 🇬🇧 English • 🇫🇷 Français • 🇩🇪 Deutsch • 🇪🇸 Español • 🇷🇺 Русский • 🇸🇦 العربية *(Tam RTL)* • 🇮🇱 עברית *(Tam RTL)* • 🇨🇳 简体中文 • 🇯🇵 日本語 • 🇰🇷 한국어

---

### 🛡️ 6. Tasarımdan Gelen Güvenlik ve Gizlilik
- **Kusursuz Pano Koruma:** Çeviri sırasında pano yedeklenir ve işlem bittiğinde tüm biçimleriyle (metin, HTML, görsel, dosya listeleri) orijinal haline geri yüklenir.
- **Şifreli Anahtar Depolama:** API anahtarları düz metin JSON dosyalarında **saklanmaz**. Windows DPAPI (Kimlik Bilgisi Yöneticisi) ile şifrelenir.
- **Pencere ve Odak Koruması:** Çeviri sürerken başka bir pencereye geçilirse işlem iptal edilir; yanlış yere metin yapıştırılması engellenir.

---

## 📸 Ekran Görüntüleri

<img src="../docs/screenshots/11_home.png" width="49%" alt="TranslateAI"> <img src="../docs/screenshots/12_dark.png" width="49%" alt="TranslateAI">

| Dikte | Dikte Paneli |
|:---:|:---:|
| ![Dikte](../docs/screenshots/9_dictation.png) | ![Dikte Paneli](../docs/screenshots/10_dictation_panel.png) |

| Diller ve Özel Promptlar | OCR & Ekran Alıntısı Ayarları |
|:---:|:---:|
| ![Diller](../docs/screenshots/1_languages.png) | ![OCR Ayarları](../docs/screenshots/2_ocr.png) |

| Yapay Zeka Sağlayıcıları | Sistem Geneli Kısayollar |
|:---:|:---:|
| ![Sağlayıcılar](../docs/screenshots/3_providers.png) | ![Kısayollar](../docs/screenshots/4_shortcuts.png) |

| Hızlı Dil Seçici (Alt+M) | Yüzen Çeviri Kutucuğu (Alt+N) |
|:---:|:---:|
| ![Hızlı Dil Seçici](../docs/screenshots/7_language_picker.png) | ![Çeviri Kutusu](../docs/screenshots/8_translation_popup.png) |

| Genel Ayarlar & Arayüz Dili Barı | Gizlilik ve Önbellek Kontrolü |
|:---:|:---:|
| ![Genel](../docs/screenshots/0_general.png) | ![Gizlilik](../docs/screenshots/6_history.png) |

---

## ⌨️ Varsayılan Kısayol Tuşları

| Kısayol | İşlem | Açıklama |
|:---|:---|:---|
| <kbd>Alt</kbd> + <kbd>B</kbd> | **Yerinde Değiştirerek Çevir** | Seçili metni doğrudan çevirisiyle değiştirir. |
| <kbd>Alt</kbd> + <kbd>N</kbd> | **Açılır Kutuda Çevir** | Metni değiştirmeden yüzen popup kutucuğunda gösterir. |
| <kbd>Alt</kbd> + <kbd>O</kbd> | **Ekrandan Kırp & Çevir (OCR)** | Ekrandaki herhangi bir yazı alanını seçerek anında çevirir. |
| <kbd>Alt</kbd> + <kbd>M</kbd> | **Hızlı Hedef Dil Değiştirici** | Hedef dili hızlıca değiştirmek için arama menüsünü açar. |
| <kbd>Alt</kbd> + <kbd>V</kbd> | **Metin İyileştirme (Akıcılık)** | Metni aynı dilde daha etkili ve profesyonel hale getirir. |
| <kbd>Alt</kbd> + <kbd>C</kbd> | **İmla ve Dilbilgisi Düzeltme** | Metindeki yazım ve gramer hatalarını düzeltir. |
| <kbd>Alt</kbd> + <kbd>D</kbd> | **Dikte** | Konuşun; çeviri imlecin olduğu yere yazılsın. |

---

## 🛠️ Kaynaktan Derleme

Gerekenler: Rust (MSVC), C++ ve CMake araçlarıyla Visual Studio 2022 Build Tools, Vulkan SDK (`VULKAN_SDK`) ve libclang (`LIBCLANG_PATH`).

```powershell
.\build.ps1          # sürüm derlemesi: dist\TranslateAI-1.0.2
.\build.ps1 -NoGpu   # yalnızca işlemci, Vulkan SDK gerekmez
.\build.ps1 -Test    # önce testleri çalıştırır
```

Üç `.exe` dosyası aynı klasörde durmalıdır. `.gguf` çeviri modelleri `models\`, Whisper modelleri `models\whisper\` klasörüne konur. Önceki Python sürümü `src/` içinde durur.

---

## 📄 Lisans

Bu proje [MIT Lisansı](../LICENSE) kapsamında lisanslanmıştır.
