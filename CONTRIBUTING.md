# Contribuir a Göll

Gracias por tu interés en Göll. El proyecto está en una etapa temprana: antes de implementar funcionalidades, buscamos mantener una arquitectura clara y decisiones verificables.

## Principios

- Los componentes propios de Göll se desarrollan en Rust.
- No incorporar GTK ni Libadwaita como dependencias de interfaz.
- Preferir protocolos y APIs estándar de Wayland.
- Reutilizar proyectos upstream maduros cuando sea posible.
- Evitar forks permanentes sin una necesidad técnica demostrada.
- Documentar las decisiones de arquitectura mediante ADRs.
- No presentar prototipos, objetivos o propuestas como funcionalidades terminadas.

## Cambios

1. Para cambios estructurales, abrir primero una discusión o issue.
2. Mantener cada pull request enfocado en un objetivo.
3. Incluir pruebas cuando el cambio afecte comportamiento.
4. Documentar requisitos de compilación y ejecución.
5. Indicar claramente limitaciones y compatibilidad conocida.

## Estilo

- Seguir las convenciones estándar de Rust y ejecutar `cargo fmt`.
- Resolver advertencias relevantes de Clippy.
- Evitar dependencias sin mantenimiento o sin justificación.
- No añadir binarios generados ni secretos al repositorio.

## Licencia

La licencia del proyecto todavía está pendiente de decisión. Hasta que se publique una licencia, no debe asumirse que el código puede reutilizarse, modificarse o redistribuirse bajo una licencia open source concreta.
