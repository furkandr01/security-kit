# guvenlik-kit

Rust öğrenirken yazdığım küçük güvenlik araçları. Dört araç tek programda toplandı.

> Bu bir öğrenme projesidir, profesyonel güvenlik araçlarının yerini tutmaz.

## Kurulum

Rust kurulu olmalıdır: https://rustup.rs

```
git clone https://github.com/furkandr01/guvenlik-kit.git
cd guvenlik-kit
cargo build --release
```

## Kullanım

```
cargo run -- --help
```

### sir: sızmış parola ve anahtar arama

```
cargo run -- sir <dosya veya klasör>
```

`password=`, `password:`, `api_key=` ve özel anahtar başlıklarını arar. Bulunan değeri ekrana yazmaz. `target` ve `.git` klasörlerini atlar. Bulgu varsa çıkış kodu `1` olur.

### log: parola tahmin saldırısı arama

```
cargo run -- log <dosya> [eşik]
```

OpenSSH loglarını okur. Bir IP'den 1 dakika içinde eşik kadar (varsayılan 3) başarısız deneme geldiyse listeler ve sonrasında başarılı giriş olduysa işaretler. En çok denenen kullanıcı adlarını da gösterir. Logda yıl bilgisi olmadığı için 2026 varsayılır.

### port: açık portları bulma

```
cargo run -- port <ilk> <son> [kayıt-dosyası]
```

Yalnızca `127.0.0.1` adresini, yani kendi bilgisayarınızı tarar. Kayıt dosyası verilirse ilk çalıştırmada oluşturulur, sonrakilerde yeni açılan ve kapanan portlar gösterilir.

### butunluk: dosya değişikliklerini izleme

```
cargo run -- butunluk kaydet <klasör> <kayıt-dosyası> [hariç...]
cargo run -- butunluk kontrol <klasör> <kayıt-dosyası> [hariç...]
```

Dosyaların SHA-256 özetlerini kaydeder, sonra yeni, değişen ve silinen dosyaları gösterir. Kayıt dosyasını taranan klasörün dışında tutun ve ekrana yazılan kayıt özetini ayrı bir yerde saklayın.

## Geliştirme

```
cargo fmt
cargo clippy --all-targets
cargo test
```
