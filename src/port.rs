use sha2::{Digest, Sha256};
use std::io;
use std::path::Path;

use std::fs;
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};
use std::{error::Error};

fn acik_mi(port: u16) -> bool {
    let adres = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    TcpStream::connect_timeout(&adres, Duration::from_millis(200)).is_ok()
}

fn tara(ilk: u16, son: u16) -> Vec<u16> {
    let (gonder, al) = mpsc::channel();
    let is_parcasi = 100;
    thread::scope(|s| {
        for i in 0..is_parcasi {
            let gonder = gonder.clone();
            s.spawn(move || {
                for port in (ilk..=son).skip(i).step_by(is_parcasi) {
                    if acik_mi(port) {
                        gonder.send(port).unwrap();
                    }
                }
            });
        }
    });
    drop(gonder);
    let mut aciklar: Vec<u16> = al.iter().collect();
    aciklar.sort();
    aciklar
}

fn ozet_al(yol: &Path) -> io::Result<String> {
    let mut dosya = fs::File::open(yol)?;
    let mut hasher = Sha256::new();
    io::copy(&mut dosya, &mut hasher)?;
    Ok(hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

pub fn calistir(ilk: u16, son: u16, dosya: Option<&str>) -> Result<(), Box<dyn Error>> {
    if ilk == 0 || ilk > son {
        return Err("Aralık 1-65535 içinde ve ilk <= son olmalı".into());
    }

    let basla = Instant::now();
    let aciklar = tara(ilk, son);
    println!("Tarama süresi: {:.2?}", basla.elapsed());
    for port in &aciklar {
        println!("AÇIK  {port:<6} {}", servis_adi(*port));
    }
    println!("Toplam açık port: {}", aciklar.len());

    if let Some(dosya) = dosya {
        if let Ok(eski) = fs::read_to_string(dosya) {
            let eski: Vec<u16> = eski
                .lines()
                .enumerate()
                .map(|(i, s)| {
                    s.parse()
                        .map_err(|_| format!("Kayıt dosyası bozuk: {}. satır", i + 1))
                })
                .collect::<Result<_, String>>()?;
            for port in aciklar.iter().filter(|p| !eski.contains(p)) {
                println!("YENİ AÇILDI  {port}");
            }
            for port in eski.iter().filter(|p| !aciklar.contains(p)) {
                println!("KAPANDI      {port}");
            }
        } else {
            let metin: String = aciklar.iter().map(|p| format!("{p}\n")).collect();
            fs::write(dosya, metin)?;
            println!("İlk kayıt oluşturuldu: {dosya}");
        }
        println!("Kayıt özeti: {}", ozet_al(Path::new(dosya))?);
    }
    Ok(())
}

fn servis_adi(port: u16) -> &'static str {
    match port {
        22 => "SSH",
        80 => "HTTP",
        443 => "HTTPS",
        3306 => "MySQL",
        5432 => "PostgreSQL",
        21 => "FTP",
        25 => "SMTP",
        6379 => "Redis",
        8000 => "Geliştirme sunucusu",
        _ => "bilinmiyor",
    }
}

#[cfg(test)]
mod testler {
    use super::*;
    use std::net::TcpListener;

    #[test]
    fn dinlenen_port_acik_gorunur() {
        let dinleyici = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = dinleyici.local_addr().unwrap().port();
        assert!(acik_mi(port));
        assert_eq!(tara(port, port), vec![port]);
    }
}
