# Hoja de ruta

La hoja de ruta describe objetivos y dependencias, no fechas comprometidas.

## Fase 0 — Fundación del proyecto

- [x] Crear repositorio público.
- [x] Definir las primeras decisiones de producto.
- [ ] Consolidar documentación y ADR.
- [ ] Definir licencia del proyecto.
- [ ] Establecer política de ramas, revisiones y CI.

## Fase 1 — Validación de plataforma

- [ ] Seleccionar versión de Fedora y estrategia de imagen.
- [ ] Fijar versión de niri para el prototipo.
- [ ] Construir sesión de desarrollo reproducible.
- [ ] Validar ventanas flotantes, workspaces, monitores e input.
- [ ] Verificar protocolos layer-shell requeridos por el Shell.
- [ ] Documentar limitaciones upstream.

## Fase 2 — Integración con niri

- [ ] Crear prototipo de goll-compositor-bridge.
- [ ] Implementar consulta de estado mediante APIs soportadas.
- [ ] Implementar suscripción a eventos.
- [ ] Añadir pruebas de reconexión y errores.
- [ ] Determinar alcance mínimo del fork.

## Fase 3 — Shell

- [ ] Prototipo de Guido sobre niri.
- [ ] Panel y Dock.
- [ ] Launcher.
- [ ] Notificaciones y menús.
- [ ] Multi-monitor, HiDPI y temas.
- [ ] Medición de memoria, GPU y frame pacing.

## Fase 4 — Window Chrome

- [ ] Investigar el estado de xdg-decoration en niri.
- [ ] Diseñar el parche mínimo para SSD.
- [ ] Implementar barra, título y controles.
- [ ] Integrar movimiento y redimensionamiento.
- [ ] Definir minimización y restauración.
- [ ] Probar Wayland y XWayland.
- [ ] Mantener parches pequeños y documentados.

## Fase 5 — Aplicaciones y sistema

- [ ] Seleccionar framework Rust para aplicaciones.
- [ ] Settings.
- [ ] File Manager.
- [ ] System Monitor.
- [ ] Update Center.
- [ ] Integración de configuración y temas.

## Fase 6 — Distribución

- [ ] Decidir estrategia inmutable/transaccional.
- [ ] Construcción reproducible de imágenes.
- [ ] Instalador.
- [ ] Actualizaciones y rollback.
- [ ] Firma y publicación de artefactos.
- [ ] Pruebas de instalación y recuperación.

## Calidad y rendimiento

Cada objetivo de rendimiento deberá tener hardware de referencia, procedimiento, herramientas, número de repeticiones y umbrales de aceptación. No se fijan todavía compromisos numéricos.
