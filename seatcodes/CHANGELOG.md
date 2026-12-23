# Cambios

## 0.2.0

### Cambios incompatibles

- `parse` devuelve `Result<Seat, SeatError>` en lugar de `Option<Seat>`: el error dice
  qué falla en el código. Antes: `if let Some(seat) = parse(code)`; ahora:
  `if let Ok(seat) = parse(code)`. Si el motivo no hace falta, `parse(code).ok()`
  devuelve el `Option<Seat>` de antes.

### Novedades

- `parse_range` interpreta un rango de asientos de una misma fila: "A3-A6".
- La fila se puede escribir en minúscula: "a12".

## 0.1.0

- Primera versión: `parse` interpreta un código de asiento como "A12".
