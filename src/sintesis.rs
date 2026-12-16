//! Síntesis concatenativa: parejas el volumen de las unidades, las unís con un
//! crossfade corto y le das más fuerza y duración a la sílaba tónica.

use std::collections::HashMap;
use std::path::Path;

use crate::silabas::Pieza;
use crate::wav::{self, HZ};

// Ajustes. Se pueden tocar y recompilar.
const SOLAPE_MS: usize = 12; // crossfade entre unidades
const FADE_MS: usize = 6; // entrada y salida de cada tramo de voz
const OBJETIVO_RMS: f32 = 2500.0; // volumen al que se parejan las unidades con vocal
const ACENTO_GANANCIA: f32 = 1.35; // más volumen en la sílaba tónica (1.0 = nada)
const ACENTO_ALARGUE: f32 = 0.25; // +25% de duración en la tónica (0.0 = nada)

fn pasaaltos(m: &mut [f32]) {
    // Filtro de un polo, corta por debajo de ~80 Hz (ruido grave, soplidos).
    const A: f32 = 0.9887;
    let (mut x1, mut y1) = (0.0f32, 0.0f32);
    for x in m.iter_mut() {
        let y = A * (y1 + *x - x1);
        x1 = *x;
        y1 = y;
        *x = y;
    }
}

fn normalizar(m: &mut [f32], objetivo: f32) {
    let n = m.len().max(1) as f32;
    let rms = (m.iter().map(|x| x * x).sum::<f32>() / n).sqrt();
    let pico = m.iter().fold(0.0f32, |a, &x| a.max(x.abs()));
    if rms < 1.0 || pico < 1.0 {
        return;
    }
    let g = (objetivo / rms).min(30000.0 / pico);
    for x in m.iter_mut() {
        *x *= g;
    }
}

fn cargar(banco: &Path, id: &str) -> Option<Vec<f32>> {
    let ruta = banco.join(format!("{}.wav", id));
    if !ruta.exists() {
        return None;
    }
    match wav::leer(&ruta) {
        Ok(m) => {
            let mut m: Vec<f32> = m.iter().map(|&x| x as f32).collect();
            pasaaltos(&mut m);
            // Las consonantes sueltas son naturalmente más flojas que una sílaba.
            let tiene_vocal = id.chars().any(|c| matches!(c, 'a' | 'e' | 'i' | 'o' | 'u'));
            let objetivo = if tiene_vocal { OBJETIVO_RMS } else { OBJETIVO_RMS * 0.5 };
            normalizar(&mut m, objetivo);
            Some(m)
        }
        Err(e) => {
            eprintln!("aviso: {}", e);
            None
        }
    }
}

/// Período (en muestras) de la parte estable que empieza en `c`, por autocorrelación.
fn periodo(x: &[f32], c: usize) -> Option<usize> {
    const W: usize = 1024;
    const LMIN: usize = 100; // ~440 Hz
    const LMAX: usize = 600; // ~73 Hz
    if c + W + LMAX > x.len() {
        return None;
    }
    let a = &x[c..c + W];
    let ea: f32 = a.iter().map(|v| v * v).sum();
    if ea < 1.0 {
        return None;
    }
    let mut r = vec![0.0f32; LMAX + 1];
    let mut mejor = 0.0f32;
    for lag in LMIN..=LMAX {
        let b = &x[c + lag..c + lag + W];
        let num: f32 = a.iter().zip(b).map(|(p, q)| p * q).sum();
        let eb: f32 = b.iter().map(|v| v * v).sum();
        let d = (ea * eb).sqrt();
        r[lag] = if d > 0.0 { num / d } else { 0.0 };
        if r[lag] > mejor {
            mejor = r[lag];
        }
    }
    if mejor < 0.5 {
        return None; // sonido sin período claro (sordo): no se estira
    }
    let mut lag = LMIN;
    while r[lag] < 0.9 * mejor {
        lag += 1;
    }
    while lag < LMAX && r[lag + 1] > r[lag] {
        lag += 1;
    }
    Some(lag)
}

/// Alarga repitiendo períodos completos de la parte estable de la vocal.
fn alargar(m: &[f32], extra: f32) -> Vec<f32> {
    let c = m.len() * 11 / 20;
    let t = match periodo(m, c) {
        Some(t) => t,
        None => return m.to_vec(),
    };
    let reps = ((m.len() as f32 * extra) / t as f32).round() as usize;
    if reps == 0 || c + t > m.len() {
        return m.to_vec();
    }
    let mut out = Vec::with_capacity(m.len() + reps * t);
    out.extend_from_slice(&m[..c]);
    for _ in 0..reps {
        out.extend_from_slice(&m[c..c + t]);
    }
    out.extend_from_slice(&m[c..]);
    out
}

