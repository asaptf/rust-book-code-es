# Reglas para los agentes en este repositorio

Lista de precios de una cadena de cines. El código llega a las taquillas: un error en un precio
es dinero.

## Dónde está cada cosa

- `src/lib.rs`: los tipos de la lista de precios y los cálculos. API pública: todo lo `pub`.
- `tests/`: tests de integración, un archivo por tema.

## Antes de decir "listo"

Ejecuta los comandos desde la raíz del repositorio. Todos tienen que terminar sin errores ni
advertencias:

```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
```

Si algo no pasa, la tarea no está hecha. No anuncies que ha salido bien hasta que hayas visto
la salida en verde con tus propios ojos. Si no consigues ponerlo en verde, para y escribe
qué lo impide.

## Dinero

- El dinero son kopeks enteros en `u64`. Nada de `f32`/`f64` para el dinero: ni al guardarlo,
  ni en los cálculos intermedios, ni al interpretar cadenas.
- Un precio en texto se convierte a kopeks solo con enteros. Una cadena que no se puede
  convertir con exactitud es un error, no un redondeo.

## Código

- Fuera de los tests no hay `unwrap()`, `expect()`, `panic!`, índices `[i]` que puedan salirse
  de los límites, `todo!()` ni `unimplemented!()`. Los errores se devuelven con `Result` y un
  tipo de error propio (`enum`), no con `String`.
- No uses `as` para los números: existen `From`, `TryFrom` y `try_into()`.
- No añadas `.clone()` para calmar al borrow checker.
- `unsafe` está prohibido.
- No añadas dependencias sin que te lo pidan.
- Documenta las funciones y los tipos públicos con comentarios `///`, con un ejemplo si la
  función interpreta datos de entrada.

## Tests

- No cambies ni borres los tests existentes.
- Un comportamiento nuevo es un test nuevo. Si se interpretan datos de entrada, hay tests para
  los datos correctos y para cada tipo de error.

## Tamaño de los cambios

Una tarea es un cambio lógico. No cambies la API pública existente sin que te lo pidan y no
hagas refactorizaciones "de paso".
