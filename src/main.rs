mod butunluk;
mod log;
mod oltalama;
mod port;
mod sir;
use clap::{Parser, Subcommand};
use std::error::Error;

/// Küçük güvenlik araçları
#[derive(Parser)]
struct Arayuz {
    #[command(subcommand)]
    komut: Komut,
}

#[derive(Subcommand)]
enum Komut {
    Oltalama {
        adres: String,
    },
    /// Dosyalarda sızmış parola ve anahtar arar
    Sir {
        yol: String,
    },
    /// Logda parola tahmin saldırısı arar
    Log {
        /// İncelenecek SSH log dosyası
        dosya: String,
        /// Bir IP'nin listelenmesi için 1 dakika içinde gereken başarısız deneme sayısı
        #[arg(default_value_t = 3)]
        esik: u32,
    },
    /// Kendi bilgisayarınızdaki açık portları bulur
    Port {
        ilk: u16,
        son: u16,
        kayit: Option<String>,
    },
    /// Dosya değişikliklerini izler
    Butunluk {
        #[arg(value_parser = ["kaydet", "kontrol"])]
        islem: String,
        klasor: String,
        kayit: String,
        haric: Vec<String>,
    },
}

fn main() -> Result<(), Box<dyn Error>> {
    match Arayuz::parse().komut {
        Komut::Sir { yol } => sir::calistir(&yol),
        Komut::Log { dosya, esik } => log::calistir(&dosya, esik),
        Komut::Port { ilk, son, kayit } => port::calistir(ilk, son, kayit.as_deref()),
        Komut::Oltalama { adres } => oltalama::calistir(&adres),
        Komut::Butunluk {
            islem,
            klasor,
            kayit,
            haric,
        } => {
            let haric: Vec<&str> = haric.iter().map(String::as_str).collect();
            butunluk::calistir(&islem, &klasor, &kayit, &haric)
        }
    }
}
