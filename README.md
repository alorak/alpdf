<p align="center">
  <img src="src-tauri/icons/icon.svg" width="112" alt="alpdf simgesi">
</p>

<h1 align="center">alpdf</h1>

<p align="center">
  macOS, Linux ve Windows için hızlı, sade ve tamamen yerel PDF okuyucu.<br>
  PDF'lerin, yer imlerin ve vurguların bilgisayarından çıkmaz.
</p>

<p align="center">
  <a href="https://github.com/alorak/alpdf/actions/workflows/build.yml"><img src="https://github.com/alorak/alpdf/actions/workflows/build.yml/badge.svg?branch=main" alt="Derleme durumu"></a>
  <img src="https://img.shields.io/badge/macOS-14%2B-111827" alt="macOS 14 ve üzeri">
  <img src="https://img.shields.io/badge/Apple%20Silicon-M1%2B-345ce6" alt="Apple Silicon">
  <img src="https://img.shields.io/badge/Tauri-2-24c8db" alt="Tauri 2">
</p>

![Okuyucu: küçük resimler, metin vurgusu ve belge içi arama](docs/images/okuyucu.png)

alpdf, web'de çalışan [alorak/pdf](https://github.com/alorak/pdf) okuyucusunun ([canlı sürüm](https://alorak.github.io/pdf/)) masaüstü uygulamasıdır. Aynı arayüze Finder'dan dosya açma, menü çubuğu simgesi, Türkçe uygulama menüsü ve macOS kaydetme penceresi ekler.

## Özellikler

**Okuma**
- Dikey veya yatay sayfa akışı, %20–%600 yakınlaştırma, sayfaya, genişliğe ya da yüksekliğe sığdırma
- Belge içinde arama, PDF'nin kendi içindekiler listesi ve solda ya da altta küçük resimler
- Tam ekran sunum modu
- PDF içindeki bağlantılar: web adresleri tarayıcıda, belge içi olanlar doğru sayfada açılır
- Parola korumalı PDF'ler; parola kaydedilmez, uygulama kapanınca unutulur
- Yazdırma; macOS'te sistemin yazdırma penceresiyle PDF'nin aslı basılır
- Her PDF'de kaldığın sayfayı hatırlama

**Düzenleme ve arşiv**
- Sayfaları yer imlerine ekleme, seçilen metni vurgulayarak kaydetme (sağ tık menüsü)
- Her PDF için ayrı **workspace**, workspace'leri gruplamak için **çalışma çantaları**
- Farklı PDF'lerden seçilen sayfaları tek workspace'te toplama, sıralama ve gerçek PDF olarak dışa aktarma
- Bütün arşivi tek `.pdfworkspace` dosyasına yedekleme ve geri yükleme

**macOS**
- Menü çubuğu simgesinde son açılan 5 PDF ve son 5 yer imi; tıklayınca ilgili sayfaya gider
- Finder'da "Birlikte Aç" desteği
- Yeni sürümü uygulamanın içinden kurma
- Pencere kapanınca arka planda çalışmaya devam etme, pencere boyutunu ve konumunu hatırlama

![Library: workspace kartları, yedekleme ve depolama özeti](docs/images/library.png)

## Kurulum

### macOS