fn acentuar(m: &[f32]) -> Vec<f32> {
    let mut v = if ACENTO_ALARGUE > 0.0 {
        alargar(m, ACENTO_ALARGUE)
    } else {
        m.to_vec()
    };
    for x in v.iter_mut() {
        *x *= ACENTO_GANANCIA;
    }
    v
}

fn unir(out: &mut Vec<f32>, m: &[f32], solape: usize, solapar: bool) {
    let n = if solapar {
        solape.min(out.len()).min(m.len() / 2)
    } else {
        0
    };
    let ini = out.len() - n;
    for k in 0..n {
        let t = (k as f32 + 0.5) / n as f32;
        out[ini + k] = out[ini + k] * (1.0 - t) + m[k] * t;
    }
    out.extend_from_slice(&m[n..]);
}

fn fundir_entrada(s: &mut [f32], fade: usize) {
    let n = fade.min(s.len());
    for k in 0..n {
        s[k] *= k as f32 / n as f32;
    }
}

fn fundir_salida(out: &mut [f32], fade: usize) {
    let l = out.len();
    let n = fade.min(l);
    for k in 0..n {
        out[l - n + k] *= (n - 1 - k) as f32 / n as f32;
    }
}

/// Devuelve el audio y la lista de unidades que faltan en el banco.
pub fn sintetizar(piezas: &[Pieza], banco: &Path) -> (Vec<i16>, Vec<String>) {
    let mut cache: HashMap<String, Option<Vec<f32>>> = HashMap::new();
    let mut faltan: Vec<String> = Vec::new();
    let mut out: Vec<f32> = Vec::new();
    let solape = (HZ as usize) * SOLAPE_MS / 1000;
    let fade = (HZ as usize) * FADE_MS / 1000;
    let mut sonando = false; // hay voz pegada al final de `out`

    for p in piezas {
        match p {
            Pieza::Pausa(ms) => {
                if sonando {
                    fundir_salida(&mut out, fade);
                    sonando = false;
                }
                let n = (HZ as usize) * (*ms as usize) / 1000;
                out.extend(std::iter::repeat(0.0f32).take(n));
            }
            Pieza::Unidad(id, tonica) => {
                if !cache.contains_key(id) {
                    cache.insert(id.clone(), cargar(banco, id));
                }
                match cache.get(id) {
                    Some(Some(m)) => {
                        let ini = out.len();
                        if *tonica {
                            unir(&mut out, &acentuar(m), solape, sonando);
                        } else {
                            unir(&mut out, m, solape, sonando);
                        }
                        if !sonando {
                            fundir_entrada(&mut out[ini..], fade);
                            sonando = true;
                        }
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
    if sonando {
        fundir_salida(&mut out, fade);
    }

    // Volumen final: el pico queda cerca del máximo.
    let pico = out.iter().fold(0.0f32, |a, &x| a.max(x.abs()));
    let g = if pico > 0.0 { 29000.0 / pico } else { 1.0 };
    let m: Vec<i16> = out
        .iter()
        .map(|&x| (x * g).round().clamp(-32768.0, 32767.0) as i16)
        .collect();
    (m, faltan)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alarga_una_vocal_periodica() {
        // 150 Hz durante 200 ms: período de 294 muestras
        let m: Vec<f32> = (0..8820)
            .map(|i| 3000.0 * (2.0 * std::f32::consts::PI * 150.0 * i as f32 / 44100.0).sin())
            .collect();
        let t = periodo(&m, m.len() * 11 / 20).unwrap();
        assert!((t as i32 - 294).abs() <= 3, "período {}", t);
        let l = alargar(&m, 0.25);
        let extra = l.len() - m.len();
        assert!(extra > 1800 && extra < 2600, "extra {}", extra);
    }

    #[test]
    fn el_ruido_no_se_estira() {
        let mut s = 12345u32;
        let m: Vec<f32> = (0..8820)
            .map(|_| {
                s = s.wrapping_mul(1664525).wrapping_add(1013904223);
                (s >> 16) as f32 - 32768.0
            })
            .collect();
        assert_eq!(alargar(&m, 0.25).len(), m.len());
    }

    #[test]
    fn parejar_volumen() {
        let mut m = vec![100.0f32, -100.0, 100.0, -100.0];
        normalizar(&mut m, 2500.0);
        let rms = (m.iter().map(|x| x * x).sum::<f32>() / 4.0).sqrt();
        assert!((rms - 2500.0).abs() < 1.0);
    }
}
