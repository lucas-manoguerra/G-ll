# ADR 0006: Sistema base basado en imágenes con bootc

- **Estado:** Aceptada para prototipado; sujeta a validación antes de la primera versión estable.
- **Fecha:** 2026-12-16

## Contexto

Göll necesita un sistema base reproducible, actualizable de forma segura y recuperable. La distribución debe entregar un conjunto coherente de kernel, compositor, Shell, servicios y configuración.

Se evaluaron dos modelos del ecosistema Fedora:

- **rpm-ostree:** despliegues OSTree, actualizaciones transaccionales, rollback y posibilidad de añadir paquetes RPM en capas desde el equipo.
- **bootc:** imágenes de contenedor arrancables (OCI), actualizaciones transaccionales desde un registro y flujos de instalación propios. Utiliza OSTree como parte de su infraestructura de despliegue.

## Decisión

Göll adoptará **bootc como modelo de distribución y actualización del sistema base**, usando Fedora bootc como punto de partida.

Esta decisión habilita un flujo centrado en imágenes versionadas y reproducibles. No significa que Göll vaya a mantener un fork de bootc ni que abandone las tecnologías OSTree subyacentes.

rpm-ostree no será el mecanismo de composición principal de Göll. Se conservará como tecnología relacionada y como referencia para comprender el modelo de despliegues y compatibilidad del ecosistema Fedora.

## Versión de Fedora

- Fedora 45 es la base de prototipado a fecha de esta decisión.
- La versión de Fedora para la primera publicación estable se elegirá al congelar la imagen de lanzamiento y deberá estar dentro de su ventana oficial de soporte.
- Las imágenes de producción deberán fijar referencias reproducibles y registrar el digest OCI exacto usado en cada publicación.
- No se mantendrán imágenes de producción sobre una versión de Fedora fuera de soporte.

## Modelo operativo previsto

1. El sistema operativo se compone en una imagen OCI a partir de una imagen base Fedora bootc.
2. Los paquetes del sistema, niri y los componentes de Göll se incorporan durante la composición de la imagen.
3. La imagen se valida en CI y en máquinas virtuales antes de publicarse.
4. Los equipos consultan una fuente de actualizaciones controlada por Göll.
5. Una actualización se prepara como un nuevo despliegue y entra en vigor al reiniciar.
6. Se conserva un despliegue anterior para permitir volver a una versión arrancable conocida.

Las aplicaciones de usuario se evaluarán preferentemente como Flatpak. Los entornos de desarrollo y herramientas no esenciales del host se ejecutarán en contenedores. El uso de capas RPM en el equipo cliente será excepcional, documentado y probado; no será el método normal para distribuir componentes de Göll.

## Recuperación y límites

El rollback cambia el despliegue del sistema operativo; no equivale a una copia de seguridad completa. Los datos persistentes del usuario y el estado de /var no deben considerarse restaurados por volver a una imagen anterior. Los cambios de /etc también requieren atención: al volver a un despliegue previo se recupera la configuración asociada a ese despliegue.

Göll deberá diseñar y probar por separado:
- Copias de seguridad y restauración de datos personales.
- Migraciones de datos y configuración entre versiones.
- Comportamiento de /etc y /var durante actualización y rollback.
- Recuperación ante una imagen defectuosa o una interrupción durante la actualización.
- Política de retención de despliegues y espacio en disco.

## Consecuencias

### Positivas
- Sistema base declarativo y reproducible.
- Versiones completas y coherentes, en lugar de estados de paquetes que divergen entre equipos.
- Flujo de compilación basado en herramientas OCI conocidas.
- Actualizaciones transaccionales y rollback integrados.
- Camino claro para producir imágenes de desarrollo, pruebas y publicación.

### Costos y riesgos
- Se requiere infraestructura de registro de imágenes y publicación.
- Las actualizaciones del sistema normalmente requieren reiniciar.
- El modelo requiere adaptar herramientas y hábitos de administración tradicionales.
- La compatibilidad de hardware, arranque, instalación, cifrado y recuperación debe validarse en Göll.
- La disponibilidad de una imagen Fedora bootc no implica que exista ya una imagen Göll instalable.

## Criterios para confirmar antes de la versión estable

- [ ] Construcción reproducible desde un commit identificado.
- [ ] Imagen firmada y verificación de procedencia antes de distribuir.
- [ ] Instalación limpia en hardware y máquinas virtuales de referencia.
- [ ] Actualización desde al menos una versión publicada anterior.
- [ ] Rollback probado después de una actualización válida y de una fallida.
- [ ] Persistencia de datos personales verificada.
- [ ] Recuperación documentada y probada.
- [ ] Política de soporte de Fedora y actualizaciones de seguridad definida.
- [ ] Estrategia de instalación y particionado aprobada.
