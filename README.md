# Göll

**Göll** es un proyecto de sistema operativo de escritorio basado en Fedora Linux, orientado a ofrecer una experiencia moderna, coherente y eficiente sobre Wayland.

El proyecto prioriza una identidad visual propia, ventanas flotantes, software propio escrito en Rust y una arquitectura modular. No utilizaremos GTK ni Libadwaita en los componentes desarrollados por Göll.

> Estado: fase de arquitectura y preparación del repositorio. Las decisiones marcadas como propuestas o pendientes no deben interpretarse como implementaciones terminadas.

## Objetivos

- Construir una experiencia de escritorio propia sobre tecnologías Linux maduras.
- Utilizar [niri](https://github.com/YaLTeR/niri) como compositor Wayland.
- Ofrecer ventanas flotantes como comportamiento predeterminado.
- Desarrollar los componentes propios de Göll en Rust.
- Diseñar una interfaz visual unificada y libre de dependencias GTK/Libadwaita.
- Mantener un equilibrio entre calidad visual, rendimiento, accesibilidad y mantenibilidad.

## Arquitectura inicial

- **Base:** Fedora Linux (estrategia de imagen y actualización por definir).
- **Compositor:** niri, integrado inicialmente desde upstream.
- **Shell:** implementación propia; Guido está en evaluación como tecnología candidata.
- **Ventanas:** flotantes por defecto mediante las reglas de niri.
- **Decoración:** objetivo de decoración SSD propia, centrada en Göll Window Chrome. Requiere investigación y una prueba técnica antes de decidir el alcance de un fork de niri.
- **Lenguaje de los componentes propios:** Rust.
- **Toolkit GTK/Libadwaita:** excluidos.

## Documentación

- [Visión del proyecto](docs/VISION.md)
- [Arquitectura](docs/ARCHITECTURE.md)
- [Hoja de ruta](docs/ROADMAP.md)
- [Contribución](CONTRIBUTING.md)
- [Decisiones de arquitectura](docs/decisions/)

## Estado actual

El repositorio se encuentra en fase inicial. No hay todavía una sesión Göll funcional ni componentes de escritorio implementados. La documentación registra las decisiones tomadas y distingue los objetivos de las capacidades ya verificadas.

## Participar

Consulta [CONTRIBUTING.md](CONTRIBUTING.md) antes de proponer cambios. Las decisiones estructurales deben documentarse mediante ADRs en `docs/decisions/`.

## Nombre

El nombre del proyecto es **Göll**. El repositorio conserva el identificador `G-ll`.
