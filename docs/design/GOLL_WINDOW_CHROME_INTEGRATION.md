# Diseño de interfaces: Göll Window Chrome sobre niri

- **Estado:** diseño técnico propuesto para el primer prototipo.
- **Fecha:** 2026-12-16
- **Upstream:** niri v26.04, commit `8ed0da44d974c32c6877d2f4630c314da0717ecb`
- **Especificación visual:** [WINDOW_CHROME.md](../../specifications/WINDOW_CHROME.md)
- **Auditoría:** [NIRI_WINDOW_CHROME_AUDIT.md](NIRI_WINDOW_CHROME_AUDIT.md)

Este documento define responsabilidades e interfaces conceptuales. Los nombres de tipos que siguen son nombres de diseño, no APIs existentes de niri ni código compilable.

## 1. Restricción arquitectónica encontrada

En esta revisión de niri, `Tile<W>` es el contenedor visual y de interacción de una ventana. Su tamaño de tile se calcula a partir del tamaño de la ventana y el borde; `window_loc()` centra la geometría visual de la superficie dentro del tile. `hit()` distingue la región de entrada de la aplicación de la región de activación del tile. `render_inner()` dibuja la superficie, bordes, foco y sombras.

Una barra SSD añade un área visual e interactiva que no pertenece a la superficie cliente. Si se añade solo durante el render:

- la barra puede quedar fuera del área que el layout reserva;
- el hit-test no tendrá una región específica para controles y arrastre;
- el contenido y las coordenadas de la aplicación pueden quedar desplazados o solapados;
- el tamaño comunicado por IPC puede dejar de representar claramente el tile y la superficie;
- maximización, fullscreen, animaciones y popups pueden calcular geometrías incompatibles.

Por ello, la decoración debe formar parte de la geometría de Tile, no ser un overlay de Shell independiente.

## 2. Modelo conceptual

### 2.1 WindowChromeMetrics

Valores lógicos, convertidos y redondeados a píxeles físicos en el límite de renderizado:

| Campo | Valor inicial |
|---|---:|
| titlebar_height | 40 |
| corner_radius | 12 |
| border_width | 1 |
| control_diameter | 12 |
| control_hit_size | 28 |
| control_gap | 8 |
| horizontal_padding | 16 |

Las métricas son tokens de prototipo, no constantes incrustadas en el código de layout. La escala de salida debe aplicarse exactamente una vez.

### 2.2 WindowChromeState

Estado derivado del ciclo de vida real de la ventana:

- título actual;
- activa/inactiva y urgente;
- normal/maximizada/fullscreen;
- modo de decoración seleccionado;
- reglas de compatibilidad;
- hover y pressed del control bajo el puntero.

No duplicar el estado de maximización ni inventar un segundo ciclo de vida: el modelo de Chrome debe consultar el estado autoritativo de niri.

### 2.3 WindowChromeGeometry

Geometría calculada por ventana:

- `frame_rect`: rectángulo exterior administrado por el compositor;
- `client_geometry`: geometría Wayland del contenido;
- `titlebar_rect`: barra de título;
- `content_rect`: región del contenido dentro del frame;
- `control_rects`: hitboxes de los controles;
- `drag_rects`: regiones libres que permiten arrastrar.

El título se centra respecto de `frame_rect`, no respecto del espacio que queda después de reservar los botones. El algoritmo debe limitar el ancho del título para no invadir el grupo de controles ni el margen derecho simétrico.

## 3. Separación de responsabilidades

### A. ChromeLayout

Responsabilidad: calcular geometría exterior, contenido y regiones interactivas.

Entradas:
- tamaño de ventana esperado/actual;
- modo de tamaño;
- métricas Chrome;
- escala de salida;
- política de decoración.

Salidas:
- tamaño exterior del tile;
- offset de la superficie cliente;
- rectángulos de barra, controles y arrastre.

Regla: fullscreen no añade altura ni controles. Maximizada conserva SSD según política y respeta los límites de pantalla. El layout sigue siendo responsable de reservar el espacio exterior completo.

### B. ChromeRenderer

Responsabilidad: producir elementos de renderizado compositor-side para la barra.

Orden conceptual de composición:
1. sombra exterior;
2. fondo y borde del frame;
3. superficie de la aplicación, recortada al área cliente;
4. barra de título y texto;
5. controles y estados hover/pressed;
6. foco/overlays según las reglas de composición de niri.

El orden final debe respetar la oclusión, el daño parcial, las animaciones y los snapshots de cierre/redimensionado de niri.

