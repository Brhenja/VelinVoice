//! Micrófono y reproducción con la API clásica de Windows (winmm), sin dependencias.
//! Graba mono, 16 bits, 44100 Hz con el micrófono predeterminado del sistema.

use std::io::{self, BufRead};
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use crate::wav::HZ;

#[repr(C)]
#[allow(dead_code)]
struct WaveFormatEx {
    formato: u16,
    canales: u16,
    hz: u32,
    bytes_seg: u32,
    alineacion: u16,
    bits: u16,
    extra: u16,
}

#[repr(C)]
#[allow(dead_code)]
struct WaveHdr {
    datos: *mut u8,
    largo: u32,
    grabados: u32,
    usuario: usize,
    banderas: u32,
    bucles: u32,
    siguiente: *mut WaveHdr,
    reservado: usize,
}

#[link(name = "winmm")]
extern "system" {
    fn waveInGetNumDevs() -> u32;
    fn waveInOpen(
        h: *mut usize,
        dispositivo: u32,
        fmt: *const WaveFormatEx,
        callback: usize,
        instancia: usize,
        flags: u32,
    ) -> u32;
    fn waveInPrepareHeader(h: usize, hdr: *mut WaveHdr, tam: u32) -> u32;
    fn waveInUnprepareHeader(h: usize, hdr: *mut WaveHdr, tam: u32) -> u32;
    fn waveInAddBuffer(h: usize, hdr: *mut WaveHdr, tam: u32) -> u32;
    fn waveInStart(h: usize) -> u32;
    fn waveInStop(h: usize) -> u32;
    fn waveInReset(h: usize) -> u32;
    fn waveInClose(h: usize) -> u32;
    fn PlaySoundW(sonido: *const u16, modulo: usize, flags: u32) -> i32;
}

const WAVE_MAPPER: u32 = 0xFFFF_FFFF;
const WAVE_FORMAT_PCM: u16 = 1;
const WHDR_DONE: u32 = 0x1;
const SND_NODEFAULT: u32 = 0x0002;
const SND_FILENAME: u32 = 0x0002_0000;

const NBUF: usize = 8;
const MUESTRAS_BUF: usize = 4410; // 100 ms por buffer

pub fn hay_micro() -> bool {
    unsafe { waveInGetNumDevs() > 0 }
}

fn listo(p: *mut WaveHdr) -> bool {
    unsafe { (std::ptr::read_volatile(std::ptr::addr_of!((*p).banderas)) & WHDR_DONE) != 0 }
}

unsafe fn cosechar(p: *mut WaveHdr, out: &mut Vec<i16>) {
    let bytes = (*p).grabados as usize;
    let n = (bytes / 2).min(MUESTRAS_BUF);
    let datos = (*p).datos as *const i16;
    out.extend_from_slice(std::slice::from_raw_parts(datos, n));
}

