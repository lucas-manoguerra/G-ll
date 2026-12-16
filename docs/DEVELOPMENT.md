# Guía de desarrollo

Esta guía define cómo construir Göll de forma incremental sin confundir una base documental con un producto funcional.

## Rama canónica

`main` es la única rama permanente de desarrollo del repositorio principal. Los cambios del desarrollo mantenido por el responsable se escriben directamente en `main`, en commits pequeños y descriptivos.

Las contribuciones de terceros se presentan mediante pull requests. No se exige crear ramas de trabajo ni pull requests para el flujo ordinario del responsable.

## Ciclo de cambio

1. Identificar el subsistema y sus criterios de aceptación.
2. Revisar las decisiones y especificaciones existentes.
3. Implementar el cambio más pequeño que produzca un resultado verificable.
4. Ejecutar las validaciones disponibles.
5. Actualizar documentación, pruebas y hoja de ruta.
6. Integrar el cambio en `main`.
7. Comprobar el estado del repositorio y de CI después del commit.

No se marcará una tarea como terminada solo porque el código exista: debe compilar, probarse y comportarse correctamente en el entorno objetivo.

## Validación por tipo de cambio

| Área | Validación requerida |
|---|---|
| Documentación | Enlaces, consistencia con ADRs y estado real del producto |
| Rust | Formato, Clippy, compilación y pruebas |
| Compositor | Compilación, pruebas de regresión y sesión Wayland real |
| Shell/UI | Entrada, foco, escalado, accesibilidad y consumo |
| Distribución | Construcción reproducible, instalación, actualización y recuperación |
| Integración | Pruebas de extremo a extremo en hardware o VM de referencia |

Las herramientas y comandos concretos se fijarán cuando se incorporen los primeros crates y la imagen Fedora de desarrollo.

## Calidad de producto

- No dejar advertencias conocidas sin documentar o justificar.
- No suprimir errores de compilación o análisis estático de forma global.
- Revisar licencias y mantenimiento de cada dependencia.
- Medir rendimiento con hardware y metodología definidos.
- Probar regresiones de las funciones del compositor modificadas.
- Mantener documentación de instalación, actualización y recuperación.
- No afirmar compatibilidad que no haya sido probada.

## Integración de niri

Göll consume el repositorio oficial de niri mediante una revisión fijada en `compositor/niri/upstream.toml`. Los cambios propios se mantienen como una serie ordenada de parches en `compositor/niri/patches/`; no se mantiene un fork independiente. La serie vacía es válida hasta que exista una modificación concreta y probada.

Toda actualización debe partir de un checkout limpio, verificar el SHA fijado, aplicar todos los parches sin omisiones, respetar `Cargo.lock` y las dependencias vendorizadas de la release cuando estén disponibles, compilar y ejecutar pruebas upstream y de regresión Göll. No se compila contra `main` flotante para imágenes de usuario. Revisar [ADR 0007](decisions/0007-niri-upstream-pinned-patches.md).

## Definición de terminado

Un subsistema se considera terminado cuando:

- Cumple sus criterios de aceptación.
- Tiene pruebas automatizadas apropiadas y pruebas manuales documentadas cuando corresponda.
- Compila y funciona en las plataformas declaradas.
- No presenta errores o advertencias bloqueantes conocidos.
- Tiene documentación de configuración, operación y limitaciones.
- Se ha probado su interacción con los subsistemas dependientes.

Göll se considerará producto terminado cuando, además, pueda instalarse, actualizarse, recuperarse y utilizarse de forma estable en el hardware soportado.
