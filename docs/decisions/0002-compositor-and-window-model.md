# ADR 0002: niri y modelo de ventanas

- Estado: accepted
- Fecha: 2026-12-16

## Contexto

Göll necesita un compositor Wayland moderno, implementado en Rust, pero no requiere crear uno desde cero.

## Decisión

- niri será el compositor elegido.
- Göll presentará ventanas flotantes como comportamiento predeterminado.
- Se utilizarán configuración y reglas soportadas por la versión de niri fijada por el proyecto.
- Göll mantendrá un bridge Rust para encapsular IPC y eventos.
- Se estudiará un fork controlado únicamente para capacidades que requieran modificaciones internas.

## Consecuencias

- La arquitectura interna de niri sigue siendo scrollable tiling; el comportamiento de producto de Göll se obtiene mediante configuración y desarrollo adicional donde sea necesario.
- La compatibilidad de cada opción se validará contra la versión fijada.
- El proyecto deberá seguir cambios upstream y documentar parches.
- No se deben simular capacidades que niri no proporcione.
