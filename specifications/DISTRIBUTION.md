# Arquitectura de distribución de Göll

## Estado

Especificación inicial para prototipado. El modelo de sistema basado en Fedora bootc está aceptado para evaluación práctica; la composición de paquetes, el instalador y la publicación siguen pendientes.

## Objetivos

- Producir imágenes de sistema reproducibles y trazables.
- Mantener una base Fedora soportada.
- Entregar compositor, Shell y servicios de Göll como un conjunto coherente.
- Permitir actualizaciones transaccionales y recuperación a un despliegue anterior.
- Separar el sistema operativo de las aplicaciones y los datos del usuario.
- No presentar una imagen de desarrollo como una versión instalable y soportada.

## Modelo de sistema

Göll utilizará Fedora bootc como base de prototipado. La imagen OCI resultante representará el sistema operativo completo.

La imagen deberá contener, a medida que estén implementados:
- Kernel, firmware y componentes de plataforma proporcionados por Fedora.
- systemd y servicios base necesarios.
- Sesión Wayland y compositor niri integrado por Göll.
- Componentes del Shell y servicios propios de Göll.
- Configuración predeterminada y políticas del sistema.
- Herramientas de actualización y diagnóstico necesarias para operar la distribución.

La lista definitiva de paquetes se construirá y validará por etapas; esta especificación no presupone que dichos componentes ya existan.

## Separación de responsabilidades

| Área | Responsabilidad |
|---|---|
| Imagen base | Sistema operativo, compositor, Shell, servicios y configuración predeterminada |
| Aplicaciones | Aplicaciones de usuario, preferentemente Flatpak cuando sea adecuado |
| Desarrollo | Toolbx/Podman u otros entornos aislados; evitar modificar el host |
| Datos de usuario | Directorios persistentes y configuración personal |
| Actualizaciones | Obtener, validar y preparar una nueva imagen del sistema |
| Recuperación | Volver a un despliegue anterior y restaurar datos desde copias de seguridad |

El sistema deberá mantener clara la diferencia entre el contenido versionado de la imagen y los datos persistentes. El rollback del sistema no sustituye una copia de seguridad de los datos personales.

## Estructura prevista del repositorio

~~~text
distribution/
├── image/
│   ├── Containerfile
│   ├── packages/
│   └── config/
├── installer/
├── release/
└── tests/
~~~

Esta estructura es el destino de implementación, no una afirmación de que esos archivos ya existan. Se incorporará el scaffolding ejecutable cuando se haya definido el primer conjunto de paquetes y se pueda construir una imagen real.

## Composición de imágenes

- Partir de una imagen Fedora bootc soportada.
- Mantener la selección de paquetes en archivos revisables.
- Fijar la versión mayor de Fedora durante cada ciclo de desarrollo.
- Registrar el digest de la imagen base y el commit del repositorio que produjo cada artefacto.
- Evitar descargas arbitrarias o scripts opacos durante el arranque.
- Mantener secretos, credenciales y datos personales fuera de la imagen.
- No incluir configuraciones específicas de una máquina en la imagen genérica.
- Ejecutar validaciones de composición y arranque antes de publicar.

La etiqueta de una imagen facilita su identificación, pero el digest es la referencia exacta e inmutable que debe registrarse para trazabilidad.

## Actualizaciones

El sistema consultará un registro de imágenes administrado por Göll. Una publicación deberá:
1. Construirse desde una revisión identificada.
2. Superar pruebas de integridad, instalación y arranque.
3. Ser firmada y acompañada por metadatos de publicación.
4. Publicarse en un canal de actualización definido.
5. Prepararse en el dispositivo como un nuevo despliegue.
6. Aplicarse en el siguiente arranque.
7. Mantener disponible un despliegue anterior funcional.

Los canales stable, testing y development se definirán antes de abrir las actualizaciones públicas. Los equipos de usuario final no deberán seguir automáticamente imágenes de desarrollo.

## Recuperación

La política de recuperación cubrirá al menos:
- Selección del despliegue anterior desde el menú de arranque.
- Rollback controlado mediante bootc.
- Diagnóstico de fallos de arranque y actualización.
- Protección y restauración independiente de los datos personales.
- Migraciones de configuración y datos que no puedan revertirse automáticamente.

No se asumirá que un rollback restaura /var ni los datos personales. Las migraciones deberán ser compatibles con el retorno a una versión anterior o contar con un mecanismo de recuperación específico.

## Instalación

El instalador todavía no está seleccionado. Se evaluará la integración de bootc con Anaconda/Kickstart y el uso de los flujos de instalación de bootc para escenarios simples. Una instalación de producción deberá contemplar particionado, UEFI, cifrado, selección de disco, preservación de datos, accesibilidad, errores y recuperación.

No se habilitará un flujo que borre un disco sin confirmación explícita y una presentación inequívoca del dispositivo de destino.

## Seguridad y cadena de suministro

Antes de distribuir imágenes públicas se definirá:
- Firma y verificación de imágenes.
- Gestión de claves y rotación.
- Procedencia de compilación y trazabilidad.
- Escaneo de dependencias y vulnerabilidades.
- Repositorios y fuentes de paquetes permitidos.
- Política de actualizaciones urgentes de seguridad.
- Retención de imágenes y política de fin de soporte.

## Pruebas mínimas

- Construcción de imagen en entorno limpio.
- Arranque UEFI en máquina virtual.
- Inicio de sesión Wayland.
- Reconocimiento de almacenamiento, red, audio y gráficos.
- Actualización y reinicio.
- Rollback y persistencia de datos.
- Instalación limpia en disco virtual.
- Verificación de firma y digest.
- Prueba de actualización interrumpida.
- Pruebas de hardware físico antes de declarar soporte.

## Decisiones pendientes

- Selección definitiva de la versión Fedora de lanzamiento.
- Imagen Fedora bootc base y su referencia exacta.
- Manifiesto inicial de paquetes.
- Registro y firma de imágenes.
- Estrategia de instalador y particionado.
- Cifrado de disco y recuperación de claves.
- Canales y política de actualizaciones.
- Política de copias de seguridad y migraciones.
