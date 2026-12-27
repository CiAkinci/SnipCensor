<p align="center"><img src="assets/logo.svg" alt="SnipCensor logosu" width="96"></p>
<h1 align="center">SnipCensor</h1>
<p align="center"><b>Ekran görüntüsü al. Risk alma.</b><br>
SnipCensor, ekran görüntülerindeki API anahtarlarını, parolaları ve kişisel verileri bulur, siz paylaşmadan önce kapatır. Tamamen kendi bilgisayarınızda çalışır.</p>
<p align="center"><a href="README.md">English</a></p>

<p align="center"><img src="docs/media/review-light-tr.png" alt="Türkçe arayüzde sekiz maskeleme önerisi olan inceleme ekranı" width="860"></p>

## Neden

Bir hata kaydına, sohbete ya da sunuma ekran görüntüsü eklersiniz. Köşede bir token, bir müşterinin telefonu ya da iç ağdaki bir sunucu adı kalmıştır.

- **O önerir, siz karar verirsiniz.** Her eşleşme kapatabileceğiniz, boyutlandırabileceğiniz ya da silebileceğiniz bir kutudur. Başka bir yeri kapatmak için sürüklemeniz yeterli.
- **Kendi işini denetler.** Biten görsel ikinci kez taranır. Hâlâ okunabilen bir şey varsa, görsel panoya gitmeden önce size söyler.
- **Maskeler düz renktir.** Pikseller, üst veri içermeyen yeni bir PNG'de ezilir. Geri çevrilebilecek bulanıklık ya da kaldırılabilecek katman yoktur.
- **Çevrimdışı çalışır.** Hesap, sunucu ve telemetri yoktur.

![Solda gizli değerlerin okunduğu bir .env dosyası, sağda aynı dosyanın maskelenmiş hali](docs/media/before-after.png)

## Kurulum

Henüz imzalı bir sürüm yok, kaynaktan derlemeniz gerekiyor. [Rust](https://rustup.rs) 1.95+, Node.js 22+ ve macOS'ta Xcode komut satırı araçları gerekir.

```sh
git clone https://github.com/CiAkinci/SnipCensor.git
cd SnipCensor/apps/desktop
npm ci
npx tauri build
```

Uygulama, depo klasöründeki `target/release/bundle` altına yazılır. Şu an yalnızca Apple silicon macOS üzerinde denendi. Windows ve Linux'ta derleniyor ve otomatik testlerden geçiyor, ama uygulama orada henüz açılıp denenmedi.

## Kullanım

- **Özel yakalama:** <kbd>⌘</kbd><kbd>⇧</kbd><kbd>9</kbd> tuşlarına basıp alanı seçin. Görüntü panoya ya da ekran görüntüsü klasörüne gitmeden SnipCensor'da açılır. Seçim yaparken Control tuşunu basılı tutmayın: macOS o zaman maskesiz görüntüyü panoya koyar.
- **Hazır görsel:** PNG ya da JPEG dosyasını sürükleyin, yapıştırın ya da açın. Özgün dosya değiştirilmez.
- **İzleme:** Siz açana kadar kapalıdır. Seçtiğiniz klasöre yeni görüntü düştüğünde ya da bir görsel kopyaladığınızda haber verir.

Dil, ayarlardan değiştirilebilir. `parola` ve `şifre` alanları, Türkiye telefon numaraları ve TR IBAN'ları tanınır.

## Sınırlar

**SnipCensor riski azaltır, görsele bakmanın yerini tutmaz.** Yüz, imza, QR kod ve barkodları tanımaz. El yazısı, çok küçük yazı ve Latin dışı alfabeler çoğunlukla kaçar. Ayrıntılar İngilizce belgelerde: [algılayıcılar](docs/detectors.md), [doğruluk](docs/accuracy.md), [gizlilik](docs/privacy.md).

## Lisans

[MIT](LICENSE), Cihan AKINCI. Metin tanıma modelleri [ocrs](https://github.com/robertknight/ocrs) projesinden gelir ve CC BY-SA 4.0 lisanslıdır.
