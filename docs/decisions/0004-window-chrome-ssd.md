# ADR 0004: Göll Window Chrome y decoración SSD

- Estado: Aceptada; implementación pendiente
- Fecha: 2026-12-16

## Contexto

Göll requiere una decoración coherente entre aplicaciones: barra de título, título centrado, controles a la izquierda y esquinas redondeadas.

## Decisión

Definir Göll Window Chrome como sistema de decoración del lado del servidor (SSD), integrado en el compositor niri mantenido por Göll. La experiencia visual acordada es:

- Título centrado geométricamente.
- Controles de ventana a la izquierda.
- Esquinas redondeadas.
- Ventanas flotantes por defecto.

Göll mantendrá un fork propio de niri para controlar la implementación y evolución de las capacidades específicas que necesita. El fork se mantendrá reducido y sincronizado con upstream.

## Condición técnica

La implementación deberá respetar los protocolos aplicables y probar la negociación xdg-decoration, renderizado de decoración, entrada, geometría y compatibilidad de aplicaciones. El protocolo xdg-decoration define negociación de modo; no define el diseño visual ni implementa por sí mismo los controles SSD.

## Consecuencias

- La barra SSD debe renderizarse dentro del compositor o en una arquitectura que realmente controle la decoración.
- Un proceso externo de Shell no debe presentarse como SSD nativa.
- Minimización requiere diseño e implementación explícitos; no se presupone que niri la proporcione como una función tradicional.
- Los cambios generales que puedan beneficiar a upstream se propondrán upstream cuando sea viable.
- Las divergencias específicas de Göll deberán documentarse y cubrirse con pruebas.
