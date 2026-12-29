use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::error::Error;
use std::path::Path;
use std::{fs, io};

// Dosya yolu -> SHA-256 özeti
type Kayit = BTreeMap<String, String>;

fn ozet_al(yol: &Path) -> io::Result<String> {
    let mut dosya = fs::File::open(yol)?;
    let mut hasher = Sha256::new();
    io::copy(&mut dosya, &mut hasher)?; // büyük dosyaları parça parça okur
    Ok(hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

// Klasörü alt klasörleriyle birlikte dolaşır (sembolik bağlantıları atlar)
fn tara(klasor: &Path, kayit: &mut Kayit, haric: &[&str]) -> io::Result<()> {
    for girdi in fs::read_dir(klasor)? {
        let girdi = girdi?;
        let ad = girdi.file_name().to_string_lossy().into_owned();
        if haric.iter().any(|h| ad.ends_with(h)) {
            continue;
        }
        let tur = girdi.file_type()?;
        let yol = girdi.path();
        if tur.is_dir() {
            tara(&yol, kayit, haric)?;
        } else if tur.is_file() {
            kayit.insert(yol.display().to_string(), ozet_al(&yol)?);
        }
    }
    Ok(())
}

pub fn calistir(
    komut: &str,
    klasor: &str,
    dosya: &str,
    haric: &[&str],
) -> Result<(), Box<dyn Error>> {
    let mut simdi = Kayit::new();
    tara(Path::new(klasor), &mut simdi, haric)
        .map_err(|e| format!("'{klasor}' klasörü taranamadı: {e}"))?;

    match komut {
        "kaydet" => {
            let metin: String = simdi.iter().map(|(y, o)| format!("{o}\t{y}\n")).collect();
            fs::write(dosya, metin)
                .map_err(|e| format!("'{dosya}' kayıt dosyası yazılamadı: {e}"))?;
            println!("{} dosya kaydedildi.", simdi.len());
            println!("Kayıt özeti: {}", ozet_al(Path::new(dosya))?);
        }
        "kontrol" => {
            let eski: Kayit = fs::read_to_string(dosya)
                .map_err(|e| format!("'{dosya}' kayıt dosyası okunamadı: {e}"))?
                .lines()
                .enumerate()
                .map(|(i, satir)| match satir.split_once('\t') {
                    Some((o, y)) if o.len() == 64 => Ok((y.to_string(), o.to_string())),
                    _ => Err(format!("Kayıt dosyası bozuk: {}. satır", i + 1)),
                })
                .collect::<Result<_, String>>()?;
            println!("Kayıt özeti: {}", ozet_al(Path::new(dosya))?);
            let mut fark = 0;
            for (yol, ozet) in &simdi {
                match eski.get(yol) {
                    None => println!("YENİ      {yol}"),
                    Some(e) if e != ozet => println!("DEĞİŞTİ   {yol}"),
                    _ => continue,
                }
                fark += 1;
            }
            for yol in eski.keys().filter(|y| !simdi.contains_key(*y)) {
                println!("SİLİNDİ   {yol}");
                fark += 1;
            }
            println!("Toplam fark: {fark}");
        }
        _ => return Err("Komut 'kaydet' veya 'kontrol' olmalı".into()),
    }
    Ok(())
}
