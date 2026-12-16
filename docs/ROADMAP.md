# Hoja de ruta

La hoja de ruta expresa orden de investigación y desarrollo, no fechas ni promesas de entrega. La meta es alcanzar una distribución completa, instalable, estable y validada; solo entonces el trabajo ordinario pasará a mantenimiento y evolución controlada.

## Etapa 0 — Fundamentos

- [x] Crear repositorio público.
- [x] Registrar visión y decisiones iniciales.
- [x] Definir `main` como rama canónica de desarrollo.
- [ ] Elegir licencia del proyecto.
- [ ] Definir hardware de referencia y metodología de rendimiento.
- [ ] Establecer políticas de seguridad, versiones y soporte.

## Etapa 1 — Validación de plataforma

- [x] Seleccionar Fedora bootc como modelo de prototipado del sistema basado en imágenes.
- [ ] Confirmar versión Fedora de lanzamiento al congelar la primera imagen estable.
- [x] Definir integración de niri upstream con commit fijado y parches locales.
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

- [ ] Integrar niri upstream fijado y preparar el flujo reproducible de parches.
- [ ] Prototipar y validar decoración SSD real.
- [ ] Validar xdg-decoration y compatibilidad de aplicaciones.
- [ ] Implementar barra, título centrado y controles a la izquierda.
- [ ] Investigar minimización y restauración desde Dock.
- [ ] Validar esquinas redondeadas, sombras y HiDPI.

## Etapa 4 — Aplicaciones y servicios

- [ ] Seleccionar framework Rust para aplicaciones.
- [ ] Desarrollar Settings y herramientas básicas.
- [ ] Definir configuración del sistema y preferencias de usuario.
- [ ] Integrar energía, actualizaciones y notificaciones.
- [ ] Completar accesibilidad, internacionalización y compatibilidad.

## Etapa 5 — Distribución

- [x] Definir bootc como estrategia inicial de imagen y actualizaciones.
- [ ] Construir una primera imagen Göll reproducible.
- [ ] Definir firma, procedencia y registro de imágenes.
- [ ] Construir imagen instalable.
- [ ] Crear instalador y proceso de recuperación.
- [ ] Añadir CI, pruebas automatizadas y análisis de seguridad.
- [ ] Definir proceso de publicación, soporte y rollback.
- [ ] Validar instalación, actualización, recuperación y uso diario en hardware de referencia.

## Etapa 6 — Producto terminado

- [ ] Completar todos los criterios de aceptación de los subsistemas.
- [ ] Publicar una versión estable con notas de versión y matriz de hardware.
- [ ] Verificar que no existan bloqueantes conocidos de instalación, actualización, sesión o pérdida de datos.
- [ ] Establecer política de mantenimiento y ciclo de actualizaciones.

## Criterio de avance

Cada etapa debe producir artefactos reproducibles, pruebas y documentación de limitaciones antes de declarar completada la siguiente. No se declarará terminado Göll por tener una interfaz visual funcional: también deben estar resueltos instalación, actualización, seguridad, recuperación, accesibilidad y soporte de hardware.
