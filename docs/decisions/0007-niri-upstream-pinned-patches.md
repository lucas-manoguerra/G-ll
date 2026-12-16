# ADR 0007: Integración de niri upstream con revisión fijada y parches locales

- **Estado:** Aceptada para prototipado.
- **Fecha:** 2026-12-16

## Contexto

Göll necesita niri como compositor Wayland, pero mantener un fork independiente añadiría una carga de sincronización y revisión que no aporta valor mientras podamos mantener nuestras divergencias como parches pequeños sobre una versión oficial.

El compositor necesita modificaciones futuras para implementar Göll Window Chrome y SSD. La versión sin modificar de niri no se considera suficiente para declarar terminado ese subsistema.

## Decisión

Göll utilizará directamente el repositorio oficial `niri-wm/niri`, fijando una versión etiquetada y el SHA completo del commit correspondiente. Las modificaciones propias se mantendrán como una serie de parches versionados dentro del repositorio principal de Göll.

No se creará ni mantendrá un fork permanente de niri en esta etapa.

La revisión inicial de prototipado queda fijada en:

- Repositorio: https://github.com/niri-wm/niri
- Versión: `v26.04`
- Commit: `8ed0da44d974c32c6877d2f4630c314da0717ecb`
- Licencia declarada por el proyecto: GPL-3.0-or-later.

Esta revisión es una base de prototipado, no una promesa de que será la versión incluida en la primera publicación estable de Göll. La versión final se seleccionará después de pruebas de compatibilidad, seguridad y soporte.

## Gestión de parches

- Los parches se guardarán en `compositor/niri/patches/`.
- `compositor/niri/upstream.toml` será la fuente de verdad para el repositorio, tag, commit y metadatos de origen.
- `compositor/niri/patches/series` determinará el orden de aplicación.
- Cada parche deberá tener un propósito acotado, justificación, pruebas y referencia a la especificación o issue de Göll.
- No se mantendrán cambios locales sin registrar fuera de la serie.
- Los parches se aplicarán únicamente después de verificar que el checkout coincide con el commit fijado.
- Si un cambio genérico puede resolverse upstream, se evaluará proponerlo al proyecto oficial.

La serie comienza vacía. No se inventarán parches antes de que exista una implementación y pruebas que los justifiquen.

## Actualizaciones

Una actualización de niri será una modificación deliberada de `upstream.toml` y, si corresponde, de los parches. Antes de integrarla se deberá:

1. Revisar notas de versión y cambios incompatibles.
2. Actualizar la revisión completa y los metadatos de dependencias.
3. Reaplicar la serie de parches desde un checkout limpio.
4. Resolver conflictos de forma explícita, sin descartar cambios silenciosamente.
5. Compilar y ejecutar las pruebas upstream pertinentes.
6. Ejecutar las pruebas de regresión de Göll.
7. Validar una sesión Wayland en VM y hardware de referencia.

No se seguirán automáticamente tags nuevos ni la rama `main` de upstream en imágenes de usuario.

## Integridad y cadena de suministro

La API de GitHub consultada para la revisión inicial informa que el tag anotado y el commit `8ed0da4` no tienen firma verificada. Por ello, fijar el SHA garantiza identidad del objeto Git, pero no demuestra por sí solo la autenticidad criptográfica del autor.

Antes de usar esta revisión en una imagen distribuida, Göll deberá documentar la verificación de procedencia disponible, comprobar el código fuente y las sumas de los artefactos oficiales cuando se utilicen, y registrar la evidencia en el proceso de compilación. No se declarará que el commit está firmado.

## Licencia

niri declara GPL-3.0-or-later. La distribución de un binario derivado y de modificaciones deberá cumplir las obligaciones aplicables de esa licencia, incluyendo la entrega de código fuente correspondiente y avisos de licencia. La licencia global de Göll sigue siendo una decisión separada y pendiente.

## Consecuencias

### Positivas
- No se mantiene una copia permanente del repositorio upstream.
- El origen y la revisión del compositor quedan explícitos.
- Los cambios de Göll son visibles, revisables y fáciles de descartar o portar.
- Actualizar niri se convierte en una tarea controlada y verificable.

### Costos y riesgos
- Los parches pueden dejar de aplicar entre versiones.
- Las modificaciones internas del compositor requieren mantenimiento y pruebas.
- Una serie grande de parches puede volverse difícil de mantener; si sucede, deberá reevaluarse la estrategia.
- La integración de la licencia GPL-3.0-or-later debe contemplarse en la distribución.

## Criterios de validación

- [ ] Obtener el checkout exacto por SHA.
- [ ] Verificar que el tag `v26.04` apunta al commit fijado.
- [ ] Construir niri siguiendo las instrucciones oficiales y respetando `Cargo.lock`.
- [ ] Evaluar el archivo de dependencias vendorizadas de la release para builds reproducibles.
- [ ] Probar la sesión en Fedora bootc de desarrollo.
- [ ] Validar IPC, ventanas flotantes, workspaces, monitores, XWayland y protocolos de decoración.
- [ ] Implementar parches solo cuando los prototipos y pruebas definan el comportamiento requerido.
