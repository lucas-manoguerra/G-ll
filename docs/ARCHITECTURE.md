# Arquitectura de Göll

## Estado

Documento inicial de arquitectura. Distingue decisiones confirmadas de tecnologías candidatas y trabajo pendiente.

## Capas

```text
Göll Experience
├── Göll Shell
│   ├── Panel
│   ├── Dock
│   ├── Launcher
│   ├── Notifications
│   └── Overlays / Lock Screen
└── Göll Applications
    ├── Settings
    ├── File Manager
    ├── System Monitor
    └── Update Center

Göll Integration
├── Compositor Bridge
├── Session Management
├── Configuration
└── System Services

Wayland Compositor
└── niri (upstream first; fork only if justified)

Fedora Linux
├── Kernel and drivers
├── systemd
└── Package ecosystem
```

## Decisiones confirmadas

- Fedora como base inicial.
- x86_64 como arquitectura inicial.
- niri como compositor.
- Ventanas flotantes como comportamiento predeterminado.
- Rust como lenguaje de los componentes propios.
- GTK y Libadwaita excluidos.
- Göll Window Chrome: SSD como objetivo, título centrado, botones a la izquierda y esquinas redondeadas.

## Integración con niri

Göll debe tratar niri como un componente upstream independiente al inicio. La integración con sus capacidades de IPC debe encapsularse en un adaptador para evitar acoplar todas las aplicaciones al protocolo específico del compositor.

La configuración de ventanas flotantes se gestionará mediante las opciones y reglas soportadas por la versión de niri empaquetada. niri conserva internamente su modelo de compositor; la experiencia flotante predeterminada no lo convierte en otro compositor.

## Shell y superficies Wayland

Guido es un candidato para el Shell, no una dependencia adoptada definitivamente. Antes de seleccionarlo se debe verificar compatibilidad, mantenimiento, accesibilidad, consumo y funcionamiento con la versión objetivo de niri.

Panel, Dock y otras superficies del Shell utilizarán protocolos Wayland apropiados, sujetos a pruebas de integración.

## Göll Window Chrome y SSD

La decoración SSD completa requiere más que dibujar bordes o esquinas redondeadas. Debe cubrir negociación de decoración, barra de título, controles, geometría, entrada, foco, maximización y compatibilidad con aplicaciones Wayland y XWayland.

No se asume que niri upstream ofrezca hoy toda esa funcionalidad. La primera etapa será una prueba técnica. Solo si se demuestra que no puede lograrse mediante capacidades upstream o una extensión mantenible se propondrá un fork.

## Comunicación

- IPC de niri para acciones y estado del compositor.
- D-Bus cuando sea adecuado para integración con servicios del sistema.
- Protocolos Wayland para superficies y entrada.
- Interfaces internas tipadas para desacoplar componentes.

## Sistema base y actualizaciones

La estrategia híbrida y la tecnología de actualización/imagen siguen pendientes de evaluación. Se compararán las alternativas compatibles con Fedora antes de seleccionar una.

## Restricciones

- No introducir GTK ni Libadwaita en componentes propios.
- Evitar demonios separados si una biblioteca o proceso existente resuelve el problema.
- No fijar presupuestos de RAM, latencia o arranque sin hardware de referencia y metodología reproducible.
