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

Göll Compositor
└── niri upstream (revisión fijada + parches locales)

Fedora Linux
├── Kernel and drivers
├── systemd
└── Package ecosystem
```

## Decisiones confirmadas

- Fedora como base inicial.
- x86_64 como arquitectura inicial.
- niri como base del compositor, desde el repositorio oficial con revisión fijada y parches locales.
- Ventanas flotantes como comportamiento predeterminado.
- Rust como lenguaje de los componentes propios.
- GTK y Libadwaita excluidos.
- Göll Window Chrome: SSD, título centrado, botones a la izquierda y esquinas redondeadas.

## Integración del código fuente de niri

Göll utiliza el repositorio oficial `niri-wm/niri` con una versión y un commit exactos fijados en `compositor/niri/upstream.toml`. Las modificaciones propias se mantienen como parches versionados en `compositor/niri/patches/`; no se mantiene un fork independiente. La serie de parches comienza vacía y solo crecerá cuando una necesidad funcional esté implementada y probada.

Cada actualización requiere revisar notas de versión, verificar el nuevo commit, reaplicar la serie sobre un checkout limpio, compilar y ejecutar pruebas upstream y regresiones de Göll. No se siguen automáticamente tags ni la rama principal de niri.

La revisión inicial y las condiciones de integridad, dependencias y licencia están registradas en [ADR 0007](decisions/0007-niri-upstream-pinned-patches.md).

## Integración con niri

La integración específica de Göll debe encapsularse en un Compositor Bridge para evitar acoplar todas las aplicaciones al protocolo interno del compositor.

La configuración de ventanas flotantes se gestionará mediante las opciones y reglas soportadas por la versión de niri integrada. niri conserva internamente su modelo de compositor; la experiencia flotante predeterminada no lo convierte en otro compositor.

## Shell y superficies Wayland

Guido es un candidato para el Shell, no una dependencia adoptada definitivamente. Antes de seleccionarlo se debe verificar compatibilidad, mantenimiento, accesibilidad, consumo y funcionamiento con la versión integrada de niri.

Panel, Dock y otras superficies del Shell utilizarán protocolos Wayland apropiados, sujetos a pruebas de integración.

## Göll Window Chrome y SSD

La interfaz de integración y el primer prototipo están definidos en [Diseño de integración de Göll Window Chrome](design/GOLL_WINDOW_CHROME_INTEGRATION.md). Este diseño es conceptual; no representa código ya implementado.


La decoración SSD completa requiere más que dibujar bordes o esquinas redondeadas. Debe cubrir negociación de decoración, barra de título, controles, geometría, entrada, foco, maximización y compatibilidad con aplicaciones Wayland y XWayland.

La implementación de SSD se realizará en el compositor. Una superficie layer-shell independiente puede dibujar una barra visual, pero no debe etiquetarse como decoración SSD nativa ni asumirse que se comporta como parte de la ventana.

## Comunicación

- IPC de niri para acciones y estado del compositor.
- D-Bus cuando sea adecuado para integración con servicios del sistema.
- Protocolos Wayland para superficies y entrada.
- Interfaces internas tipadas para desacoplar componentes.

## Sistema base y actualizaciones

Göll adopta Fedora bootc para el prototipado del sistema basado en imágenes. La imagen OCI representará el sistema operativo completo y será la unidad de composición, validación y publicación. Fedora 45 es la base de prototipado a fecha de diciembre de 2026; la versión de lanzamiento se elegirá según el soporte vigente al congelar la primera versión estable.

Las actualizaciones prepararán un nuevo despliegue para el siguiente arranque y deberán conservar una ruta de rollback. El rollback del sistema no sustituye las copias de seguridad de datos personales ni revierte automáticamente el estado persistente de /var. La estrategia de instalador, cifrado, firma, registro y recuperación avanzada sigue pendiente de validación.

La decisión está registrada en [ADR 0006](decisions/0006-bootc-image-based-system.md) y desarrollada en [Arquitectura de distribución](../specifications/DISTRIBUTION.md).

## Restricciones

- No introducir GTK ni Libadwaita en componentes propios.
- Evitar demonios separados si una biblioteca o proceso existente resuelve el problema.
- No fijar presupuestos de RAM, latencia o arranque sin hardware de referencia y metodología reproducible.
