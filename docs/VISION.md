# Visión de Göll

## Propósito

Göll busca construir una distribución Linux con un entorno de escritorio propio, moderno, coherente y eficiente. No pretende ser solamente una personalización temática de otra distribución: su identidad debe surgir de una experiencia integrada, herramientas propias y decisiones técnicas explícitas.

## Experiencia

- Ventanas flotantes como comportamiento predeterminado.
- Interfaz visual limpia, consistente y configurable.
- Transiciones fluidas sin sacrificar capacidad de respuesta.
- Integración cuidadosa con múltiples monitores y escalado HiDPI.
- Controles claros y accesibles.
- Buen comportamiento en hardware x86_64 Intel y AMD.

## Principios de ingeniería

### Rust primero

Rust será el lenguaje principal de los componentes desarrollados por Göll. Se podrán utilizar herramientas auxiliares para automatización y construcción cuando exista una justificación, pero no se incorporarán frameworks GTK a la experiencia propia.

### Wayland nativo

Wayland será la base del escritorio. Las integraciones deben utilizar protocolos y APIs mantenibles, no depender de simulaciones de entrada o hacks específicos cuando exista una interfaz adecuada.

### Reutilizar antes que reimplementar

Göll utilizará proyectos existentes cuando aporten una base sólida. niri será el compositor elegido. Las modificaciones profundas se mantendrán en un fork controlado y se procurará minimizar la divergencia con upstream.

### Rendimiento verificable

Las metas de memoria, latencia, fluidez y arranque se definirán con hardware de referencia, metodología y mediciones repetibles. No se publicarán cifras como garantías antes de validarlas.

### Identidad coherente

El Shell, las aplicaciones y los servicios propios compartirán un sistema de diseño, tokens visuales y convenciones de interacción.

## Alcance inicial

- Fedora sobre x86_64.
- Sesión Wayland basada en niri.
- Shell y utilidades propias en Rust.
- Ventanas flotantes por defecto.
- Investigación e implementación de decoración SSD integrada.
- Sistema de diseño Göll.
- Infraestructura de empaquetado y pruebas.

## Fuera del alcance inicial

- Soporte ARM64 en el primer objetivo de lanzamiento.
- Crear un compositor Wayland desde cero.
- Mantener compatibilidad con GTK como framework de interfaz de Göll.
- Prometer compatibilidad total con todas las aplicaciones Wayland/XWayland antes de disponer de pruebas.
