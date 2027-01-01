<p align="center">
  <img src="src-tauri/icons/icon.svg" width="96" alt="alpdf simgesi">
</p>

<h1 align="center">alpdf</h1>

<p align="center"><a href="README.md">English</a> · <b>Türkçe</b></p>

<p align="center">
  macOS, Linux ve Windows için hızlı, sade ve tamamen yerel PDF okuyucu.<br>
  PDF'lerin, yer imlerin ve vurguların bilgisayarından çıkmaz.
</p>

[alorak/pdf](https://github.com/alorak/pdf) web okuyucusunun masaüstü uygulamasıdır. Kurmadan denemek için: [alorak.github.io/pdf](https://alorak.github.io/pdf/)

<p align="center">
  <img src="docs/images/reader-tr.png" width="860" alt="alpdf'te açık bir PDF: küçük resimler, vurgulanmış bir satır ve arama sonuçları">
</p>

## Özellikler

- Dikey, yatay veya iki sayfa yan yana okuma, belge içinde arama, içindekiler, küçük resimler ve sunum modu
- Yer imleri, metin vurguları, yorumlar ve kaldığın sayfayı hatırlama
- PDF'in vurgu ve yorumlarıyla bir kopyasını kaydetme; her PDF okuyucuda görünür
- Her PDF için ayrı **çalışma alanı**, bunları gruplamak için **çalışma çantaları**
- Farklı PDF'lerden sayfa seçip yeni bir PDF oluşturma
- Koyu tema ve altı dil: Türkçe, İngilizce, Almanca, İspanyolca, Fransızca, İtalyanca
- Parola korumalı PDF'ler, tıklanabilir bağlantılar ve yazdırma
- PDF'leri dosya yöneticisinden **Birlikte Aç** ile açma
- Sistem simgesinden son 5 PDF'ye ve son 5 yer imine ulaşma
- Bütün arşivi tek dosyaya yedekleme ve geri yükleme

<p align="center">
  <img src="docs/images/features-tr.png" width="860" alt="alpdf'ten dört ekran: PDF önizlemeleriyle Kitaplık, iki sayfa yan yana görünüm, yer imleri ve vurgular, koyu temada arama">
</p>

## Kurulum

Paketi [Releases](https://github.com/alorak/alpdf/releases) sayfasından indir.

| Sistem | Paket | Not |
| --- | --- | --- |
| **macOS** 14+, Apple Silicon | `.dmg` | İlk açılış engellenirse **Sistem Ayarları → Gizlilik ve Güvenlik → Yine de Aç** |
| **Linux** x86_64 | `.deb`, `.rpm`, `.AppImage` | `.AppImage` dosyasına önce çalıştırma izni ver: `chmod +x alpdf_*.AppImage`. GNOME'da sistem simgesi için AppIndicator eklentisi gerekir |
| **Windows** x86_64 | `-setup.exe` | Paket imzasız olduğu için SmartScreen uyarı gösterebilir |

Yeni sürüm, onay verirsen kendiliğinden kurulur. Linux'ta deb veya rpm paketinin kurulumu bilgisayarın parolasını ister. Dilediğinde kendin de bakabilirsin: **Yardım → Hakkında → Güncellemeleri denetle**.

## Kullanım

Dosya yöneticisinden ya da **Dosya → PDF Aç** ile açılan PDF kendi çalışma alanına gider, başka bir PDF'nin yerini almaz. Aynı PDF uygulamada zaten kayıtlıysa ikinci kopya oluşmaz, bulunduğu çalışma alanı açılır.

Sürükleyip bırakılan PDF de kendi çalışma alanında açılır. Yan paneldeki yükleme düğmesi ise kendi satırındaki çalışma alanını kullanır.

> [!WARNING]
> O çalışma alanında başka bir PDF varsa uygulama onay ister. Onaylarsan o PDF, yer imleri ve vurgularıyla birlikte silinir.

Linux ve Windows'ta pencereyi kapatınca alpdf kapanır. macOS'te ise Mac uygulamalarında olduğu gibi çalışmaya devam eder; menüden, menü çubuğu simgesinden ya da aşağıdaki kısayolla kapatabilirsin.

| İşlem | macOS | Linux / Windows |
| --- | --- | --- |
| PDF aç | <kbd>⌘O</kbd> | <kbd>Ctrl+O</kbd> |
| Belgede ara | <kbd>⌘F</kbd> | <kbd>Ctrl+F</kbd> |
| Yazdır | <kbd>⌘P</kbd> | <kbd>Ctrl+P</kbd> |
| PDF bilgileri | <kbd>⌘I</kbd> | <kbd>Ctrl+I</kbd> |
| Vurgu ve yorumlarla PDF kaydet | <kbd>⇧⌘S</kbd> | <kbd>Ctrl+Shift+S</kbd> |
| Kitaplık | <kbd>⇧⌘L</kbd> | <kbd>Ctrl+Shift+L</kbd> |
| Sunum modu | <kbd>⇧⌘P</kbd> | <kbd>Ctrl+Shift+P</kbd> |
| Yakınlaştır / uzaklaştır | <kbd>⌘+</kbd> / <kbd>⌘-</kbd> | <kbd>Ctrl++</kbd> / <kbd>Ctrl+-</kbd> |
| Sayfayı / genişliği sığdır | <kbd>⌘0</kbd> / <kbd>⌘1</kbd> | <kbd>Ctrl+0</kbd> / <kbd>Ctrl+1</kbd> |
| Tam ekran | <kbd>⌃⌘F</kbd> | <kbd>F11</kbd> |
| Yeniden yükle | <kbd>⌘R</kbd> | <kbd>Ctrl+R</kbd> |
| Pencereyi kapat | <kbd>⌘W</kbd> | <kbd>Ctrl+W</kbd> |
| Çık | <kbd>⌘Q</kbd> | <kbd>Ctrl+Q</kbd> |

Sayfalar arasında ok tuşları, <kbd>Page Up</kbd> / <kbd>Page Down</kbd>, <kbd>Home</kbd> ve <kbd>End</kbd> ile gezilir. Dil ve tema sol üstteki menüden seçilir; dil başlangıçta sistemi izler, desteklenmiyorsa İngilizcedir.

### Web sürümünden geçiş

İki arşiv ayrıdır ve eşitlenmez. Web'de **Kitaplık → Tümünü yedekle**, uygulamada **Kitaplık → Yedeği geri yükle** ile taşıyabilirsin. Geri yükleme birleştirme yapmaz, uygulamadaki bütün kayıtların yerine geçer.

## Veriler ve gizlilik

- Dosya yöneticisinden ya da **Dosya → PDF Aç** ile açtığın PDF yerinde kalır: uygulama yalnızca yerini saklar ve oradan okur. Dosya değişirse yeni hâlini açar; taşır ya da adını değiştirirsen **Yerini göster** ile yeniden bulunur. Pencereye bıraktığın ya da yükleme düğmesiyle eklediğin PDF ise kopya olarak saklanır.
- PDF'lerin hiçbir yere gönderilmez. Uygulamanın kendi yaptığı tek ağ isteği, GitHub'dan en yeni sürüm numarasını okumaktır.
- PDF parolaları kaydedilmez. Yedek dosyası ise **şifrelenmez**, güvenli bir yerde sakla.
- Arşiv klasörü silinirse kayıtlar da silinir. Uygulamayı kaldırmadan önce yedek al.

| Sistem | Arşiv klasörü |
| --- | --- |
| macOS | `~/Library/WebKit/com.alorak.alpdf` |
| Linux | `~/.local/share/com.alorak.alpdf` |
| Windows | `%LOCALAPPDATA%\com.alorak.alpdf` |

## Sınırlar

- OCR yoktur, PDF'nin içeriği düzenlenemez. Vurgular ve yorumlar PDF'e yalnızca **Dosya → Notlarla PDF Kaydet** ile kaydettiğin kopyada yazılır; açtığın dosya değişmez.
- Parola korumalı PDF'lerin sayfaları yeni bir PDF'ye aktarılamaz.
- En fazla 20 çanta; çanta başına 20 çalışma alanı; çalışma alanı başına yer imleri, vurgular ve yorumlar toplam 100, başka PDF'lerden 100 sayfa. Çanta dolunca açtığın PDF yeri olan sonraki çantaya ya da yeni bir çantaya gider.

## Geliştirme

Node.js 22+, kararlı Rust sürümü ve [Tauri'nin sistem gereksinimleri](https://v2.tauri.app/start/prerequisites/) gerekir.

```bash
git clone https://github.com/alorak/alpdf
cd alpdf
npm run setup    # web alt modülünü ve bağımlılıkları kurar
npm run dev      # uygulamayı geliştirme modunda açar
npm run build    # çalıştığı sistemin paketlerini üretir
```

Testler, kod yapısı, paket üretme ve sürüm yayımlama: [docs/gelistirme.md](docs/gelistirme.md)

## Lisans

[MIT](LICENSE) © 2026 Ali Orhun Akkirman. [Tauri](https://tauri.app), [PDF.js](https://github.com/mozilla/pdf.js) ve [pdf-lib](https://github.com/Hopding/pdf-lib) ile geliştirildi.
