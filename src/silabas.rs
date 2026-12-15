//! Lista de unidades a grabar y conversión de texto a unidades.
//!
//! Etapa 1: vocales y consonante + vocal (90 unidades).
//! Etapa 2: consonantes sueltas (para finales de sílaba y grupos como "tr", "bl").
//! Cada unidad es un archivo `banco/<id>.wav`.

pub enum Pieza {
    Unidad(String),
    Pausa(u32), // milisegundos
}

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

pub fn texto_a_piezas(texto: &str) -> Vec<Pieza> {
    let mut piezas = Vec::new();
    let mut palabra = String::new();
    // El espacio final fuerza a cerrar la última palabra.
    for c in texto.chars().chain(std::iter::once(' ')) {
        if c.is_alphabetic() {
            palabra.push(c);
        } else {
            if !palabra.is_empty() {
                for u in palabra_a_unidades(&palabra) {
                    piezas.push(Pieza::Unidad(u));
                }
                palabra.clear();
            }
            let ms = match c {
                ',' | ';' | ':' => 250,
                '.' | '!' | '?' | '\n' => 400,
                _ => 120,
            };
            piezas.push(Pieza::Pausa(ms));
        }
    }
    piezas
}

fn palabra_a_unidades(palabra: &str) -> Vec<String> {
    agrupar(&fonemas(palabra))
}

fn es_vocal(f: &str) -> bool {
    matches!(f, "a" | "e" | "i" | "o" | "u")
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

/// Ortografía -> fonemas del español rioplatense (ll/y como "sh", z/c = s, v = b).
fn fonemas(palabra: &str) -> Vec<&'static str> {
    let c: Vec<char> = palabra.chars().map(base).collect();
    let n = c.len();
    let mut f: Vec<&'static str> = Vec::new();
    let mut i = 0;
    while i < n {
        let x = c[i];
        let s = if i + 1 < n { c[i + 1] } else { ' ' };
        let s2 = if i + 2 < n { c[i + 2] } else { ' ' };
        let suave = s == 'e' || s == 'i';
        match x {
            'a' => f.push("a"),
            'e' => f.push("e"),
            'i' => f.push("i"),
            'o' => f.push("o"),
            'u' | 'ü' | 'w' => f.push("u"),
            'h' => {}
            'c' => {
                if s == 'h' {
                    f.push("ch");
                    i += 1;
                } else if suave {
                    f.push("s");
                } else {
                    f.push("k");
                }
            }
            'q' => {
                f.push("k");
                if s == 'u' {
                    i += 1;
                }
            }
            'k' => f.push("k"),
            'z' | 's' => f.push("s"),
            'g' => {
                if s == 'u' && (s2 == 'e' || s2 == 'i') {
                    f.push("g");
                    i += 1; // la u de "gue", "gui" es muda
                } else if suave {
                    f.push("j");
                } else {
                    f.push("g");
                }
            }
            'j' => f.push("j"),
            'l' => {
                if s == 'l' {
                    f.push("sh");
                    i += 1;
                } else {
                    f.push("l");
                }
            }
            'y' => {
                if i + 1 >= n {
                    f.push("i"); // "y", "hoy", "muy"
                } else {
                    f.push("sh");
                }
            }
            'r' => {
                if s == 'r' {
                    f.push("rr");
                    i += 1;
                } else if i == 0 || matches!(c[i - 1], 'n' | 'l' | 's') {
                    f.push("rr");
                } else {
                    f.push("r");
                }
            }
            'v' | 'b' => f.push("b"),
            'x' => {
                f.push("k");
                f.push("s");
            }
            'ñ' => f.push("ñ"),
            'p' => f.push("p"),
            't' => f.push("t"),
            'd' => f.push("d"),
            'f' => f.push("f"),
            'm' => f.push("m"),
            'n' => f.push("n"),
            _ => {}
        }
        i += 1;
    }
    f
}

/// Consonante + vocal forman una unidad; lo que queda suelto va solo.
fn agrupar(f: &[&'static str]) -> Vec<String> {
    let mut u = Vec::new();
    let mut i = 0;
    while i < f.len() {
        if !es_vocal(f[i]) && i + 1 < f.len() && es_vocal(f[i + 1]) {
            u.push(format!("{}{}", f[i], f[i + 1]));
            i += 2;
        } else {
            u.push(f[i].to_string());
            i += 1;
        }
    }
    u
}