El primer prototipo dibuja una barra estática y el título. No incluye controles interactivos ni minimización.

### C. ChromeInput

Responsabilidad: convertir coordenadas de puntero en una intención tipada:

- `Close`
- `Minimize` (reservado; deshabilitado hasta integrar Dock)
- `ToggleMaximize`
- `BeginMove`
- `None`

Los hitboxes se calculan con la misma instancia de `WindowChromeGeometry` usada por el renderizador. No duplicar fórmulas de posición entre render y entrada.

Las zonas de control tienen prioridad sobre `drag_rects`. Solo una zona libre de la barra puede iniciar movimiento o doble clic. El contenido cliente sigue recibiendo eventos exclusivamente dentro de su región de entrada.

### D. ChromePolicy

Responsabilidad: decidir si una ventana recibe SSD Göll, conserva CSD o usa una excepción.

La política debe distinguir al menos:
- xdg-toplevel con xdg-decoration;
- cliente CSD que no negocia xdg-decoration;
- XWayland;
- diálogo/transient/modal;
- fullscreen;
- ventanas sin título o con reglas especiales.

No forzar un modo de decoración en el manejador de protocolo sin pruebas de compatibilidad. El comportamiento de SDL documentado por niri demuestra que el orden de negociación importa.

## 4. Integración propuesta en niri

Los puntos de integración que deben comprobarse durante la implementación:

1. **Tile sizing:** incorporar las métricas del frame al cálculo de tamaño exterior, sin alterar el tamaño solicitado a la superficie cliente.
2. **Window offset:** sustituir el centrado simétrico actual cuando hay una barra SSD; el contenido debe comenzar debajo de la barra y mantener el ancho de cliente correcto.
3. **IPC/layout reporting:** conservar la distinción entre tile/frame y tamaño de ventana cliente. No cambiar semántica pública de IPC sin justificarlo.
4. **Rendering:** añadir elementos de Chrome al conjunto de elementos de Tile para que participen en damage tracking, snapshots, animaciones y captura.
5. **Hit testing:** extender el resultado de hit-test para distinguir controles, barra arrastrable, superficie cliente y área de activación.
6. **Pointer dispatch:** consumir los eventos de Chrome en el compositor y reutilizar las operaciones de layout existentes para mover, cerrar y maximizar.
7. **Window rules/config:** añadir una política por defecto para Göll sin eliminar la configuración de niri que sea necesaria para compatibilidad.

La implementación debe inspeccionar todos los consumidores de `tile_size()`, `window_loc()`, `buf_loc()`, `hit()` y `ipc_layout_template()` antes de modificar cualquiera de ellos.

## 5. Texto y restricciones de dependencias

La revisión upstream declara dependencias `pango` y `pangocairo`, pero esto no autoriza a introducir GTK en Göll. GTK y Libadwaita siguen prohibidos para componentes propios.

Antes de escoger la ruta de texto hay que verificar si las dependencias de texto existentes pueden renderizar a una textura compatible con el renderer de niri sin introducir GTK. Si no, evaluar una biblioteca de texto Rust independiente y medir su coste. No incorporar una segunda pila tipográfica hasta demostrar que la existente no sirve.

## 5.1 Ruta de texto y textura ya verificada en niri

La inspección de niri v26.04 confirma que no hace falta incorporar GTK ni otra pila tipográfica para el primer prototipo:

- `pangocairo` y `pango` ya se utilizan en `src/ui/hotkey_overlay.rs`, `src/ui/mru.rs`, `src/ui/screenshot_ui.rs`, `src/ui/exit_confirm_dialog.rs` y `src/ui/config_error_notification.rs`.
- `hotkey_overlay.rs` rasteriza texto y fondos con Cairo `ImageSurface` en formato ARGB32.
- El resultado se importa a una textura mediante `TextureBuffer::from_memory` con `Fourcc::Argb8888` y se representa con `TextureRenderElement<GlesTexture>`.
- Esta ruta ya usa el renderer GLES de niri y no depende de GTK/Libadwaita.

Por tanto, el prototipo de Chrome debe reutilizar PangoCairo + Cairo + `TextureBuffer`. El trabajo pendiente es encapsular la rasterización y la caché por ventana/estado (título, foco, escala y tema), e integrar el elemento de textura en `TileRenderElement`. No rasterizar texto en cada frame. Debe revisarse el ciclo de vida de la textura cuando cambien título, escala, renderer o estado visual.

## 5.2 Consecuencias para el renderer de Chrome

