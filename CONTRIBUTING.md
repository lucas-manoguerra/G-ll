# Contribuir a Göll

Gracias por tu interés en Göll. El proyecto está en una etapa temprana: la claridad arquitectónica y la calidad de las decisiones son más importantes que añadir funcionalidades rápidamente.

## Antes de contribuir

1. Lee [README.md](README.md), [VISION.md](docs/VISION.md) y [ARCHITECTURE.md](docs/ARCHITECTURE.md).
2. Comprueba las decisiones existentes en [docs/decisions](docs/decisions/).
3. Para cambios de arquitectura, presenta primero una propuesta o ADR.
4. No introduzcas GTK, GTK4 ni Libadwaita en componentes propios de Göll.

## Principios técnicos

- Rust es el lenguaje principal para el software propio.
- Preferir protocolos e interfaces estables frente a automatizaciones frágiles.
- Mantener separadas las responsabilidades del compositor, shell, aplicaciones y servicios.
- Evitar procesos residentes innecesarios.
- Documentar dependencias, licencias y requisitos de ejecución.
- No afirmar compatibilidad o rendimiento sin pruebas reproducibles.

## Cambios

- Mantén los cambios acotados y con un propósito claro.
- Incluye pruebas cuando exista comportamiento verificable.
- Actualiza la documentación afectada.
- No incluyas binarios generados, secretos, credenciales ni archivos locales.
- Utiliza mensajes de commit descriptivos.

## Propuestas arquitectónicas

Usa el formato ADR: contexto y problema, decisión propuesta, alternativas, consecuencias y estado (proposed, accepted, rejected o superseded).

## Reportes de errores

Incluye pasos para reproducir, comportamiento esperado, comportamiento observado, versión del componente, información relevante de hardware y registros sin datos personales sensibles.

## Licencia

La licencia del repositorio está pendiente de decisión. No se debe asumir una autorización de redistribución hasta que se publique.
