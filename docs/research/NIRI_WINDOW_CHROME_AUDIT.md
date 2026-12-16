# Auditoría técnica: Göll Window Chrome sobre niri v26.04

- **Estado:** investigación de código; sin cambios en upstream ni parches locales.
- **Fecha:** 2026-12-16
- **Revisión auditada:** `8ed0da44d974c32c6877d2f4630c314da0717ecb`
- **Especificación relacionada:** [Göll Window Chrome](../../specifications/WINDOW_CHROME.md)
- **Integración fijada:** [upstream.toml](../../compositor/niri/upstream.toml)

## Alcance

Se inspeccionaron los manejadores de xdg-shell y xdg-decoration, el modelo de ventanas, el espacio flotante, los grabs de movimiento/redimensionado y el elemento de renderizado de bordes de la revisión fijada de niri.

Esta auditoría no sustituye una compilación ni una prueba de sesión. No se ha creado un checkout compilable de niri en este trabajo y no se afirma que el código haya sido ejecutado.

## Hallazgos

### 1. La negociación SSD ya existe, pero no implementa una decoración completa

En `src/handlers/xdg_shell.rs`, niri implementa `XdgDecorationHandler`:

- `new_decoration` inicializa el modo solicitado como `ServerSide`.
- `request_mode` conserva el modo solicitado por el cliente y programa el configure correspondiente.
- `unset_mode` vuelve a establecer `ServerSide`.

El propio comentario de niri aclara que ocultaría el global si quisiera CSD. Este manejador administra el protocolo y el estado de negociación; no dibuja una barra de título ni crea botones de ventana.

**Consecuencia para Göll:** no alcanza con activar o forzar `xdg-decoration-unstable-v1`. La decoración Göll requiere una implementación de renderizado y entrada integrada al ciclo de ventanas del compositor.

### 2. Hay infraestructura gráfica reutilizable, pero no equivale a Window Chrome

`src/render_helpers/border.rs` define `BorderRenderElement`, un elemento GPU que ya maneja geometría, ancho de borde, gradientes y radios de esquina.

El layout de niri se compone de elementos de ventana/tile; el espacio flotante está implementado en `src/layout/floating.rs`. Esta infraestructura es un punto de partida útil para integrar el contorno y el recorte redondeado.

No se identificó en los archivos inspeccionados un elemento de barra de título de ventana que dibuje el título y los tres controles de Göll. El elemento de borde por sí solo no resuelve texto, botones, áreas de hit-test ni sus estados visuales.

**Consecuencia para Göll:** diseñar un elemento de decoración de ventana propio, integrado en la composición de los elementos de ventana, en lugar de intentar convertir el borde existente en una barra completa.

### 3. El compositor ya tiene primitivas de movimiento y redimensionado

- `src/handlers/xdg_shell.rs` valida los seriales y el cliente de origen de las peticiones `move_request` y `resize_request`.
- `src/input/move_grab.rs` implementa un grab de movimiento interactivo.
- `src/input/resize_grab.rs` implementa el grab de redimensionado.
- `src/layout/floating.rs` mantiene posición, tamaño y límites de visibilidad de ventanas flotantes.

Estas piezas ofrecen lógica que puede reutilizarse, pero la barra SSD de Göll tendrá que iniciar la interacción desde eventos de puntero del propio compositor. Los botones de la barra no deben depender de que una aplicación cliente envíe una petición xdg-shell.

### 4. Minimizar no debe confundirse con maximizar

El flujo inspeccionado tiene estados y acciones para maximización y redimensionado. No se encontró en esta auditoría un mecanismo de minimización/restauración de ventana que satisfaga la especificación de Göll y que esté integrado con un Dock.

**Consecuencia para Göll:** minimizar permanece fuera del primer prototipo. Requiere una decisión de modelo de estado y un contrato de integración con Dock/Compositor Bridge antes de implementarse.

### 5. Compatibilidad de clientes

El manejador de xdg-decoration respeta el modo pedido por el cliente, en vez de forzar siempre SSD. El comentario cita expresamente una compatibilidad histórica de SDL.

Esto es una advertencia importante: cambiar la negociación indiscriminadamente puede romper clientes. La política Göll deberá tratar por separado clientes xdg-decoration, clientes CSD que no negocian ese protocolo, XWayland, diálogos y ventanas transitorias.

