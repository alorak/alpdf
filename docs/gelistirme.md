# Geliştirme ve yayımlama

## Komutlar

| Komut | İşlem |
| --- | --- |
| `npm run build` | Çalıştığı sistemin paketlerini üretir (`src-tauri/target/release/bundle/`) |
| `npm run web:build` | Yalnızca arayüzü `dist/` klasörüne derler |
| `npm test --prefix web` | Arayüzün birim testleri |
| `npm test` | Menü kısayollarının testleri |
| `mkdir -p dist && cargo test --manifest-path src-tauri/Cargo.toml` | Rust testleri |
| `bash scripts/smoke-linux.sh` | Kurulu Linux paketini sanal ekranda, ayrı bir arşivle dener |
| `bash scripts/smoke-macos.sh` | `--target aarch64-apple-darwin` ile üretilen paketi gerçek Mac'te dener |
| `scripts/smoke-windows.ps1`, `scripts/update-macos.sh` | Windows kurulumunu ve macOS güncellemesini dener; CI içindir |

> [!CAUTION]
> `smoke-macos.sh` kurulu alpdf ile aynı arşivi kullanır ve Mac'teki WebKit sayfa süreçlerini sonlandırır. Kendi Mac'inde çalıştırmadan önce yedek al ve Safari'deki işlerini kaydet. `update-macos.sh` kurulu uygulamayı ve arşivi siler, yalnızca CI'da çalışır.

## Yapı

| Yer | Görev |
| --- | --- |
| `web/` | alorak/pdf alt modülü. Arayüz değişiklikleri orada yapılır, kod buraya kopyalanmaz. |
| `src/platform.js` | Arayüz ile Rust arasındaki köprü. `vite.config.js` derlemede web sürümünün aynı adlı modülünün yerine bunu koyar. |
| `src/wording.js` | Web sayfasında tarayıcıya göre yazılmış cümlelerin uygulamadaki hâli. Cümle web'de değişirse `npm test` ve derleme hata verir. |
| `src/shortcuts.js` | Windows'ta sayfa odaktayken menü kısayollarını tanır. Kısayolu değiştirirken `menu.rs` ile birlikte güncelle. |
| `src/about.js` | Yardım → Hakkında penceresi ve altı dildeki metni |
| `src-tauri/src/desktop.rs` | Masaüstü uygulamasının başlangıcı: pencere, çıkış ve sayfa süreci kapandığında toparlanma |
| `src-tauri/src/android.rs` | Android uygulamasının başlangıcı; başka uygulamalardan dosya açma, kaydetme ve yazdırma |
| `src-tauri/android/` | Yalnızca Kotlin'den ulaşılabilenler: yazdırma ekranı, sistem çubukları, dosya adı. Android'in Drive yedeğini de kapatır. |
| `src-tauri/src/files.rs` | Dosya açma ve kaydetme |
| `src-tauri/src/menu.rs`, `tray.rs` | Uygulama menüsü ve sistem simgesi |
| `src-tauri/src/language.rs` | Menü, bildirim ve hata metinlerinin altı dildeki karşılıkları. Dili arayüz belirler. |
| `src-tauri/src/links.rs` | PDF'deki web adreslerini tarayıcıda açma |
| `src-tauri/src/print.rs` | Sistemin yazdırma penceresi: macOS'te PDFKit, Linux'ta GTK ve Poppler. Windows'ta `src/platform.js` PDF'i web görünümünün PDF motoruyla yazdırır. |
| `src-tauri/src/updates.rs` | Uygulama içi güncelleme. Sürüm, kendi sistemini listelemiyorsa yalnızca indirme sayfasını önerir. |
| `src-tauri/icons/` | Uygulama simgesi. `icon.svg` asıl çizim, `icon-small.svg` 64 piksele kadar kullanılan yazısız sürüm. Değişiklikten sonra `node scripts/icons.mjs` çalıştır; `tauri icon` tek başına küçük boyutları bozar. |

- Arayüz diskten kendi seçtiği bir yolu okuyamaz; yalnızca kullanıcının açtığı dosyaya verilen kimliği kullanır.
- Kayıtlar önce geçici klasörde tamamlanır; böylece yarım kalan yedek eskisini bozmaz.

