# ADR 0005: desarrollo directo sobre main

- Estado: Aceptada
- Fecha: 2026-12-16

## Contexto

El proyecto Göll será desarrollado directamente en su repositorio principal durante su construcción inicial. Se prioriza un flujo simple, visible y continuo, evitando mantener ramas de trabajo y pull requests para cada cambio del responsable del proyecto.

## Decisión

- `main` es la rama canónica y fuente de verdad del proyecto.
- El desarrollo principal se integra directamente en `main`.
- Los cambios deben realizarse en commits pequeños, descriptivos y verificables.
- Las contribuciones externas deberán utilizar pull requests para revisión.
- Se incorporarán pruebas y CI progresivamente a medida que existan componentes compilables y entornos de validación.
- Los cambios que afecten subsistemas críticos deberán validarse antes de continuar con trabajo dependiente.

## Consecuencias

- El repositorio mantiene una única línea principal de desarrollo.
- La disciplina de pruebas, commits pequeños y validación es especialmente importante.
- No se debe integrar deliberadamente un estado roto.
- La protección de rama y las reglas automáticas podrán endurecerse cuando exista CI fiable.
- El objetivo de producto terminado exige criterios de aceptación y validación; no se considera alcanzado por completar la estructura inicial.
