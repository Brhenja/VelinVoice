mod mic;
mod silabas;
mod sintesis;
mod wav;

use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const BANCO: &str = "banco";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let r = match args.first().map(|s| s.as_str()) {
        Some("grabar") => grabar(&args[1..]),
        Some("hablar") => hablar(&args[1..]),
        Some("lista") => {
            lista();
            Ok(())
        }
        _ => {
            ayuda();
            Ok(())
        }
    };
    match r {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {}", e);
            ExitCode::FAILURE
        }
    }
}

fn ayuda() {
    println!("voz - sintetizador de voz con tu propia voz\n");
    println!("  voz lista                        muestra las unidades a grabar");
    println!("  voz grabar                       graba la etapa 1 (saltea las que ya existen)");
    println!("  voz grabar --etapa2              graba las consonantes sueltas");
    println!("  voz grabar ka sa s ...           graba solo esas unidades");
    println!("  voz grabar --rehacer             vuelve a grabar todo, aunque ya existan");
    println!("  voz hablar \"hola che\"            dice el texto en voz alta");
    println!("  voz hablar \"hola che\" sal.wav    ademas lo guarda en sal.wav");
    println!("\nLas grabaciones se guardan en la carpeta '{}'.", BANCO);
}

fn leer_linea() -> Option<String> {
    let mut s = String::new();
    match io::stdin().read_line(&mut s) {
        Ok(0) | Err(_) => None,
        Ok(_) => Some(s.trim().to_lowercase()),
    }
}

fn lista() {
    println!("ETAPA 1 (vocales y consonante + vocal)");
    for (id, pista) in silabas::etapa1() {
        println!("  {:<5} {}", id, pista);
    }
    println!("\nETAPA 2 (consonantes sueltas)");
    for (id, _) in silabas::etapa2() {
        print!("{} ", id);
    }
    println!();
}

fn grabar(args: &[String]) -> Result<(), String> {
    if !mic::hay_micro() {
        return Err("no encuentro ningún micrófono".to_string());
    }
    fs::create_dir_all(BANCO).map_err(|e| e.to_string())?;

    let rehacer = args.iter().any(|a| a == "--rehacer");
    let etapa2 = args.iter().any(|a| a == "--etapa2");
    let pedidas: Vec<String> = args
        .iter()
        .filter(|a| !a.starts_with("--"))
        .cloned()
        .collect();
    let explicitas = !pedidas.is_empty();

    let tareas: Vec<(String, String)> = if explicitas {
        pedidas
            .iter()
            .map(|id| (id.clone(), silabas::pista(id)))
            .collect()
    } else if etapa2 {
        silabas::etapa2()
    } else {
        silabas::etapa1()
    };
    let total = tareas.len();

    println!("Grabo en la carpeta '{}'.", BANCO);
    println!("Enter = empezar | Enter de nuevo = parar | s = saltar | q = salir");
    println!("Tip: esperá un instante después del Enter antes de hablar.\n");

    for (n, (id, pista)) in tareas.iter().enumerate() {
        let ruta = Path::new(BANCO).join(format!("{}.wav", id));
        if ruta.exists() && !rehacer && !explicitas {
            continue;
        }
        loop {
            println!("[{}/{}]  \"{}\"  {}", n + 1, total, id, pista);
            print!("> ");
            io::stdout().flush().ok();
            let r = match leer_linea() {
                Some(r) => r,
                None => return Ok(()),
            };
            if r == "q" {
                return Ok(());
            }
            if r == "s" {
                break;
            }
            println!("  grabando... decilo y apretá Enter");
            let cruda = mic::grabar()?;
            let m = mic::recortar(&cruda);
            if m.is_empty() {
                println!("  no se escuchó nada, probá de nuevo\n");
                continue;
            }
            wav::escribir(&ruta, &m).map_err(|e| e.to_string())?;
            mic::reproducir(&ruta);
            print!("  Enter = está bien | r = repetir > ");
            io::stdout().flush().ok();
            match leer_linea() {
                None => return Ok(()),
                Some(x) if x == "r" => {
                    println!();
                    continue;
                }
                Some(_) => {
                    println!();
                    break;
                }
            }
        }
    }
    println!("Listo.");
    Ok(())
}

fn hablar(args: &[String]) -> Result<(), String> {
    let (texto, salida): (String, Option<String>) = match args.last() {
        Some(u) if args.len() > 1 && u.to_lowercase().ends_with(".wav") => {
            (args[..args.len() - 1].join(" "), Some(u.clone()))
        }
        _ => (args.join(" "), None),
    };
    if texto.trim().is_empty() {
        return Err("uso: voz hablar \"texto\" [salida.wav]".to_string());
    }

    let piezas = silabas::texto_a_piezas(&texto);
    let (m, faltan) = sintesis::sintetizar(&piezas, Path::new(BANCO));
    if !faltan.is_empty() {
        println!("Faltan en el banco: {}", faltan.join(" "));
        println!("Grabalas con:  voz grabar {}", faltan.join(" "));
    }
    if m.iter().all(|&x| x == 0) {
        return Err("no salió audio: todavía no grabaste esas unidades".to_string());
    }

    let ruta: PathBuf = match &salida {
        Some(s) => PathBuf::from(s),
        None => env::temp_dir().join("voz_tmp.wav"),
    };
    wav::escribir(&ruta, &m).map_err(|e| e.to_string())?;
    if salida.is_some() {
        println!("Guardado: {}", ruta.display());
    }
    mic::reproducir(&ruta);
    Ok(())
}
