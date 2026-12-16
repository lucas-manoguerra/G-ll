# ADR 0003: Göll Window Chrome y decoración de ventanas

- Estado: accepted (objetivo de producto); implementación: proposed
- Fecha: 2026-12-16

## Contexto

Göll necesita una presentación coherente de las ventanas, independiente de la aplicación, con barra de título y controles gestionados por el compositor.

## Decisión de producto

- Objetivo: decoración del lado del servidor (SSD).
- Título centrado geométricamente.
- Controles de ventana a la izquierda.
- Esquinas redondeadas.
- Altura inicial propuesta de barra: 40 unidades lógicas.
- Radio inicial propuesto: 12 unidades lógicas.
- Borde inicial propuesto: 1 unidad lógica.
- Controles visuales: cerrar, minimizar y maximizar/restaurar.

## Decisión de implementación

La implementación SSD no se considera disponible por el mero hecho de habilitar preferencia por decoraciones del servidor, dibujar bordes o recortar esquinas. Se requiere verificar e implementar la negociación de xdg-decoration, renderizado dentro del compositor, geometría, entrada y estados de ventana.

Se investigará primero la capacidad actual de niri y se diseñará el parche mínimo necesario. El fork solo se mantendrá si las capacidades requeridas no pueden integrarse upstream o mediante interfaces externas soportadas.

## Consecuencias

- El renderer SSD debe integrarse con el ciclo de composición.
- Minimizar requiere un estado de ventana y un flujo de restauración definidos; no se asumirá que niri lo ofrece de forma nativa.
- Aplicaciones que no admitan SSD necesitan una política de compatibilidad.
- Las medidas indicadas son valores iniciales sujetos a prototipos y pruebas HiDPI.
