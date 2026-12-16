# Especificación: integración con niri

## Objetivo

Integrar Göll con niri como compositor Wayland, manteniendo el acoplamiento bajo y priorizando las interfaces upstream soportadas.

## Modelo de ventanas

Las ventanas se abrirán flotantes por defecto mediante una regla global equivalente a `open-floating true`, validada contra la versión de niri empaquetada. Las excepciones por aplicación se documentarán y probarán.

## IPC bridge

Nombre propuesto: `goll-compositor-bridge`.

Responsabilidades:
- Resolver la conexión IPC de la sesión.
- Consultar el estado expuesto por niri.
- Consumir el flujo de eventos soportado.
- Enviar acciones permitidas por la API.
- Convertir respuestas a tipos internos estables.
- Gestionar desconexiones, errores y reinicios.

La implementación debe usar la versión de `niri_ipc` compatible con el niri fijado. Las conexiones para eventos y solicitudes se administrarán según el contrato real de esa versión. No se codificarán nombres de eventos, campos JSON o comandos basados únicamente en ejemplos antiguos.

## Shell y layer-shell

Antes de adoptar Guido se validará:
- Compatibilidad del compositor con los protocolos layer-shell requeridos.
- Creación y destrucción de superficies.
- Zonas exclusivas del Panel y Dock.
- Orden de capas y overlays.
- Multi-monitor y escalado.
- Foco e interacción de teclado.
- Suspensión, reanudación y reconexión.

## Fork y upstream

El repositorio de Göll no copiará el código de niri hasta definir una estrategia de sincronización y revisar sus términos de licencia. Si se necesita un fork:
- Registrar el commit upstream base.
- Mantener los parches pequeños y separados por funcionalidad.
- Automatizar pruebas de compilación.
- Documentar el procedimiento de rebase.
- Revisar cada actualización upstream antes de integrarla.

## Pruebas mínimas

- Abrir, enfocar y cerrar ventanas.
- Flotar y alternar geometría.
- Cambiar workspaces.
- Conectar y desconectar monitores.
- Reiniciar el compositor y recuperar la sesión.
- Verificar que el bridge no consuma CPU de forma activa cuando no hay eventos.
