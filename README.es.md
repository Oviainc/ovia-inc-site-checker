# ovia-inc-site-checker

Un binario Rust único que revisa un sitio antes de publicarlo: etiquetas
favicon y los archivos a los que apuntan, el juego de cinco favicons,
iconos presentes sin etiqueta, enlaces locales rotos, rayas y textos
provisionales. La opción `--ovia` añade las cadenas del bloque maestro
OVIA. La opción `--json` imprime los resultados para scripts y registros.

Sin dependencias, sin red, sin cuenta. Compilación:
`cargo build --release`, luego
`ovia-inc-site-check [--ovia] [--json] <carpeta-del-sitio-o-archivo-html>`.
Código de salida 0: sin hallazgos. 1: hallazgos encontrados.
2: la revisión no pudo ejecutarse.

Creado por Ovia Inc.
