# ADR 0004: Göll Window Chrome y decoración SSD

- Estado: Aceptada como objetivo; implementación pendiente
- Fecha: 2026-12-16

## Contexto

Göll requiere una decoración coherente entre aplicaciones: barra de título, título centrado, controles a la izquierda y esquinas redondeadas.

## Decisión

Definir Göll Window Chrome como sistema de decoración del lado del servidor (SSD). La experiencia visual acordada es:
- Título centrado geométricamente.
- Controles de ventana a la izquierda.
- Esquinas redondeadas.
- Ventanas flotantes por defecto.

## Condición técnica

No se considera demostrado que niri upstream implemente toda la funcionalidad SSD requerida. Antes de mantener un fork, se realizará una prueba técnica del protocolo xdg-decoration, renderizado de decoración, entrada, geometría y compatibilidad de aplicaciones.

## Consecuencias

- La barra SSD debe renderizarse dentro del compositor o en una arquitectura que realmente controle la decoración.
- Un proceso externo de Shell no debe presentarse como SSD nativa.
- Minimización requiere diseño e implementación explícitos; no se presupone que niri la proporcione como una función tradicional.
- La decisión de mantener un fork permanente queda condicionada al resultado de la prueba técnica.
