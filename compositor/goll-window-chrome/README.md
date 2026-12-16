# goll-window-chrome

Crate Rust independiente para modelar la geometría de Göll Window Chrome.

## Alcance de esta primera versión

- Geometría lógica pura, sin acceso a Wayland ni al renderer.
- Frame exterior que reserva espacio para la barra SSD sin alterar el tamaño solicitado al cliente.
- Barra de título, título centrado geométricamente y limitado para no invadir el grupo de controles.
- Hitboxes de los tres controles y región de arrastre.
- Fullscreen sin decoración.
- Conversión de rectángulos a píxeles físicos mediante redondeo de bordes.

## Fuera de alcance

- Renderizado, texto y temas.
- Despacho de eventos o acciones reales de ventana.
- Negociación xdg-decoration y políticas CSD/XWayland.
- Minimización y restauración desde el Dock.
- Integración o parche de niri.

Los valores por defecto son tokens iniciales de prototipo y no una API visual congelada.

## Verificación

Desde este directorio:

```sh
cargo test
```

El crate no declara dependencias externas y no utiliza GTK ni Libadwaita.
