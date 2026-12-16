# Göll

**Göll** es un proyecto de sistema operativo de escritorio basado en Fedora Linux, orientado a ofrecer una experiencia moderna, coherente y eficiente sobre Wayland.

El proyecto prioriza una identidad visual propia, ventanas flotantes, software propio escrito en Rust y una arquitectura modular. No utilizaremos GTK ni Libadwaita en los componentes desarrollados por Göll.

> **Estado del proyecto:** Göll está en desarrollo. Todavía no existe una imagen ISO instalable, un instalador ni una versión estable. Las instrucciones de este README permiten obtener el código fuente y seguir el desarrollo; no instalan todavía Göll como sistema operativo.

## Objetivos

- Construir una experiencia de escritorio propia sobre tecnologías Linux maduras.
- Utilizar niri como base del compositor Wayland mediante un fork de Göll pequeño y sincronizado con upstream.
- Ofrecer ventanas flotantes como comportamiento predeterminado.
- Desarrollar los componentes propios de Göll en Rust.
- Diseñar una interfaz visual unificada y libre de dependencias GTK/Libadwaita.
- Mantener un equilibrio entre calidad visual, rendimiento, accesibilidad y mantenibilidad.

## Arquitectura inicial

- **Base:** Fedora Linux (estrategia de imagen y actualización por definir).
- **Compositor:** fork propio de niri, manteniendo un conjunto reducido de cambios y seguimiento de upstream.
- **Shell:** implementación propia; Guido sigue en evaluación como tecnología candidata.
- **Ventanas:** flotantes por defecto mediante las capacidades y configuración de niri.
- **Decoración:** Göll Window Chrome, con SSD gestionada por el compositor, título centrado, controles a la izquierda y esquinas redondeadas.
- **Lenguaje de los componentes propios:** Rust.
- **Toolkit GTK/Libadwaita:** excluidos.

## Instalación

### Estado de la versión instalable

**Actualmente no es posible instalar Göll en una computadora como sistema operativo.** Aún estamos construyendo sus componentes fundamentales y no publicamos imágenes de instalación.

No descargues una ISO de terceros ni sigas instrucciones que indiquen que existe una imagen oficial de Göll. Tampoco recomendamos intentar instalar componentes incompletos sobre una instalación Fedora que uses a diario.

Cuando exista una versión instalable, esta sección se ampliará con el procedimiento oficial completo, incluyendo requisitos de hardware, descarga y verificación de la imagen, creación del medio USB, arranque, instalación, primer inicio y recuperación.

### Obtener el código fuente

Puedes descargar el repositorio para consultar la documentación y seguir el desarrollo.

**Requisitos:**
- Un equipo con conexión a Internet.
- Git instalado.
- Una terminal.

En Fedora, instala Git si todavía no está disponible:

```bash
sudo dnf install git
```

Clona el repositorio:

```bash
git clone https://github.com/lucas-manoguerra/G-ll.git
cd G-ll
```

Para actualizar tu copia local con los últimos cambios de la rama principal:

```bash
git switch main
git pull --ff-only origin main
```

Para consultar el estado del proyecto:

```bash
git status
git log -5 --oneline
```

En esta etapa, clonar el repositorio proporciona los archivos de documentación y especificaciones. Todavía no hay un comando de compilación o instalación del escritorio Göll porque el workspace Rust, el compositor integrado, el Shell y la imagen del sistema aún no están implementados.

### Instalación futura de Göll

El proceso de instalación oficial se documentará y probará antes de publicar la primera versión. Como mínimo, la guía incluirá:

1. **Comprobar compatibilidad:** arquitectura, procesador, memoria, gráficos, almacenamiento y dispositivos soportados.
2. **Obtener la imagen oficial:** enlace a la versión publicada y suma de verificación para comprobar su integridad.
3. **Preparar un USB de instalación:** instrucciones para Linux, Windows y macOS, indicando cómo identificar correctamente la unidad de destino.
4. **Iniciar el equipo desde el USB:** configuración de arranque y acceso al entorno de instalación.
5. **Instalar Göll:** selección del disco, particionado, zona horaria, idioma, usuario y opciones de instalación. Se advertirá claramente cuándo una operación borra datos.
6. **Primer inicio:** configuración inicial, creación o validación de usuario, red, actualizaciones y controladores.
7. **Verificar el sistema:** comprobar sesión Wayland, compositor, audio, red, gráficos, suspensión y dispositivos.
8. **Recuperación y mantenimiento:** restauración, rollback si la tecnología de imagen lo permite, actualización y resolución de problemas.

Los pasos, capturas y comandos definitivos se añadirán cuando el instalador y la imagen estén disponibles. No se publicarán comandos hipotéticos como si fueran un procedimiento funcional.

## Documentación

- [Visión del proyecto](docs/VISION.md)
- [Arquitectura](docs/ARCHITECTURE.md)
- [Hoja de ruta](docs/ROADMAP.md)
- [Guía de desarrollo](docs/DEVELOPMENT.md)
- [Contribución](CONTRIBUTING.md)
- [Decisiones de arquitectura](docs/decisions/)

## Estado actual

El repositorio se encuentra en fase inicial. No hay todavía una sesión Göll funcional ni componentes de escritorio implementados. La documentación registra las decisiones tomadas y distingue los objetivos de las capacidades ya verificadas.

## Desarrollo

La rama `main` es la rama canónica y recibe directamente los cambios del desarrollo principal del proyecto. Consulta [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) para el flujo de trabajo, validaciones y criterios de calidad.

## Participar

Consulta [CONTRIBUTING.md](CONTRIBUTING.md) antes de proponer cambios. Las decisiones estructurales deben documentarse mediante ADRs en `docs/decisions/`.

## Nombre

El nombre del proyecto es **Göll**. El repositorio conserva el identificador `G-ll`.
