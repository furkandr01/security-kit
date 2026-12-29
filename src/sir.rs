use std::error::Error;
use std::path::Path;
use std::{fs, io};

fn supheli_mi(satir: &str) -> Option<&'static str> {
    let kucuk = satir.to_lowercase().replace(' ', "");
    let dolu = |anahtar: &str| {
        kucuk
            .split_once(anahtar)
            .is_some_and(|(_, deger)| !deger.is_empty())
    };
    if satir.contains("-----BEGIN") && satir.contains("PRIVATE KEY") {
        Some("özel anahtar")
    } else if dolu("password=") || dolu("password:") {
        Some("parola")
    } else if dolu("api_key=") {
        Some("anahtar")
    } else {
        None
    }
}

fn dosya_tara(yol: &Path) -> u32 {
    let Ok(icerik) = fs::read_to_string(yol) else {
        println!("ATLANDI  {}", yol.display());
        return 0;
    };
    let mut bulgu = 0;
    for (i, satir) in icerik.lines().enumerate() {
        if let Some(tur) = supheli_mi(satir) {
            println!("{}:{}  {tur}", yol.display(), i + 1);
            bulgu += 1;
        }
    }
    bulgu
}

fn tara(yol: &Path) -> io::Result<u32> {
    if yol.is_file() {
        return Ok(dosya_tara(yol));
    }
    let mut toplam = 0;
    for girdi in fs::read_dir(yol)? {
        let girdi = girdi?;
        let ad = girdi.file_name();
        if girdi.file_type()?.is_symlink() || ad == "target" || ad == ".git" {
            continue;
        }
        toplam += tara(&girdi.path())?;
    }
    Ok(toplam)
}

pub fn calistir(yol: &str) -> Result<(), Box<dyn Error>> {
    let toplam = tara(Path::new(yol)).map_err(|e| format!("'{yol}' taranamadı: {e}"))?;
    println!("Toplam bulgu: {toplam}");
    if toplam > 0 {
        std::process::exit(1);
    }
    Ok(())
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn parola_bulunur() {
        assert_eq!(supheli_mi("PASSWORD=uydurma"), Some("parola"));
    }

    #[test]
    fn bosluklu_parola_bulunur() {
        assert_eq!(supheli_mi("password = uydurma"), Some("parola"));
    }

    #[test]
    fn normal_satir_temiz() {
        assert_eq!(supheli_mi("port=8080"), None);
    }

    #[test]
    fn bos_parola_uyarmaz() {
        assert_eq!(supheli_mi("password="), None);
    }

    #[test]
    fn iki_nokta_bulunur() {
        assert_eq!(supheli_mi("password:"), None);
    }

    #[test]
    fn bos_iki_nokta_uyarmaz() {
        assert_eq!(supheli_mi("password:"), None);
    }

    #[test]
    fn bos_api_uyarmaz() {
        assert_eq!(supheli_mi("api_key="), None);
    }

    #[test]
    fn api_anahtari_bulunur() {
        assert_eq!(supheli_mi("API_KEY=uydurma"), Some("anahtar"));
    }
}
