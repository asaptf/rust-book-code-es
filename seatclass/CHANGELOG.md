# Cambios

## 0.4.0

Versión incompatible: antes de la 1.0 eso significa subir la versión menor.

- `SeatKind::Sofa`: sofá para dos, letra `D`, al precio de dos asientos normales.
- `Counts::sofa`: número de sofás en la fila.
- `SeatKind` y `Counts` están marcados con `#[non_exhaustive]`. Un `match` sobre `SeatKind`
  necesita una rama `_`, y desde fuera `Counts` no se puede construir con un literal. A
  cambio, la próxima categoría saldrá en una versión menor.

## 0.3.0

- `SeatKind::Wheelchair`: plaza para espectadores en silla de ruedas, al precio normal.
- `SeatKind::from_str` entiende las letras `S`, `V`, `W`.

## 0.2.0

- `Price` guarda kopeks (`u64`) en lugar de rublos (`f64`).

## 0.1.0

- Primera versión.
