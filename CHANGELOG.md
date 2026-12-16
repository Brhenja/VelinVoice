# Changelog

## 0.2.0

- Suena más natural:
  - Las palabras de una frase se dicen sin pausa y las sílabas se rearman entre palabras. Pausas solo en puntuación; pausas seguidas se funden en la más larga.
  - Se empareja el volumen de las unidades (RMS) y se aplica un filtro pasa-altos de ~80 Hz.
  - Acento de palabra: se marca la sílaba tónica (tilde o reglas del español; monosílabos átonos sin acento) y se le da más volumen y +25% de duración, repitiendo períodos de la parte estable de la vocal.
  - Fundido de entrada y salida en cada tramo de voz.
- Ajustes expuestos como constantes en `src/sintesis.rs`.
- Tests unitarios para texto -> unidades y para el procesado de audio.
- Sin dependencias nuevas. Los comandos y el formato del banco no cambian: el `banco` de la 0.1.0 sirve tal cual.

## 0.1.0

- Primera versión.
- `voz grabar`: grabador guiado por consola con el micrófono predeterminado de Windows (winmm), mono 16 bits 44100 Hz. Recorta silencios y clics de teclado, reproduce lo grabado y permite repetir.
- `voz hablar`: convierte texto a unidades (español rioplatense: ll/y como "sh", z/c = s, v = b) y las pega con crossfade de 12 ms.
- `voz lista`: muestra las unidades de las etapas 1 y 2.
- Sin dependencias externas.
