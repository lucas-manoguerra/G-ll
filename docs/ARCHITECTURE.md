# Arquitectura de Göll

## Estado

Documento de arquitectura inicial. Los componentes y límites descritos son objetivos de diseño; la implementación aún debe validarse mediante prototipos.

## Capas

### 1. Fedora Foundation

Proporciona kernel, systemd, controladores, bibliotecas del sistema, herramientas de bajo nivel y mecanismo de paquetes elegido por la distribución.

### 2. niri compositor

niri será el compositor Wayland. Göll utilizará su modelo de gestión de ventanas y sus interfaces soportadas. El comportamiento predeterminado de Göll será flotante mediante configuración y reglas verificadas contra la versión empaquetada.

Göll mantendrá una rama/fork solo para capacidades que requieran cambios dentro del compositor. La integración debe conservar una estrategia explícita de sincronización con upstream.

### 3. Göll Core

Responsabilidades previstas:
- Gestión y estado de sesión.
- Configuración del sistema y del usuario.
- Integración IPC con niri.
- Gestión de energía y dispositivos cuando no exista una interfaz del sistema adecuada.
- Actualizaciones y operaciones de distribución.

No todos estos elementos necesitan ser demonios independientes. Se priorizarán bibliotecas y procesos bajo demanda.

### 4. Göll Shell

Interfaz del escritorio: Panel, Dock, Launcher, notificaciones, menús y overlays. Guido es el candidato inicial para el Shell, sujeto a un prototipo real con niri, mediciones y revisión de mantenimiento.

### 5. Göll Applications

Aplicaciones propias como Settings, File Manager, System Monitor y Update Center. Todas deberán respetar el sistema de diseño. El framework de interfaz definitivo de estas aplicaciones sigue pendiente.

## Límites entre componentes

- El Shell no debe depender de detalles internos del compositor cuando exista IPC o protocolo soportado.
- Un módulo bridge encapsulará la comunicación con niri.
- La lógica de negocio no debe estar acoplada al renderizador.
- El compositor administra superficies, foco, geometría y composición.
- Las aplicaciones no deben asumir que todas las ventanas externas admiten las mismas capacidades de decoración.

## Integración con niri

Se prevé un componente `goll-compositor-bridge` para encapsular IPC y eventos. Debe separar conexión, consultas, acciones, estado y errores. La implementación deberá seguir la versión concreta de `niri_ipc` utilizada y sus garantías documentadas.

No se deben inventar eventos o acciones que no estén disponibles en la API upstream.

## Decoración de ventanas

El objetivo de producto es SSD: barra de título, título centrado, controles a la izquierda, bordes y esquinas redondeadas. La capacidad requiere investigación e implementación dentro del compositor; no debe confundirse el recorte de esquinas o los bordes existentes con una implementación SSD completa.

La compatibilidad con aplicaciones que no negocien `xdg-decoration`, aplicaciones XWayland y diálogos deberá definirse mediante políticas y pruebas.

## Dependencias y licencias

Antes de adoptar una dependencia se revisarán mantenimiento, licencia, actividad, compatibilidad con Wayland, consumo y seguridad. Las licencias y avisos de componentes de terceros deberán conservarse en el empaquetado.
