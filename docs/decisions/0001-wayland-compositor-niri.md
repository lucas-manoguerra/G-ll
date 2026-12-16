# ADR 0001: niri como compositor Wayland

- Estado: Aceptada
- Fecha: 2026-12-16

## Contexto

Göll necesita una base Wayland moderna y escrita en Rust, pero no necesita desarrollar un compositor completo desde cero para iniciar el proyecto.

## Decisión

Adoptar niri como compositor Wayland de Göll. La configuración del escritorio establecerá ventanas flotantes como comportamiento predeterminado, utilizando las capacidades soportadas por la versión seleccionada.

## Consecuencias

- Göll aprovecha la gestión de ventanas, workspaces y salidas de niri.
- La integración específica se encapsula en un Compositor Bridge.
- Göll debe seguir y probar versiones upstream.
- No se asume que el modelo interno de niri deje de ser scrollable tiling.
- Un fork solo se justifica si una capacidad esencial no puede implementarse de forma mantenible upstream.
