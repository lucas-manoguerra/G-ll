# Parches locales de niri

Los cambios propios del compositor se mantienen como parches pequeños sobre la revisión exacta declarada en [upstream.toml](../upstream.toml).

## Estado actual

La serie está vacía intencionalmente. No hay todavía cambios de código de niri implementados por Göll.

## Reglas

1. Añadir cada parche a `series` en el orden en que debe aplicarse.
2. Nombrar los archivos con un prefijo numérico estable y una descripción breve.
3. Mantener cada parche enfocado en un solo cambio funcional.
4. Documentar motivación, comportamiento esperado, pruebas y relación con las especificaciones de Göll.
5. Aplicar y validar sobre un checkout limpio del commit fijado.
6. No editar el código upstream sin generar el parche correspondiente.
7. No actualizar niri ni regenerar parches sin ejecutar la matriz de regresión.

El proceso de construcción deberá verificar el commit antes de aplicar la serie y fallar si un parche no aplica. Nunca debe omitir un parche fallido silenciosamente.

## Licencia

Los parches que modifiquen niri forman parte de una obra derivada de un proyecto GPL-3.0-or-later. La distribución deberá conservar avisos y cumplir las obligaciones de código fuente aplicables.

## Parche de preparación (aún no activo)

El primer adaptador de geometría se conserva en
[`staging/0001-goll-geometry-adapter.patch`](../staging/0001-goll-geometry-adapter.patch).

Este parche conecta el crate geométrico compartido con los tipos de tamaño y
estado de niri, e incorpora pruebas para ventanas normales, maximizadas,
pantalla completa y máximos por eje sin límite. **No está incluido en
`series`** y no cambia el comportamiento visible del compositor.

Se valida por separado en CI y sobre el SHA upstream fijado. No debe moverse a
`series` hasta que el siguiente parche integre `Tile` (tamaños, offsets,
animaciones, renderizado y entrada) y la implementación completa supere sus
pruebas. Mantenerlo fuera de la serie evita presentar un adaptador preparatorio
como una decoración funcional.