## Arquitectura propuesta para el prototipo

El primer prototipo debe ser vertical y pequeño:

1. **Modelo de decoración por ventana:** geometría exterior, geometría de contenido, altura de barra, radio, borde, título y estado activo/inactivo.
2. **Elemento de renderizado compositor-side:** dibujar fondo de barra, borde y radios mediante la infraestructura de renderizado existente; incorporar texto y controles mediante una ruta de renderizado compatible con el stack de niri.
3. **Geometría y hit-testing:** definir regiones independientes para cerrar, maximizar/restaurar y arrastrar; excluir los botones de la región de arrastre.
4. **Entrada:** iniciar movimiento desde la región libre de la barra y reutilizar la lógica de grabs existente cuando sea correcto; enviar maximizar/restaurar mediante acciones internas del compositor.
5. **Política de decoración:** decidir por tipo de cliente y ventana si Göll dibuja SSD, respeta CSD o aplica una excepción.
6. **Pruebas:** ventana Wayland simple, cliente con xdg-decoration, cliente CSD, diálogo transitorio, XWayland, maximizada, fullscreen, HiDPI y dos monitores.

### Orden recomendado de implementación

- **Fase A:** barra estática en una ventana flotante, título centrado geométricamente, sin controles interactivos.
- **Fase B:** hit-testing y arrastre de barra; botones de cerrar y maximizar/restaurar.
- **Fase C:** esquinas redondeadas, clipping, foco, fullscreen y excepciones CSD.
- **Fase D:** política de compatibilidad, XWayland y matriz multi-monitor/HiDPI.
- **Fase E:** minimizar/restaurar solo después de definir e integrar el contrato con Dock.

## Decisión técnica provisional

La auditoría confirma que la integración debe tocar el camino interno de renderizado y entrada de ventanas de niri. No es una extensión layer-shell y no se resuelve con un cambio aislado del modo xdg-decoration.

Todavía no se recomienda crear un parche de código: primero hay que cerrar el diseño de los límites entre el tile/ventana y el elemento de decoración, y verificar las APIs de texto y composición exactas de esta revisión. El siguiente entregable técnico será un diseño de interfaces y una prueba estática de la barra, sin controles ni cambios en el protocolo.

Si esa prueba exige una modificación interna grande o una nueva capa de abstracción difícil de mantener como parche, se reevaluará la estrategia de integración antes de aumentar la serie local.

### 6. Contrato real de hit-testing y entrega de eventos

La revisión fijada también confirma el límite exacto entre layout y entrega de entrada:

- `HitType` está definido en `src/layout/mod.rs` y solo tiene dos variantes: `Input { win_pos }` y `Activate { is_tab_indicator }`.
- `HitType::to_activate()` convierte una entrada de cliente en activación, pero no representa controles del compositor.
- En `src/niri.rs`, el adaptador `mapped_hit_data` busca una superficie Wayland únicamente para `HitType::Input`. Los demás hits no se convierten en una superficie cliente.
- `Tile::hit()` actualmente comprueba primero la región de entrada del cliente y después la región de activación del tile. No existe una región semántica para botones ni para arrastre SSD.

**Consecuencia para Göll:** no basta con dibujar hitboxes en `Tile`. La integración de entrada necesita un resultado tipado para Chrome y una ruta explícita de despacho de eventos de compositor antes de que un clic se convierta en un evento Wayland del cliente. Debe revisarse el ciclo completo de pointer motion/button, focus-follows-mouse, grabs, cursor y doble clic. Los controles nunca deben recibir eventos de la superficie cliente, y la barra arrastrable debe iniciar el movimiento mediante una operación interna de niri.

### 7. Reutilización del crate geométrico en el checkout upstream

El crate `compositor/goll-window-chrome` no forma parte del repositorio upstream de niri. Una dependencia Cargo con ruta relativa directa no funcionaría en un checkout limpio creado desde el SHA fijado. La preparación de fuente deberá copiar explícitamente el crate al árbol temporal de niri antes de aplicar los parches, o bien el parche deberá incorporar una implementación interna equivalente. La primera opción mantiene una única fuente de verdad en Göll y evita duplicar la geometría.

Esta preparación debe ser reproducible tanto localmente como en CI y no debe alterar el checkout upstream original ni requerir un fork.
