# ADR 0001: niri como compositor Wayland

- Estado: Aceptada
- Fecha: 2026-12-16

## Contexto

Göll necesita una base Wayland moderna y escrita en Rust, pero no necesita desarrollar un compositor completo desde cero para iniciar el proyecto.

## Decisión

Adoptar niri como compositor Wayland de Göll. La configuración del escritorio establecerá ventanas flotantes como comportamiento predeterminado, utilizando las capacidades soportadas por la versión seleccionada.

La integración de código fuente se rige por [ADR 0007](0007-niri-upstream-pinned-patches.md): se utilizará el repositorio oficial de niri, con una revisión fijada y parches propios versionados en Göll. No se mantendrá un fork independiente por ahora.

## Consecuencias

- Göll aprovecha la gestión de ventanas, workspaces y salidas de niri.
- La integración específica se encapsula en un Compositor Bridge.
- Göll debe revisar y probar cada actualización upstream antes de adoptarla.
- No se asume que el modelo interno de niri deje de ser scrollable tiling.
- Las modificaciones propias deben ser pequeñas, documentadas y cubiertas por pruebas de regresión.
