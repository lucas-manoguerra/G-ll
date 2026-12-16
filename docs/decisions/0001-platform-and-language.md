# ADR 0001: Plataforma y lenguaje principal

- Estado: accepted
- Fecha: 2026-12-16

## Contexto

Göll necesita una base Linux mantenible, un protocolo gráfico moderno y un lenguaje adecuado para componentes de sistema y escritorio.

## Decisión

- Fedora será la base inicial.
- El primer objetivo de hardware será x86_64 Intel/AMD.
- Wayland será el protocolo gráfico.
- Rust será el lenguaje principal de los componentes propios.
- GTK, GTK4 y Libadwaita quedan excluidos de las dependencias de interfaz propias de Göll.

## Consecuencias

- El ecosistema de crates Rust será central para la selección de dependencias.
- Las aplicaciones externas podrán utilizar sus propias tecnologías; la restricción GTK aplica al software propio y a la experiencia integrada de Göll.
- Se deberán revisar licencias, mantenimiento y compatibilidad de cada dependencia.
- ARM64 queda fuera del alcance inicial, no necesariamente del futuro del proyecto.
