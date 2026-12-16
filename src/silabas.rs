//! Lista de unidades a grabar y conversión de texto a unidades.
//!
//! Etapa 1: vocales y consonante + vocal (90 unidades).
//! Etapa 2: consonantes sueltas (para finales de sílaba y grupos como "tr", "bl").
//! Cada unidad es un archivo `banco/<id>.wav`.

pub enum Pieza {
    Unidad(String, bool), // id, ¿lleva el acento de la palabra?
    Pausa(u32),           // milisegundos
}

/// (fonema, ¿es la vocal tónica?)
type Fon = (&'static str, bool);

const NADA: [&str; 5] = [""; 5];

const ETAPA1: &[([&str; 5], [&str; 5])] = &[
    (["a", "e", "i", "o", "u"], NADA),
    (["pa", "pe", "pi", "po", "pu"], NADA),
    (["ta", "te", "ti", "to", "tu"], NADA),
    (
        ["ka", "ke", "ki", "ko", "ku"],
        ["casa", "queso", "quito", "cosa", "cuna"],
    ),
    (
        ["ba", "be", "bi", "bo", "bu"],
        ["vaca", "bebé", "vida", "bola", "búho"],
    ),
    (["da", "de", "di", "do", "du"], NADA),
    (
        ["ga", "ge", "gi", "go", "gu"],
        ["gato", "guerra", "guitarra", "gol", "gula"],
    ),
    (["fa", "fe", "fi", "fo", "fu"], NADA),
    (["sa", "se", "si", "so", "su"], NADA),
    (
        ["ja", "je", "ji", "jo", "ju"],
        ["jamás", "gente", "jirafa", "jota", "jugo"],
    ),
    (
        ["cha", "che", "chi", "cho", "chu"],
        ["chata", "leche", "chico", "chocolate", "chupete"],
    ),
    (
        ["sha", "she", "shi", "sho", "shu"],
        [
            "'ll' de calle",
            "'ll' de ella",
            "'y' de yin yang",
            "'y' de yo",
            "'y' de yuyo",
        ],
    ),
    (["ma", "me", "mi", "mo", "mu"], NADA),
    (["na", "ne", "ni", "no", "nu"], NADA),
    (["ña", "ñe", "ñi", "ño", "ñu"], NADA),
    (["la", "le", "li", "lo", "lu"], NADA),
    (
        ["ra", "re", "ri", "ro", "ru"],
        [
            "r simple, un toque: cara",
            "r simple, un toque: pero",
            "r simple, un toque: pirata",
            "r simple, un toque: caro",
            "r simple, un toque: pura",
        ],
    ),
    (
        ["rra", "rre", "rri", "rro", "rru"],
        [
            "r fuerte: carro",
            "r fuerte: perro",
            "r fuerte: arriba",
            "r fuerte: corro",
            "r fuerte: burro",
        ],
    ),
];

const ETAPA2: &[&str] = &[
    "p", "t", "k", "b", "d", "g", "f", "s", "j", "ch", "sh", "m", "n", "ñ", "l", "r", "rr",
];

pub fn etapa1() -> Vec<(String, String)> {
    let mut v = Vec::new();
    for (ids, pistas) in ETAPA1 {
        for k in 0..5 {
            v.push((ids[k].to_string(), pistas[k].to_string()));
        }
    }
    v
}

pub fn etapa2() -> Vec<(String, String)> {
    ETAPA2
        .iter()
        .map(|id| {
            (
                id.to_string(),
                "consonante sola, muy cortita, sin vocal".to_string(),
            )
        })
        .collect()
}

pub fn pista(id: &str) -> String {
    etapa1()
        .into_iter()
        .chain(etapa2())
        .find(|(i, _)| i == id)
        .map(|(_, p)| p)
        .unwrap_or_default()
}

// ---------------------------------------------------------------------------
// Texto -> unidades
// ---------------------------------------------------------------------------

/// Palabras de una sola sílaba que en la frase van sin acento.
const ATONAS: &[&str] = &[
    "el", "la", "los", "las", "un", "una", "de", "del", "al", "a", "y", "e", "o", "u", "que",
    "en", "con", "por", "se", "me", "te", "le", "lo", "les", "su", "sus", "mi", "mis", "tu",
    "tus", "nos", "os", "ni", "si",
];

/// Una frase va de puntuación a puntuación: las palabras se enganchan sin pausa
/// y las sílabas se rearman entre palabras ("los amigos" -> lo-sa-mi-gos).
pub fn texto_a_piezas(texto: &str) -> Vec<Pieza> {
    let mut piezas: Vec<Pieza> = Vec::new();
    let mut frase: Vec<Fon> = Vec::new();
    let mut palabra = String::new();
    // El salto de línea final fuerza a cerrar la última palabra y frase.
    for c in texto.chars().chain(std::iter::once('\n')) {
        if c.is_alphabetic() {
            palabra.push(c);
            continue;
        }
        if !palabra.is_empty() {
            frase.extend(fonemas(&palabra));
            palabra.clear();
        }
        if c == ' ' || c == '\t' {
            continue;
        }
        for (id, tonica) in agrupar(&frase) {
            piezas.push(Pieza::Unidad(id, tonica));
        }
        frase.clear();
        let ms = match c {
            ',' | ';' | ':' => 250,
            '.' | '!' | '?' | '\n' => 400,
            _ => 120,
        };
        // Pausas seguidas se funden en la más larga.
        if let Some(Pieza::Pausa(prev)) = piezas.last_mut() {
            *prev = (*prev).max(ms);
        } else {
            piezas.push(Pieza::Pausa(ms));
        }
    }
    while let Some(Pieza::Pausa(_)) = piezas.last() {
        piezas.pop();
    }
    piezas
}

fn es_vocal(f: &str) -> bool {
    matches!(f, "a" | "e" | "i" | "o" | "u")
}

fn fuerte(f: &str) -> bool {
    matches!(f, "a" | "e" | "o")
}

fn base(c: char) -> char {
    let c = c.to_lowercase().next().unwrap_or(c);
    match c {
        'á' | 'à' | 'â' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'ö' => 'o',
        'ú' | 'ù' | 'û' => 'u',
        _ => c,
    }
}

/// Ortografía -> fonemas del español rioplatense (ll/y como "sh", z/c = s, v = b),
/// con la vocal tónica marcada.
fn fonemas(palabra: &str) -> Vec<Fon> {
    let orig: Vec<char> = palabra
        .chars()
        .map(|c| c.to_lowercase().next().unwrap_or(c))
        .collect();
    let c: Vec<char> = orig.iter().map(|&x| base(x)).collect();
    let n = c.len();
    let mut f: Vec<Fon> = Vec::new();
    macro_rules! p {
        ($s:expr) => {
            f.push(($s, false))
        };
    }
    let mut i = 0;
    while i < n {
        let x = c[i];
        let s = if i + 1 < n { c[i + 1] } else { ' ' };
        let s2 = if i + 2 < n { c[i + 2] } else { ' ' };
        let suave = s == 'e' || s == 'i';
        let ac = matches!(orig[i], 'á' | 'é' | 'í' | 'ó' | 'ú');
        match x {
            'a' => f.push(("a", ac)),
            'e' => f.push(("e", ac)),
            'i' => f.push(("i", ac)),
            'o' => f.push(("o", ac)),
            'u' | 'ü' | 'w' => f.push(("u", ac)),
            'h' => {}
            'c' => {
                if s == 'h' {
                    p!("ch");
                    i += 1;
                } else if suave {
                    p!("s");
                } else {
                    p!("k");
                }
            }
            'q' => {
                p!("k");
                if s == 'u' {
                    i += 1;
                }
            }
            'k' => p!("k"),
            'z' | 's' => p!("s"),
            'g' => {
                if s == 'u' && (s2 == 'e' || s2 == 'i') {
                    p!("g");
                    i += 1; // la u de "gue", "gui" es muda
                } else if suave {
                    p!("j");
                } else {
                    p!("g");
                }
            }
            'j' => p!("j"),
            'l' => {
                if s == 'l' {
                    p!("sh");
                    i += 1;
                } else {
                    p!("l");
                }
            }
            'y' => {
                if i + 1 >= n {
                    p!("i"); // "y", "hoy", "muy"
                } else {
                    p!("sh");
                }
            }
            'r' => {
                if s == 'r' {
                    p!("rr");
                    i += 1;
                } else if i == 0 || matches!(c[i - 1], 'n' | 'l' | 's') {
                    p!("rr");
                } else {
                    p!("r");
                }
            }
            'v' | 'b' => p!("b"),
            'x' => {
                p!("k");
                p!("s");
            }
            'ñ' => p!("ñ"),
            'p' => p!("p"),
            't' => p!("t"),
            'd' => p!("d"),
            'f' => p!("f"),
            'm' => p!("m"),
            'n' => p!("n"),
            _ => {}
        }
        i += 1;
    }
    marcar_tonica(&mut f, &c);
    f
}

/// Si la palabra no tiene tilde, aplica las reglas: termina en vocal, n o s ->
/// penúltima sílaba; si no, la última. Los monosílabos átonos no llevan acento.
fn marcar_tonica(f: &mut [Fon], c: &[char]) {
    if f.iter().any(|x| x.1) {
        return; // la tilde manda
    }
    // Núcleos silábicos: vocales seguidas forman diptongo salvo dos fuertes.
    let mut nucleos: Vec<(usize, usize)> = Vec::new();
    for i in 0..f.len() {
        if !es_vocal(f[i].0) {
            continue;
        }
        let unida = i > 0 && es_vocal(f[i - 1].0) && !(fuerte(f[i - 1].0) && fuerte(f[i].0));
        if unida {
            if let Some(ult) = nucleos.last_mut() {
                ult.1 = i;
            }
        } else {
            nucleos.push((i, i));
        }
    }
    let n = nucleos.len();
    if n == 0 {
        return;
    }
    let palabra: String = c.iter().collect();
    let ultima = *c.last().unwrap_or(&' ');
    let idx = if n == 1 {
        if ATONAS.contains(&palabra.as_str()) {
            return;
        }
        0
    } else if matches!(ultima, 'a' | 'e' | 'i' | 'o' | 'u' | 'n' | 's') {
        n - 2
    } else {
        n - 1
    };
    let (ini, fin) = nucleos[idx];
    let mut elegida = fin;
    for k in ini..=fin {
        if fuerte(f[k].0) {
            elegida = k;
            break;
        }
    }
    f[elegida].1 = true;
}

/// Consonante + vocal forman una unidad; lo que queda suelto va solo.
/// La unidad lleva el acento si contiene la vocal tónica.
fn agrupar(f: &[Fon]) -> Vec<(String, bool)> {
    let mut u = Vec::new();
    let mut i = 0;
    while i < f.len() {
        let (a, ta) = f[i];
        if !es_vocal(a) && i + 1 < f.len() && es_vocal(f[i + 1].0) {
            let (b, tb) = f[i + 1];
            u.push((format!("{}{}", a, b), ta || tb));
            i += 2;
        } else {
            u.push((a.to_string(), ta));
            i += 1;
        }
    }
    u
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unidades(t: &str) -> Vec<String> {
        texto_a_piezas(t)
            .into_iter()
            .filter_map(|p| match p {
                Pieza::Unidad(id, tonica) => Some(if tonica { id.to_uppercase() } else { id }),
                Pieza::Pausa(_) => None,
            })
            .collect()
    }

    #[test]
    fn acento_por_reglas() {
        assert_eq!(unidades("casa"), ["KA", "sa"]);
        assert_eq!(unidades("papel"), ["pa", "PE", "l"]);
        assert_eq!(unidades("estoy"), ["e", "s", "TO", "i"]);
        assert_eq!(unidades("canción"), ["ka", "n", "si", "O", "n"]);
    }

    #[test]
    fn engancha_palabras() {
        // "los amigos": la s de "los" pasa a la sílaba siguiente
        assert_eq!(unidades("los amigos"), ["lo", "sa", "MI", "go", "s"]);
    }

    #[test]
    fn atonas_y_pausas() {
        assert_eq!(unidades("la casa"), ["la", "KA", "sa"]);
        let p = texto_a_piezas("hola, che.");
        assert!(matches!(p.last(), Some(Pieza::Unidad(_, _))));
        assert!(p.iter().any(|x| matches!(x, Pieza::Pausa(250))));
    }
}
