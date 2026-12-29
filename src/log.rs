use chrono::NaiveDateTime;
use std::collections::{HashMap, VecDeque};
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::net::IpAddr;

#[derive(Debug, PartialEq)]
struct Giris {
    basarili: bool,
    ip: IpAddr,
    kullanici: String,
    zaman: NaiveDateTime,
}

fn tekrar_sayisi(satir: &str) -> u32 {
    match satir.split_once("message repeated ") {
        Some((_, kalan)) => kalan
            .split_whitespace()
            .next()
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(1),
        None => 1, // normal satır kaç deneme?
    }
}

fn ayristir(satir: &str) -> Option<Giris> {
    let (bas, son) = satir.rsplit_once(" from ")?;
    let basarili = if bas.contains("Accepted password for ") {
        true
    } else if bas.contains("Failed password for ") {
        false
    } else {
        return None;
    };
    let kullanici = bas.split_whitespace().last()?.to_string();
    let ip = son.split_whitespace().next()?.parse().ok()?;
    // Logda yıl yok, 2026 varsayıyoruz
    let tarih = format!("2026 {}", satir.get(..15)?);
    let zaman = NaiveDateTime::parse_from_str(&tarih, "%Y %b %d %H:%M:%S").ok()?;
    Some(Giris {
        basarili,
        ip,
        kullanici,
        zaman,
    })
}

#[derive(Default)]
struct Ozet {
    hata: u32,
    hatadan_sonra_giris: bool,
    son_denemeler: VecDeque<NaiveDateTime>,
}

pub fn calistir(yol: &str, esik: u32) -> Result<(), Box<dyn Error>> {
    let dosya = File::open(yol)?;
    let mut ipler: HashMap<IpAddr, Ozet> = HashMap::new();
    let mut bozuk = 0;
    let mut kullanicilar: HashMap<String, u32> = HashMap::new();

    for satir in BufReader::new(dosya).lines() {
        let satir = satir?;
        match ayristir(&satir) {
            Some(giris) => {
                let ozet = ipler.entry(giris.ip).or_default();
                if !giris.basarili {
                    for _ in 0..tekrar_sayisi(&satir) {
                        ozet.son_denemeler.push_back(giris.zaman);
                        while (giris.zaman - ozet.son_denemeler[0]).num_seconds() > 60 {
                            ozet.son_denemeler.pop_front();
                        }
                        ozet.hata = ozet.hata.max(ozet.son_denemeler.len() as u32);
                        *kullanicilar.entry(giris.kullanici.clone()).or_default() += 1;
                    }
                } else if ozet.hata >= esik {
                    ozet.hatadan_sonra_giris = true;
                }
            }
            None => bozuk += 1,
        }
    }
    let mut supheli: Vec<_> = ipler.iter().filter(|(_, o)| o.hata >= esik).collect();
    supheli.sort_by(|a, b| b.1.hata.cmp(&a.1.hata).then(a.0.cmp(b.0)));
    for (ip, o) in supheli {
        let uyari = if o.hatadan_sonra_giris {
            "  <-- SONRA GİRİŞ YAPTI"
        } else {
            ""
        };
        println!("{ip:<16} 1 dk içinde en çok {} başarısız{uyari}", o.hata);
    }
    println!("Atlanan satır: {bozuk}");
    let mut sirali: Vec<_> = kullanicilar.iter().collect();
    sirali.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    println!("En çok denenen kullanıcılar:");
    for (ad, sayi) in sirali.iter().take(3) {
        println!("{ad:<16} {sayi}");
    }
    Ok(())
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn gecerli_satir_okunur() {
        let g = ayristir("Dec 10 11:04:45 LabSZ sshd[25539]: Failed password for invalid user user from 103.99.0.122 port 52683 ssh2").unwrap();
        assert!(!g.basarili);
        assert_eq!(g.ip.to_string(), "103.99.0.122");
    }

    #[test]
    fn bozuk_satir_reddedilir() {
        assert_eq!(ayristir("bu satir bozuk"), None);
    }

    #[test]
    fn gecersiz_ip_reddedilir() {
        let satir = "Dec 10 11:04:45 LabSZ sshd[1]: Failed password for root from abc port 22 ssh2";
        assert_eq!(ayristir(satir), None);
    }

    #[test]
    fn normal_satir_bir_sayilir() {
        let satir = "Failed password for root from 192.0.2.1 port 22 ssh2";
        assert_eq!(tekrar_sayisi(satir), 1);
    }

    #[test]
    fn tekrarlanan_satir_bes_sayilir() {
        let satir =
            "message repeated 5 times: [ Failed password for root from 192.0.2.1 port 22 ssh2]";
        assert_eq!(tekrar_sayisi(satir), 5);
    }
}
