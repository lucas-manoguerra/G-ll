# Göll

**Göll** es un proyecto de distribución Linux con una experiencia de escritorio propia, construida alrededor de tecnologías modernas de Linux y Wayland.

El objetivo es ofrecer un escritorio coherente, fluido, visualmente cuidado y eficiente, con una identidad independiente y una base técnica mantenible.

> Estado: desarrollo temprano. Las especificaciones describen decisiones y objetivos del proyecto; no implican que las funciones estén implementadas.

## Principios

- **Rust como lenguaje principal** para los componentes propios.
- **Wayland** como protocolo de visualización.
- **niri** como compositor de referencia, mantenido mediante un fork controlado si las modificaciones necesarias lo justifican.
- **Fedora** como base de la distribución.
- **Sin GTK ni Libadwaita** en los componentes propios de Göll.
- **Ventanas flotantes por defecto**, con espacios de trabajo y capacidades del compositor.
- Diseño visual unificado, accesible y configurable.
- Rendimiento medido con pruebas reproducibles.

## Estado de decisiones

| Área | Decisión actual |
|---|---|
| Distribución base | Fedora |
| Arquitectura inicial | x86_64 (Intel/AMD) |
| Protocolo gráfico | Wayland |
| Compositor | niri |
| Lenguaje principal | Rust |
| Modelo de ventanas | Flotantes por defecto |
| Decoración | SSD como objetivo de producto |
| Window Chrome | Título centrado, controles a la izquierda, esquinas redondeadas |
| GTK / Libadwaita | No se utilizarán |
| Shell | Guido es candidato; pendiente de prototipo y validación |

## Documentación

- [Visión del proyecto](docs/VISION.md)
- [Arquitectura](docs/ARCHITECTURE.md)
- [Hoja de ruta](docs/ROADMAP.md)
- [Especificaciones](specifications/)
- [Decisiones arquitectónicas](docs/decisions/)
- [Contribuir](CONTRIBUTING.md)

## Estado de desarrollo

Göll se encuentra en fase de definición y construcción de su base técnica. La prioridad inicial es validar la integración con niri, definir los contratos entre componentes y establecer una infraestructura de desarrollo reproducible antes de ampliar el escritorio.

## Contribuciones

Lee [CONTRIBUTING.md](CONTRIBUTING.md) antes de proponer cambios. Las decisiones que afecten a la arquitectura deben documentarse mediante ADR.

## Licencia

La licencia del proyecto todavía no ha sido seleccionada. Hasta que se publique una licencia, no debe asumirse que el contenido puede reutilizarse, modificarse o redistribuirse libremente.
