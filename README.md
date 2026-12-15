# voz

Sintetizador de voz con tu propia voz, estilo Loquendo: grabás sílabas, y el programa las pega para decir cualquier texto. Por línea de comandos, solo Windows, sin dependencias (usa la API winmm del sistema).

## Compilar

Necesitás Rust (https://rustup.rs). Después, en PowerShell:

```powershell
.\build.ps1
```

Deja el ejecutable en `dist\voz.exe`.

## Uso

```powershell
voz lista                        # muestra lo que hay que grabar
voz grabar                       # graba la etapa 1 (saltea lo que ya está grabado)
voz grabar --etapa2              # graba las consonantes sueltas
voz grabar ka sa s               # graba solo esas unidades
voz grabar --rehacer             # vuelve a grabar todo
voz hablar "hola che"            # lo dice en voz alta
voz hablar "hola che" salida.wav # además lo guarda
```

Las grabaciones quedan en la carpeta `banco` (dentro de la carpeta desde donde ejecutes `voz`), un `.wav` por unidad: `banco\ka.wav`, `banco\sha.wav`, etc.

## Cómo grabar

`voz grabar` te muestra una unidad por vez:

1. Enter para empezar, **esperá un instante** y decí la sílaba.
2. Enter de nuevo para parar.
3. Se recorta solo (silencios y clics del teclado), se reproduce y elegís: Enter = está bien, `r` = repetir.

Para que suene parejo:

- Lugar silencioso, mismo micrófono y misma distancia todo el tiempo.
- Sílabas **cortas, con tono parejo** (como si fuera un robot), sin entonar como pregunta ni como final de frase.
- No cambies el volumen del micrófono a mitad de camino.
- Si cortás con `q`, la próxima vez `voz grabar` sigue desde donde quedaste.

## Etapas

- **Etapa 1**: vocales y consonante + vocal (`a`, `pa`, `ka`, `sha`, `rra`...). Con esto se dicen muchas palabras.
- **Etapa 2**: consonantes sueltas (`s`, `n`, `l`, `r`, `p`...). Se usan para finales de sílaba (*tras*, *con*) y grupos (*bla*, *pre*).

Si al hablar falta alguna unidad, el programa te lo avisa y te dice el comando para grabarla:

```
Faltan en el banco: s n
Grabalas con:  voz grabar s n
```

## Cómo convierte el texto

Español rioplatense: `ll` y `y` suenan "sh", `z` y `c` (e, i) suenan `s`, `v` suena `b`, `h` es muda, `qu`/`gu` pierden la u. La `r` inicial o después de `n`, `l`, `s` es fuerte (`rr`).

## Límites de esta versión

- Los diptongos se dicen como dos vocales seguidas (*tiene* = ti + e + ne).
- Los números y símbolos se toman como pausas.
- Todas las unidades se pegan con un solape fijo de 12 ms.
- Sin cambios de tono ni velocidad.
- Solo Windows y micrófono predeterminado del sistema.

## Estructura

```
src/main.rs      comandos: grabar, hablar, lista
src/mic.rs       micrófono y reproducción (winmm), recorte
src/silabas.rs   lista de unidades y texto -> unidades
src/sintesis.rs  unión de unidades con crossfade
src/wav.rs       WAV PCM mono 16 bits 44100 Hz
```