- Fondo, borde y controles pueden dibujarse en la misma superficie Cairo del título, o dividirse si el daño parcial y las transiciones requieren capas independientes.
- El texto debe centrarse sobre el ancho total del frame y recortarse al área segura entre márgenes simétricos; no centrarlo en el espacio restante a la derecha de los botones.
- La textura debe respetar la escala fraccionaria de salida y los límites físicos calculados por `WindowChromeGeometry`.
- La superficie cliente conserva su propio render y clipping. La textura de Chrome no debe modificar el buffer, input region ni tamaño solicitado por la aplicación.

## 6. Primer prototipo estático

Alcance:
- una ventana flotante Wayland;
- frame y barra de 40 logical units;
- título centrado geométricamente;
- color diferenciado para ventana activa/inactiva;
- sin botones operativos;
- sin minimización;
- sin forzar SSD a todos los clientes.

Criterios de salida:
- la barra está dentro del frame y no se superpone al contenido;
- el tamaño cliente solicitado no cambia por añadir decoración;
- maximizar y fullscreen no dejan una barra residual;
- no hay doble barra para el caso de prueba elegido;
- el daño parcial y el redimensionado no dejan artefactos;
- HiDPI no genera desfase entre frame y superficie.

La prueba debe ejecutarse en una sesión niri compilada desde el commit fijado. Una captura estática o un mock no demuestra integración funcional.

## 7. Decisión de implementación

No se debe comenzar modificando solo `render_inner()`. La geometría del frame, el offset del cliente y el hit-test forman un único contrato.

El primer cambio de código debe ser un parche pequeño que introduzca el modelo de geometría y su integración con Tile, acompañado de pruebas unitarias puras de:
- frame/content rect;
- centrado del título y límites de ancho;
- hitboxes sin solapamiento;
- conversión lógica/física en escalas 1.0, 1.25, 1.5 y 2.0;
- fullscreen y maximizada.

Después de esas pruebas se implementará el renderizado estático. Si los cambios necesarios atraviesan demasiadas abstracciones internas, se detendrá el trabajo y se reevaluará la estrategia de mantener parches locales frente a una contribución upstream.


## 8. Estado del primer modelo geométrico

Se añadió el crate independiente [goll-window-chrome](../../compositor/goll-window-chrome/), con geometría lógica pura y sin dependencias externas. Incluye:

- cálculo de frame exterior y rectángulo cliente conservando el tamaño cliente;
- barra y área de título centrada con margen seguro simétrico;
- hitboxes de cerrar, minimizar y maximizar/restaurar;
- hit-test con prioridad de controles sobre arrastre;
- fullscreen sin decoración y geometría SSD para normal/maximizada;
- conversión a píxeles físicos redondeando los bordes.

Este crate **no está integrado en niri** y no demuestra todavía renderizado, interacción real, compatibilidad de protocolos ni comportamiento en una sesión Wayland. La minimización está representada solo como hit target geométrico; no debe activarse hasta implementar Dock y restauración.

Un workflow de GitHub Actions ejecuta `cargo test --all-targets` para cambios del crate en `main`. El resultado de CI debe comprobarse antes de considerar validada esta primera iteración.

## 9. Contrato de entrada y empaquetado del modelo

La revisión de `src/layout/mod.rs` confirma que `HitType` solo representa `Input` y `Activate`. Además, `src/niri.rs::mapped_hit_data` busca una superficie cliente únicamente para `Input`. Por tanto, los controles SSD no deben modelarse como eventos del cliente ni como simples hits de activación.

La integración de entrada deberá introducir un resultado semántico de Chrome y despacharlo dentro del compositor antes de construir el foco de superficie Wayland. El trabajo incluye revisar conjuntamente movimiento del puntero, botones, focus-follows-mouse, grabs, cursor y doble clic. El área libre de la barra inicia el movimiento con la lógica interna existente; los hitboxes de botones consumen el evento y no lo propagan al cliente.

El crate `goll-window-chrome` vive en el repositorio Göll, fuera del árbol upstream fijado. Para reutilizarlo sin duplicar geometría, `prepare-source.sh` tendrá que copiar el crate al checkout temporal de niri antes de aplicar los parches locales. El parche Cargo utilizará esa ruta interna, de modo que el proceso sea reproducible en CI y no dependa de un fork ni de rutas absolutas locales.

Este requisito de preparación debe resolverse antes de que un parche de Tile pueda compilar desde un checkout limpio. La serie local seguirá vacía hasta que el parche cubra geometría, renderizado y entrada de forma coherente.
