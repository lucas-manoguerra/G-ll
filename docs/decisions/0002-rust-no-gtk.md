# ADR 0002: Rust como lenguaje principal y exclusión de GTK

- Estado: Aceptada
- Fecha: 2026-12-16

## Contexto

Göll busca una plataforma de escritorio integrada, moderna y con una base tecnológica común.

## Decisión

Los componentes propios de Göll se desarrollarán en Rust. GTK y Libadwaita no se utilizarán como frameworks, toolkits ni dependencias de interfaz de los componentes propios.

## Consecuencias

- Los frameworks de UI deben ofrecer integración adecuada con Wayland y Rust.
- Las dependencias transitivas deberán revisarse para evitar introducir GTK inadvertidamente.
- La compatibilidad con aplicaciones Linux externas no implica que Göll deba adoptar sus toolkits.
- La selección de frameworks para Shell y aplicaciones queda sujeta a prototipos.
