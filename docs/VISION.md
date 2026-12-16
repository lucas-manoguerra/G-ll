# Visión de Göll

## Propósito

Göll busca construir una distribución Linux de escritorio con identidad propia: moderna, visualmente cuidada, fluida y eficiente, sin limitarse a aplicar un tema sobre otro entorno.

## Principios de producto

1. **Identidad propia:** shell, componentes visuales, aplicaciones y experiencia coherentes.
2. **Wayland-first:** diseñar la sesión alrededor de Wayland.
3. **Rust-first:** el software desarrollado por Göll se implementará principalmente en Rust.
4. **Sin GTK:** GTK y Libadwaita quedan excluidos de los componentes propios.
5. **Rendimiento medible:** cada objetivo de consumo y fluidez debe validarse en hardware de referencia.
6. **Compatibilidad:** las aplicaciones Linux existentes deben poder ejecutarse siempre que la plataforma lo permita.
7. **Mantenibilidad:** priorizar interfaces estables, modularidad y colaboración upstream.

## Plataforma inicial

- Arquitectura de hardware: x86_64 Intel y AMD.
- Base de distribución: Fedora Linux.
- Servidor gráfico: Wayland.
- Compositor elegido: niri.

ARM64 no forma parte del alcance inicial.

## Experiencia de escritorio

El comportamiento predeterminado de las ventanas será flotante. Göll desarrollará un Shell propio con elementos como Panel, Dock, Launcher, notificaciones y configuración del sistema.

El diseño de ventanas se denomina **Göll Window Chrome**: título centrado, controles a la izquierda y esquinas redondeadas. La decoración del lado del servidor (SSD) es un objetivo técnico que debe validarse frente a las capacidades reales de niri y los protocolos Wayland.

## Alcance y cautelas

Göll no pretende reimplementar el kernel ni todas las capas de Linux. Se apoya en Fedora y en proyectos existentes. Las tecnologías candidatas, objetivos de rendimiento y decisiones de empaquetado deben validarse mediante prototipos antes de convertirse en compromisos de lanzamiento.
