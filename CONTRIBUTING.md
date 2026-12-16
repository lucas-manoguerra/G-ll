# Contribuir a Göll

Gracias por tu interés en Göll. El proyecto está en una etapa temprana: buscamos construir una base funcional, verificable y mantenible antes de declarar terminado cualquier subsistema.

## Principios

- Los componentes propios de Göll se desarrollan principalmente en Rust.
- No incorporar GTK ni Libadwaita como dependencias de interfaz.
- Preferir protocolos y APIs estándar de Wayland.
- Mantener el fork de niri pequeño, documentado y sincronizado con upstream.
- Documentar las decisiones de arquitectura mediante ADRs.
- No presentar prototipos, objetivos o propuestas como funcionalidades terminadas.
- Priorizar pruebas reproducibles, accesibilidad, seguridad y rendimiento medible.

## Flujo de trabajo

- La rama `main` es la fuente de verdad y recibe directamente el desarrollo principal mantenido por el responsable del proyecto.
- Los cambios se integran en `main` en unidades pequeñas, coherentes y verificables.
- No se utilizarán ramas ni pull requests como requisito para el flujo ordinario del responsable del proyecto.
- Las contribuciones externas deberán proponerse mediante pull requests para revisión antes de integrarse.
- No realizar commits que dejen deliberadamente el repositorio en un estado roto o sin compilar cuando ya exista una ruta de compilación estable.

## Calidad

Antes de integrar un cambio, ejecutar las validaciones disponibles para el subsistema afectado:

- Formato y análisis estático.
- Compilación en la configuración soportada.
- Pruebas unitarias y de integración.
- Pruebas manuales cuando intervengan compositor, sesión, entrada, gráficos o hardware.
- Revisión de dependencias, licencias y consumo de recursos.
- Actualización de documentación y criterios de aceptación.

Resolver advertencias relevantes. No ocultar errores con supresiones globales ni introducir dependencias sin justificación.

## Commits

Usar mensajes breves y descriptivos, preferentemente con prefijos como `docs:`, `feat:`, `fix:`, `test:`, `build:` y `refactor:`.

## Licencia

La licencia del proyecto todavía está pendiente de decisión. Hasta que se publique una licencia, no debe asumirse que el código puede reutilizarse, modificarse o redistribuirse bajo una licencia open source concreta.
