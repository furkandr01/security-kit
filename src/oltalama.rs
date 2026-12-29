use std::error::Error;
use url::{Host, Url};

const GUVENILIR: [(&str, &str); 2] = [("github", "github.com"), ("google", "google.com")];

fn taklit_mi(ad: &str) -> bool {
    GUVENILIR.iter().any(|(marka, alan)| {
        let gercek = ad == *alan || ad.ends_with(&format!(".{alan}"));
        ad.contains(marka) && !gercek
    })
}

fn incele(adres: &str) -> Result<Vec<&'static str>, url::ParseError> {
    let url = Url::parse(adres)?;
    let mut uyarilar = Vec::new();

    if url.scheme() == "http" {
        uyarilar.push("Bağlantı şifresiz (http)");
    }
    if !url.username().is_empty() {
        uyarilar.push("Adreste @ var: gerçek site @ işaretinden sonrası");
    }
    match url.host() {
        Some(Host::Ipv4(_) | Host::Ipv6(_)) => uyarilar.push("Alan adı yerine IP adresi"),
        Some(Host::Domain(ad)) => {
            if taklit_mi(ad) {
                uyarilar.push("Marka adı geçiyor ama gerçek alan adı değil");
            }
            if ad.split('.').any(|parca| parca.starts_with("xn--")) {
                uyarilar.push("Latin dışı veya benzer görünen karakter (punycode)");
            }
            if ad.split('.').count() > 4 {
                uyarilar.push("Çok fazla alt alan adı");
            }
        }
        None => {}
    }
    Ok(uyarilar)
}

pub fn calistir(adres: &str) -> Result<(), Box<dyn Error>> {
    let uyarilar = incele(adres).map_err(|e| format!("Adres okunamadı: {e}"))?;
    for uyari in &uyarilar {
        println!("UYARI  {uyari}");
    }
    println!("Toplam uyarı: {}", uyarilar.len());
    Ok(())
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn temiz_adres_uyarmaz() {
        assert!(incele("https://example.com/giris").unwrap().is_empty());
    }

    #[test]
    fn at_isareti_bulunur() {
        assert_eq!(incele("https://banka.example@kotu.test/").unwrap().len(), 1);
    }

    #[test]
    fn gercek_alt_alan_uyarmaz() {
        assert!(!taklit_mi("docs.github.com"));
    }

    #[test]
    fn taklit_bulunur() {
        assert!(taklit_mi("github-giris.example"));
    }

    #[test]
    fn benzer_son_ek_bulunur() {
        assert!(taklit_mi("sahtegithub.com"));
    }
}
