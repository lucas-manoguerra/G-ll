# ADR 0003: ventanas flotantes por defecto

- Estado: Aceptada
- Fecha: 2026-12-16

## Contexto

La experiencia de Göll requiere ventanas superpuestas, movibles y redimensionables como comportamiento habitual.

## Decisión

Configurar niri para abrir las ventanas en modo flotante por defecto, manteniendo la posibilidad de excepciones y las capacidades de workspaces del compositor.

## Consecuencias

- La configuración se probará contra la versión concreta de niri empaquetada.
- No se describirá niri como un compositor de arquitectura exclusivamente flotante.
- Se documentarán excepciones por aplicación cuando sean necesarias.
