# Hoja de ruta

La hoja de ruta expresa orden de investigación y desarrollo, no fechas ni promesas de entrega.

## Etapa 0 — Fundamentos

- [x] Crear repositorio público.
- [x] Registrar visión y decisiones iniciales.
- [ ] Elegir licencia del proyecto.
- [ ] Definir política de ramas, revisiones y versiones.
- [ ] Definir hardware de referencia y metodología de rendimiento.

## Etapa 1 — Validación de plataforma

- [ ] Seleccionar versión objetivo de Fedora.
- [ ] Empaquetar y ejecutar niri en una sesión de prueba.
- [ ] Validar ventanas flotantes, workspaces, monitores y XWayland.
- [ ] Probar IPC y modelo de eventos de niri.
- [ ] Evaluar Guido frente a alternativas Rust para el Shell.
- [ ] Documentar compatibilidad de protocolos Wayland.

## Etapa 2 — Prototipo de escritorio

- [ ] Crear sesión Göll mínima.
- [ ] Implementar Compositor Bridge.
- [ ] Prototipar Panel y Dock.
- [ ] Probar launcher y notificaciones.
- [ ] Establecer tokens visuales y temas.

## Etapa 3 — Göll Window Chrome

- [ ] Prototipar decoración SSD real.
- [ ] Validar xdg-decoration y compatibilidad de aplicaciones.
- [ ] Evaluar si hace falta modificar niri.
- [ ] Implementar barra, título centrado y controles a la izquierda.
- [ ] Investigar minimización y restauración desde Dock.
- [ ] Validar esquinas redondeadas, sombras y HiDPI.

## Etapa 4 — Aplicaciones y servicios

- [ ] Seleccionar framework Rust para aplicaciones.
- [ ] Desarrollar Settings y herramientas básicas.
- [ ] Definir configuración del sistema y preferencias de usuario.
- [ ] Integrar energía, actualizaciones y notificaciones.

## Etapa 5 — Distribución

- [ ] Elegir estrategia de imagen y actualizaciones.
- [ ] Construir imagen instalable.
- [ ] Crear instalador y proceso de recuperación.
- [ ] Añadir pruebas automatizadas y CI.
- [ ] Definir proceso de publicación y soporte.

## Criterio de avance

Cada etapa debe producir artefactos reproducibles, pruebas y documentación de limitaciones antes de declarar completada la siguiente.