> [!IMPORTANT]
> `src-tauri/tauri.conf.json` içindeki `com.alorak.alpdf` kimliğini değiştirme. Değişirse kullanıcıların mevcut arşivi uygulamada görünmez.

## Arayüzü güncelleme

```bash
git submodule update --remote web
npm ci --prefix web
npm test --prefix web && npm run web:build
git add web
```

## Paket üretme

Commit ve PR'larda otomatik derleme veya test çalışmaz. Paket gerektiğinde GitHub'da **Actions → Desktop app → Run workflow** ile başlat; bitince **Artifacts** bölümünden indir.

- **Varsayılan:** yalnızca `.dmg` üretir, testleri atlar.
- **`only_dmg` seçimi kaldırılırsa:** macOS, Linux ve Windows paketlerini üretir ve üçünü de dener. Büyük değişikliklerden önce bunu çalıştır.

Apple Silicon makineleri doluysa `macos-15-intel` seç; üretilen paket yine Apple Silicon içindir. Bu paketler kullanıcılara güncelleme olarak gitmez.

## Android deneme paketi

**Actions → Desktop app → Run workflow** içinde dalı seç, **Yalnızca Android deneme paketi** kutusunu işaretle. Bitince `alpdf-android` dosyasındaki `alpdf-deneme.apk` telefona kurulur (Android 7 ve üstü, 64 bit).

- Uygulama "alpdf Deneme" adıyla kurulur ve yayımlanmaz. Kimliği farklı olduğu için ileride Google Play'den kurulacak alpdf ile çakışmaz.
- Her paket geçici bir anahtarla imzalanır. Yenisini kurmadan önce eskisini kaldırmak gerekir, bu arşivi de siler; önce yedek al.
- Paket USB hata ayıklaması açık bir telefonda `chrome://inspect` ile incelenebilir.
- `src-tauri/gen/` her derlemede yeniden üretilir, repoya eklenmez. Paketi `scripts/android.sh` hazırlar.

## Google Play paketi

**Actions → Desktop app → Run workflow** içinde **Yalnızca Google Play paketi (.aab) üret** kutusunu işaretle. `alpdf-play` dosyasındaki `alpdf-play.aab` Play Console'a yüklenir; `alpdf-play-test.apk` aynı uygulamanın telefonda denenecek hâlidir.

Play yalnızca imzalı paketi kabul eder. Yükleme anahtarını bir kez kendi bilgisayarında oluştur:

```bash
bash scripts/android-upload-key.sh
```

- Anahtar `~/.tauri/alpdf-play-upload.jks` dosyasına ve GitHub secret'larına yazılır. Dosyayı ve parolayı yedekle, repoya ekleme.
- Sürüm kodu Actions çalışma numarasından gelir, bu yüzden her yüklemede büyür.
- Mağaza metinleri ve görselleri `store/` klasöründedir; gizlilik metni `PRIVACY.md`.

## Güncelleme anahtarı (bir kez)

Güncellemeler imzalıdır. Anahtar tanımlanana kadar uygulama güncelleme menüsü olmadan derlenir.

```bash
npm run tauri signer generate -- -w ~/.tauri/alpdf.key
gh variable set ALPDF_UPDATER_PUBKEY < ~/.tauri/alpdf.key.pub
gh secret set TAURI_SIGNING_PRIVATE_KEY < ~/.tauri/alpdf.key
gh secret set TAURI_SIGNING_PRIVATE_KEY_PASSWORD
```

> [!IMPORTANT]
> `~/.tauri/alpdf.key` dosyasını ve parolasını yedekle, repoya ekleme. Kaybolursa kurulu uygulamalara bir daha güncelleme gönderilemez.

## Sürüm yayımlama

1. Sürümü `package.json`, `package-lock.json`, `src-tauri/Cargo.toml` ve `src-tauri/Cargo.lock` dosyalarında güncelle.
2. Değişiklik `main` dalına girince etiketi gönder:

```bash
git tag v0.4.0
git push origin v0.4.0
```

CI uygulamayı macOS, Linux ve Windows'ta deneyip paketleri ve üç sistem için imzalı güncellemeleri GitHub Releases'ta yayımlar. Açık olan uygulamalar yeni sürümü en geç 12 saat içinde önerir.