1. `.dmg` dosyasını indir. Yayımlanmış sürümler [Releases](https://github.com/alorak/alpdf/releases) sayfasında yer alır. Sürüm yoksa [Actions](https://github.com/alorak/alpdf/actions/workflows/build.yml?query=branch%3Amain+is%3Asuccess) sayfasındaki son başarılı çalıştırmadan `alpdf-dmg` paketini al (GitHub girişi gerekir).
2. `.dmg` dosyasını aç, `alpdf` uygulamasını **Uygulamalar** klasörüne sürükle.
3. Uygulama Apple tarafından onaylı (notarized) olmadığı için macOS ilk açılışı engelleyebilir. Bu durumda **Sistem Ayarları → Gizlilik ve Güvenlik** bölümünden **Yine de Aç**'ı seç.

Paket Apple Silicon (M1 ve sonrası) içindir. Yayımlanmış sürümler yeni sürümü kendisi denetler ve onayınla kurar; **alpdf → Güncellemeleri Denetle…** ile elle de bakabilirsin.

### Linux ve Windows

Paketler x86_64 içindir ve aynı sayfalardan alınır (Actions'ta `alpdf-linux` ve `alpdf-windows`).

- **Linux:** `.deb`, `.rpm` veya `.AppImage`. GNOME'da panel simgesi için AppIndicator eklentisi gerekir; simge yoksa uygulamayı yeniden başlatmak gizlenen pencereyi geri getirir.
- **Windows:** `-setup.exe`. Paket imzasız olduğu için SmartScreen uyarı gösterebilir.
- Kısayollarda <kbd>⌘</kbd> yerine <kbd>Ctrl</kbd> kullanılır, tam ekran <kbd>F11</kbd>'dir.

Linux ve Windows'ta otomatik güncelleme yoktur; yeni sürüm elle kurulur.

## Kullanım

### PDF açma

| Yol | Ne olur? |
| --- | --- |
| Finder'dan aç | PDF arşivde varsa onun workspace'ine gider. Yoksa çantadaki boş bir workspace'i kullanır veya yenisini oluşturur. Mevcut PDF'nin üzerine yazmaz. |
| <kbd>⌘O</kbd> veya pencereye sürükle | PDF'yi **etkin workspace'e** açar. Orada farklı bir PDF varsa önce onay ister; onaylarsan eski PDF, yer imleri ve vurgular silinir. |

### Kısayollar

| Kısayol | İşlem |
| --- | --- |
| <kbd>⌘O</kbd> | PDF aç |
| <kbd>⌘F</kbd> | Belgede ara |
| <kbd>⌘P</kbd> | Yazdır |
| <kbd>⇧⌘L</kbd> | Library'yi aç / kapat |
| <kbd>⇧⌘P</kbd> | Sunum modu |
| <kbd>⌘+</kbd> / <kbd>⌘-</kbd> | Yakınlaştır / uzaklaştır |
| <kbd>⌘0</kbd> / <kbd>⌘1</kbd> | Sayfayı / genişliği sığdır |
| Ok tuşları, <kbd>Page Up</kbd> / <kbd>Page Down</kbd> | Önceki / sonraki sayfa |
| <kbd>Home</kbd> / <kbd>End</kbd> | İlk / son sayfa |
| <kbd>⌘R</kbd> | Arayüzü yeniden yükle |
| <kbd>⌘W</kbd> | Pencereyi kapat (uygulama açık kalır) |
| <kbd>⌘Q</kbd> | Çık |

### Web sürümünden geçiş

Web sürümüyle uygulamanın arşivleri ayrıdır ve eşitlenmez. Verileri taşımak için:

1. Web sürümünde **Library → Tümünü yedekle** ile `.pdfworkspace` dosyasını indir.
2. alpdf'te **Library → Yedeği geri yükle** ile bu dosyayı seç.

> [!WARNING]
> Geri yükleme birleştirme yapmaz; uygulamadaki bütün kayıtları yedektekilerle değiştirir.

## Veriler ve gizlilik

- Açılan PDF'nin bir kopyası uygulamanın içinde saklanır. Diskteki özgün dosya değişmez.
- PDF'ler, yer imleri ve vurgular macOS'te `~/Library/WebKit/com.alorak.alpdf`, Linux'ta `~/.local/share/com.alorak.alpdf`, Windows'ta `%LOCALAPPDATA%\com.alorak.alpdf` altında tutulur. Bu klasör silinirse arşiv de silinir; uygulamayı kaldırmadan önce yedek al.
- Arayüz dış sunuculara bağlanmaz; içerik güvenlik politikası (CSP) buna izin vermez. Tek ağ isteği macOS'teki güncelleme denetimidir: GitHub'dan sürüm bilgisi okunur, PDF'lerin veya kullanımın hakkında bilgi gönderilmez.
- Yedek dosyası **şifrelenmez**. Hassas belgeler içeriyorsa güvenli bir yerde sakla.

## Sınırlar

- Parola korumalı PDF'lerin sayfaları yeni bir PDF'ye dışa aktarılamaz.
- OCR yoktur; taranmış belgelerde yalnızca gömülü metin aranabilir.
- PDF'nin içeriği düzenlenemez. Vurgular ve yer imleri PDF dosyasına değil, uygulamaya kaydedilir.
- En fazla 20 çanta, çanta başına 20 workspace, workspace başına 100 yer imi ve derlenmiş 100 sayfa.

## Geliştirme

Gerekenler: Node.js 22+ (CI 24 kullanır), kararlı Rust sürümü ve [Tauri'nin sistem gereksinimleri](https://v2.tauri.app/start/prerequisites/) (macOS'te 14+ ve Xcode Command Line Tools).

```bash
git clone https://github.com/alorak/alpdf
cd alpdf
npm run setup    # web alt modülünü ve bağımlılıkları kurar
npm run dev      # uygulamayı geliştirme modunda açar
```

| Komut | İşlem |
| --- | --- |
| `npm run build` | Çalıştığı sistemin paketlerini üretir (`src-tauri/target/release/bundle/`) |
| `npm run web:build` | Yalnızca arayüzü `dist/` klasörüne derler |
| `npm test --prefix web` | Arayüzün birim testleri |
| `mkdir -p dist && cargo test --manifest-path src-tauri/Cargo.toml` | Rust testleri |
| `bash scripts/smoke-linux.sh` | Kurulu Linux paketini sanal ekranda, ayrı bir arşivle dener |
| `bash scripts/smoke-macos.sh` | `--target aarch64-apple-darwin` ile üretilen paketi gerçek Mac'te açıp dosya açma, yazdırma, parola ve çökmeden toparlanmayı dener |
| `scripts/update-macos.sh` | Eski bir sürümün kendini güncellemesini dener; kurulu uygulamayı ve arşivi sildiği için yalnızca CI'da çalışır |

> [!CAUTION]
> `smoke-macos.sh` kurulu alpdf ile aynı arşivi kullanır ve Mac'teki WebKit sayfa süreçlerini sonlandırır. Kendi Mac'inde çalıştırmadan önce yedek al ve Safari'deki işlerini kaydet.

### Yapı

```mermaid
flowchart LR
  subgraph page["Arayüz"]
    web["web/<br>alorak/pdf + PDF.js"]
    bridge["src/platform.js<br>masaüstü köprüsü"]
  end
  subgraph native["Tauri / Rust"]
    files["files.rs<br>açma ve kaydetme"]
    menu["menu.rs<br>uygulama menüsü"]
    tray["tray.rs<br>menü çubuğu simgesi"]
  end
  web <--> bridge
  bridge <--> files
  menu --> bridge
  bridge <--> tray
  web --> db[("IndexedDB")]
```

- **`web/`** alorak/pdf alt modülüdür. Arayüz değişiklikleri orada yapılır, kod buraya kopyalanmaz.
- **`vite.config.js`** derlemede web sürümünün `platform.js` modülünü `src/platform.js` ile değiştirir ve "tarayıcı" geçen metinleri uygulamaya uyarlar.
- **`src-tauri/src/lib.rs`** pencereyi, çıkışı ve sayfa süreci kapandığında toparlanmayı yönetir.
- Arayüz diskten kendi seçtiği bir yolu okuyamaz; yalnızca kullanıcının açtığı dosyaya verilen kimliği kullanır.
- Kayıtlar önce geçici klasörde tamamlanır; böylece yarım kalan yedek eskisini bozmaz.

> [!IMPORTANT]
> `src-tauri/tauri.conf.json` içindeki `com.alorak.alpdf` kimliğini değiştirme. Değişirse kullanıcıların mevcut arşivi uygulamada görünmez.

### Arayüzü güncelleme

```bash
git submodule update --remote web
npm ci --prefix web
npm test --prefix web && npm run web:build
git add web
```

### İstediğin zaman `.dmg` üretme

GitHub'da **Actions → Desktop app → Run workflow**. Varsayılan seçim testleri atlar ve yalnızca `.dmg` üretir; bitince sayfanın altındaki **Artifacts** bölümünden indirilir. Apple Silicon makineleri doluysa `macos-15-intel` seç, üretilen paket yine Apple Silicon içindir. Bu paketler kullanıcılara güncelleme olarak gitmez.

### Güncelleme anahtarı (bir kez)

Güncellemeler imzalıdır. Anahtar tanımlanana kadar uygulama güncelleme menüsü olmadan derlenir.

```bash
npm run tauri signer generate -- -w ~/.tauri/alpdf.key
gh variable set ALPDF_UPDATER_PUBKEY < ~/.tauri/alpdf.key.pub
gh secret set TAURI_SIGNING_PRIVATE_KEY < ~/.tauri/alpdf.key
gh secret set TAURI_SIGNING_PRIVATE_KEY_PASSWORD
```

> [!IMPORTANT]
> `~/.tauri/alpdf.key` dosyasını ve parolasını yedekle, repoya ekleme. Kaybolursa kurulu uygulamalara bir daha güncelleme gönderilemez.

### Sürüm yayımlama

1. Sürümü `package.json`, `package-lock.json`, `src-tauri/Cargo.toml` ve `src-tauri/Cargo.lock` dosyalarında güncelle.
2. Değişiklik `main` dalına girince etiketi gönder:

```bash
git tag v0.2.0
git push origin v0.2.0
```

CI testleri çalıştırır, uygulamayı macOS, Linux ve Windows'ta açıp dener, ardından paketleri ve macOS için imzalı güncellemeyi GitHub Releases'ta yayımlar. Mac'te kurulu uygulamalar yeni sürümü en geç 12 saat içinde önerir.

## Kullanılan projeler

[Tauri](https://tauri.app) · [PDF.js](https://github.com/mozilla/pdf.js) · [pdf-lib](https://github.com/Hopding/pdf-lib) · [Vite](https://vite.dev)

## Lisans

[MIT](LICENSE) © 2026 Ali Orhun Akkirman
