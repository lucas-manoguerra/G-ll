# Especificación: Göll Window Chrome

- Estado: diseño aprobado; implementación pendiente
- Versión: 0.1
- Fecha: 2026-12-16

## 1. Objetivo

Göll Window Chrome define la decoración y la interacción de las ventanas de la sesión Göll. El objetivo es una experiencia consistente entre aplicaciones, gestionada por el compositor mediante decoración del lado del servidor (SSD).

## 2. Decisiones visuales

- Decoración: SSD como objetivo.
- Barra de título: título centrado geométricamente respecto de la ventana.
- Controles: alineados a la izquierda.
- Orden visual de controles: cerrar, minimizar, maximizar/restaurar.
- Esquinas: redondeadas.
- Tema: claro y oscuro, con preferencia de sistema.
- Escalado: unidades lógicas y soporte HiDPI.

## 3. Métricas iniciales de prototipo

Los siguientes valores son puntos de partida para pruebas, no valores finales inmutables:

| Propiedad | Valor inicial |
|---|---:|
| Altura de barra | 40 unidades lógicas |
| Radio de esquina | 12 unidades lógicas |
| Borde | 1 unidad lógica |
| Diámetro visual de control | 12 unidades lógicas |
| Separación visual entre controles | 8 unidades lógicas |
| Área interactiva mínima | 28 × 28 unidades lógicas |
| Margen horizontal | 16 unidades lógicas |

El título debe centrarse con respecto al ancho completo de la ventana. La distribución de controles a la izquierda no debe desplazar ópticamente el título.

## 4. Comportamiento

### Controles

- Cerrar: iniciar el flujo de cierre de la ventana, sin terminar directamente el proceso.
- Minimizar: ocultar la ventana conservando su estado y permitir restaurarla desde el Dock.
- Maximizar/restaurar: alternar entre geometría normal y maximizada.

La minimización no se considera disponible hasta que exista una implementación integrada y probada con niri y el Dock.

### Barra de título

- Arrastrar una zona libre de la barra mueve la ventana.
- Doble clic en la zona libre alterna maximización/restauración.
- Los controles tienen zonas de interacción independientes.
- La interacción debe respetar foco, captura de puntero y reglas de entrada de Wayland.

### Estados

- Activa.
- Inactiva.
- Hover.
- Presionada.
- Maximizada.
- Pantalla completa (decoración oculta según política).
- Diálogo/modal (reglas específicas).

## 5. Integración Wayland

Investigar e implementar, según corresponda:

- xdg-shell / xdg_toplevel.
- xdg-decoration-unstable-v1.
- Negociación del modo server-side.
- Configuración y geometría de ventana.
- Entrada de puntero y acciones de compositor.
- Compatibilidad con XWayland.

El protocolo xdg-decoration define negociación de modo; no define el diseño visual ni implementa por sí mismo los controles SSD.

## 6. Arquitectura de implementación

La decoración debe renderizarse en el compositor para ser SSD real. Una superficie layer-shell independiente puede dibujar una barra visual, pero no debe etiquetarse como decoración SSD nativa ni asumirse que se comporta como parte de la ventana.

Se separarán conceptualmente:

- Modelo de decoración y tokens visuales.
- Renderizado integrado en el compositor.
- Gestión de entrada y zonas interactivas.
- Estado de ventana.
- Políticas de compatibilidad por aplicación.

## 7. Compatibilidad

Probar, como mínimo:

- Aplicaciones Wayland que soportan xdg-decoration.
- Aplicaciones Wayland que dibujan CSD o ignoran la negociación.
- Aplicaciones XWayland.
- Diálogos transitorios y modales.
- Ventanas sin título o sin controles.
- Aplicaciones con restricciones de tamaño.
- Monitores con escalas diferentes.

No se garantiza decoración uniforme para todas las aplicaciones hasta completar estas pruebas.

## 8. Criterios de aceptación

- No aparecen barras de título duplicadas.
- El título permanece geométricamente centrado.
- Los controles no interceptan el arrastre de la barra.
- Mover y redimensionar no produce saltos.
- Maximizar/restaurar conserva geometría razonable.
- La minimización, si se implementa, se integra con Dock y restauración.
- Esquinas y sombras no recortan incorrectamente el contenido.
- La decoración se escala correctamente en HiDPI y multi-monitor.
- No se degrada la compatibilidad con Wayland/XWayland.
- El coste de renderizado se mide y documenta.

## 9. Riesgo y decisión sobre fork

No se presupone que niri upstream proporcione toda la funcionalidad SSD descrita. El primer entregable será una prueba técnica sobre una versión fijada de niri. Se evaluará primero una contribución upstream o una extensión mantenible. Un fork propio se adoptará únicamente si la integración requiere cambios internos no aceptables como extensión o contribución upstream y existe capacidad para mantenerlo.