/// Graba hasta que se aprieta Enter. Devuelve las muestras crudas.
pub fn grabar() -> Result<Vec<i16>, String> {
    let fmt = WaveFormatEx {
        formato: WAVE_FORMAT_PCM,
        canales: 1,
        hz: HZ,
        bytes_seg: HZ * 2,
        alineacion: 2,
        bits: 16,
        extra: 0,
    };
    let mut h: usize = 0;
    let r = unsafe { waveInOpen(&mut h, WAVE_MAPPER, &fmt, 0, 0, 0) };
    if r != 0 {
        return Err(format!("no pude abrir el micrófono (código {})", r));
    }

    // La memoria de los buffers tiene que quedarse quieta mientras graba.
    let mut mem: Vec<Vec<i16>> = (0..NBUF).map(|_| vec![0i16; MUESTRAS_BUF]).collect();
    let mut hdrs: Vec<WaveHdr> = Vec::with_capacity(NBUF);
    for b in mem.iter_mut() {
        hdrs.push(WaveHdr {
            datos: b.as_mut_ptr() as *mut u8,
            largo: (MUESTRAS_BUF * 2) as u32,
            grabados: 0,
            usuario: 0,
            banderas: 0,
            bucles: 0,
            siguiente: std::ptr::null_mut(),
            reservado: 0,
        });
    }
    let tam = std::mem::size_of::<WaveHdr>() as u32;
    let base = hdrs.as_mut_ptr();
    for i in 0..NBUF {
        unsafe {
            let p = base.add(i);
            waveInPrepareHeader(h, p, tam);
            waveInAddBuffer(h, p, tam);
        }
    }

    // Un hilo espera el Enter para parar.
    let parar = Arc::new(AtomicBool::new(false));
    {
        let parar = parar.clone();
        thread::spawn(move || {
            let mut linea = String::new();
            let _ = io::stdin().lock().read_line(&mut linea);
            parar.store(true, Ordering::SeqCst);
        });
    }

    let r = unsafe { waveInStart(h) };
    if r != 0 {
        unsafe {
            for i in 0..NBUF {
                waveInUnprepareHeader(h, base.add(i), tam);
            }
            waveInClose(h);
        }
        return Err(format!("no pude empezar a grabar (código {})", r));
    }

    let mut out: Vec<i16> = Vec::new();
    let mut sig = 0usize; // el buffer más viejo en cola
    loop {
        let p = unsafe { base.add(sig) };
        if listo(p) {
            unsafe {
                cosechar(p, &mut out);
                waveInAddBuffer(h, p, tam);
            }
            sig = (sig + 1) % NBUF;
            continue;
        }
        if parar.load(Ordering::SeqCst) {
            break;
        }
        thread::sleep(Duration::from_millis(10));
    }

    unsafe {
        waveInStop(h);
        waveInReset(h); // devuelve los buffers pendientes, el parcial incluido
    }
    for _ in 0..NBUF {
        let p = unsafe { base.add(sig) };
        if listo(p) {
            unsafe { cosechar(p, &mut out) };
        }
        sig = (sig + 1) % NBUF;
    }
    unsafe {
        for i in 0..NBUF {
            waveInUnprepareHeader(h, base.add(i), tam);
        }
        waveInClose(h);
    }
    drop(hdrs);
    drop(mem);
    Ok(out)
}

/// Se queda con el tramo de voz y descarta el resto (silencio, clic del teclado).
/// Devuelve vacío si no detecta voz.
pub fn recortar(m: &[i16]) -> Vec<i16> {
    const V: usize = 441; // ventanas de 10 ms
    let n = m.len() / V;
    if n < 3 {
        return Vec::new();
    }
    let rms: Vec<f32> = (0..n)
        .map(|i| {
            let s: f32 = m[i * V..(i + 1) * V]
                .iter()
                .map(|&x| (x as f32) * (x as f32))
                .sum();
            (s / V as f32).sqrt()
        })
        .collect();
    let mut orden = rms.clone();
    orden.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let umbral = (orden[n / 5] * 3.0).max(80.0);

    // Tramos activos; se unen huecos de hasta 60 ms. (inicio, fin, energía)
    let mut tramos: Vec<(usize, usize, f32)> = Vec::new();
    let mut actual: Option<(usize, usize, f32)> = None;
    for (i, &r) in rms.iter().enumerate() {
        if r > umbral {
            actual = match actual {
                Some((ini, fin, e)) if i - fin <= 6 => Some((ini, i, e + r)),
                Some(t) => {
                    tramos.push(t);
                    Some((i, i, r))
                }
                None => Some((i, i, r)),
            };
        }
    }
    if let Some(t) = actual {
        tramos.push(t);
    }
    // Se queda con el tramo de más energía: un clic de tecla dura una ventana o dos.
    let mejor = match tramos.iter().max_by(|a, b| a.2.partial_cmp(&b.2).unwrap()) {
        Some(t) => *t,
        None => return Vec::new(),
    };
    let pad = V; // 10 ms de colchón a cada lado
    let ini = (mejor.0 * V).saturating_sub(pad);
    let fin = ((mejor.1 + 1) * V + pad).min(m.len());
    m[ini..fin].to_vec()
}

/// Reproduce un WAV y espera a que termine.
pub fn reproducir(ruta: &Path) {
    let abs = if ruta.is_absolute() {
        ruta.to_path_buf()
    } else {
        std::env::current_dir().unwrap_or_default().join(ruta)
    };
    let mut w: Vec<u16> = abs.as_os_str().encode_wide().collect();
    w.push(0);
    unsafe {
        PlaySoundW(w.as_ptr(), 0, SND_FILENAME | SND_NODEFAULT);
    }
}
