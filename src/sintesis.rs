//! Síntesis concatenativa: une los WAV del banco con un crossfade corto.

use std::collections::HashMap;
use std::path::Path;

use crate::silabas::Pieza;
use crate::wav::{self, HZ};

const SOLAPE_MS: usize = 12;

fn cargar(banco: &Path, id: &str) -> Option<Vec<i16>> {
    let ruta = banco.join(format!("{}.wav", id));
    if !ruta.exists() {
        return None;
    }
    match wav::leer(&ruta) {
        Ok(m) => Some(m),
        Err(e) => {
            eprintln!("aviso: {}", e);
            None
        }
    }
}

fn unir(out: &mut Vec<f32>, m: &[i16], solape: usize, solapar: bool) {
    let n = if solapar {
        solape.min(out.len()).min(m.len() / 2)
    } else {
        0
    };
    let ini = out.len() - n;
    for k in 0..n {
        let t = (k as f32 + 0.5) / n as f32;
        out[ini + k] = out[ini + k] * (1.0 - t) + m[k] as f32 * t;
    }
    out.extend(m[n..].iter().map(|&x| x as f32));
}

/// Devuelve el audio y la lista de unidades que faltan en el banco.
pub fn sintetizar(piezas: &[Pieza], banco: &Path) -> (Vec<i16>, Vec<String>) {
    let mut cache: HashMap<String, Option<Vec<i16>>> = HashMap::new();
    let mut faltan: Vec<String> = Vec::new();
    let mut out: Vec<f32> = Vec::new();
    let solape = (HZ as usize) * SOLAPE_MS / 1000;
    let mut solapar = false; // después de una pausa se pega sin solapar

    for p in piezas {
        match p {
            Pieza::Pausa(ms) => {
                let n = (HZ as usize) * (*ms as usize) / 1000;
                out.extend(std::iter::repeat(0.0f32).take(n));
                solapar = false;
            }
            Pieza::Unidad(id) => {
                if !cache.contains_key(id) {
                    cache.insert(id.clone(), cargar(banco, id));
                }
                match cache.get(id) {
                    Some(Some(m)) => {
                        unir(&mut out, m, solape, solapar);
                        solapar = true;
                    }
                    _ => {
                        if !faltan.contains(id) {
                            faltan.push(id.clone());
                        }
                    }
                }
            }
        }
    }

    // Se normaliza el volumen final.
    let pico = out.iter().fold(0.0f32, |a, &x| a.max(x.abs()));
    let g = if pico > 0.0 { 29000.0 / pico } else { 1.0 };
    let m: Vec<i16> = out
        .iter()
        .map(|&x| (x * g).round().clamp(-32768.0, 32767.0) as i16)
        .collect();
    (m, faltan)
}
