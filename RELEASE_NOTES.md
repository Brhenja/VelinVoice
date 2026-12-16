# voz 0.2.0

Suena más natural, con el mismo banco de grabaciones de la 0.1.0.

- Palabras enganchadas sin pausa, con las sílabas rearmadas entre palabras (*los amigos* = lo-sa-mi-gos).
- Volumen parejo entre sílabas y filtro de ruido grave.
- Acento en la sílaba tónica: más fuerte y más larga.
- Fundidos de entrada y salida para evitar clics.
- Ajustes en `src/sintesis.rs` (`ACENTO_GANANCIA`, `ACENTO_ALARGUE`, `OBJETIVO_RMS`, `SOLAPE_MS`).
- Solo Windows. Sin dependencias.
