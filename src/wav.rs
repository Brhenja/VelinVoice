//! WAV PCM mono, 16 bits, 44100 Hz. Lectura y escritura a mano, sin dependencias.

use std::fs;
use std::io;
use std::path::Path;

pub const HZ: u32 = 44100;

fn u16_le(d: &[u8], i: usize) -> u16 {
    u16::from_le_bytes([d[i], d[i + 1]])
}

fn u32_le(d: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([d[i], d[i + 1], d[i + 2], d[i + 3]])
}

pub fn leer(ruta: &Path) -> io::Result<Vec<i16>> {
    let d = fs::read(ruta)?;
    parsear(&d).map_err(|e| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("{}: {}", ruta.display(), e),
        )
    })
}

fn parsear(d: &[u8]) -> Result<Vec<i16>, String> {
    if d.len() < 12 || &d[0..4] != b"RIFF" || &d[8..12] != b"WAVE" {
        return Err("no es un WAV".to_string());
    }
    let mut i = 12;
    let mut fmt_ok = false;
    while i + 8 <= d.len() {
        let id = &d[i..i + 4];
        let tam = u32_le(d, i + 4) as usize;
        let ini = i + 8;
        if id == b"fmt " {
            if ini + 16 > d.len() {
                return Err("chunk fmt incompleto".to_string());
            }
            let tag = u16_le(d, ini);
            let canales = u16_le(d, ini + 2);
            let hz = u32_le(d, ini + 4);
            let bits = u16_le(d, ini + 14);
            if tag != 1 || canales != 1 || bits != 16 || hz != HZ {
                return Err(format!("se esperaba PCM mono de 16 bits a {} Hz", HZ));
            }
            fmt_ok = true;
        } else if id == b"data" {
            if !fmt_ok {
                return Err("chunk data antes del fmt".to_string());
            }
            let fin = (ini + tam).min(d.len());
            return Ok(d[ini..fin]
                .chunks_exact(2)
                .map(|b| i16::from_le_bytes([b[0], b[1]]))
                .collect());
        }
        i = ini + tam + (tam & 1);
    }
    Err("no encontré el chunk data".to_string())
}

pub fn escribir(ruta: &Path, m: &[i16]) -> io::Result<()> {
    let datos = (m.len() * 2) as u32;
    let mut b: Vec<u8> = Vec::with_capacity(44 + m.len() * 2);
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + datos).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes()); // PCM
    b.extend_from_slice(&1u16.to_le_bytes()); // mono
    b.extend_from_slice(&HZ.to_le_bytes());
    b.extend_from_slice(&(HZ * 2).to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&datos.to_le_bytes());
    for s in m {
        b.extend_from_slice(&s.to_le_bytes());
    }
    fs::write(ruta, b)
}
