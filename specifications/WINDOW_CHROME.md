# Especificación: Göll Window Chrome

## Objetivo

Proporcionar decoración de ventana coherente, dibujada por el compositor, con identidad visual Göll.

## Decisiones visuales

- Modo objetivo: SSD.
- Título: centrado respecto al ancho total de la ventana.
- Botones: izquierda.
- Orden: cerrar, minimizar, maximizar/restaurar.
- Esquinas: redondeadas.
- Altura inicial de barra: 40 unidades lógicas.
- Radio inicial: 12 unidades lógicas.
- Borde inicial: 1 unidad lógica.
- Tamaño visual inicial de botones: 12 unidades lógicas.
- Área interactiva objetivo: al menos 28 × 28 unidades lógicas.

Las medidas son valores iniciales de diseño, no constantes de protocolo.

## Comportamiento

- Cerrar: solicitar cierre de la ventana mediante el mecanismo del compositor.
- Minimizar: requiere estado explícito y restauración desde el Dock; queda sujeto a implementación.
- Maximizar/restaurar: alternar estado y conservar geometría previa.
- Doble clic en barra: maximizar/restaurar.
- Arrastrar barra: mover ventana.
- Gestos de redimensionamiento: respetar límites y restricciones de la ventana.
- Pantalla completa: ocultar decoración.
- Diálogos: aplicar política específica y evitar controles duplicados.

## Protocolo

Investigar e implementar la negociación `xdg-decoration-unstable-v1` en el compositor. La negociación no sustituye el renderizado, las zonas de interacción ni la gestión de geometría.

## Arquitectura

El renderer y el manejo de entrada SSD deben integrarse en el compositor. Las bibliotecas externas pueden compartir tokens, métricas y modelos de tema, pero una superficie Wayland independiente no equivale a una decoración SSD real.

## Compatibilidad

Definir y probar comportamiento para:
- Clientes Wayland que soporten xdg-decoration.
- Clientes Wayland que no lo soporten.
- Clientes que dibujen CSD.
- Aplicaciones XWayland.
- Diálogos modales, popups y ventanas transitorias.
- Ventanas maximizadas y de pantalla completa.

No se promete decoración idéntica para todas las aplicaciones hasta superar la matriz de compatibilidad.

## Accesibilidad y calidad

- Áreas de interacción suficientemente grandes.
- Estados hover, pressed, focused y disabled distinguibles.
- Contraste adecuado en temas claro y oscuro.
- Escalado HiDPI correcto.
- No depender exclusivamente del color para comunicar estados.
- No bloquear el renderizado al procesar acciones de ventana.
