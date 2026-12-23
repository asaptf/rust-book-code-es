# Reglas para los agentes en este repositorio

Estos son los ejemplos del libro "Rust para la era de los agentes". Cada ejemplo tiene que
compilar, pasar los tests y no dar advertencias de clippy. El código lo lee gente que está
aprendiendo Rust: escríbelo de forma que no dé vergüenza enseñarlo en un libro.

## Entorno

- La versión de Rust y la edición están fijadas en `rust-toolchain.toml` y `Cargo.toml`.
  No las cambies, aunque te parezca que lo más nuevo es mejor.
- Un solo workspace de Cargo. Un ejemplo nuevo es una carpeta nueva y una línea en `members`
  del `Cargo.toml` raíz. El paquete activa los lints comunes: `[lints] workspace = true`.

## Antes de decir "listo"

Ejecuta los tres comandos desde la raíz del repositorio. Todos tienen que terminar sin errores
ni advertencias:

```bash
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Si algo no pasa, la tarea no está hecha. No anuncies que ha salido bien hasta que hayas visto
la salida en verde con tus propios ojos.

## Tests

- Trabajamos con TDD: los tests describen lo que hay que hacer. Tu trabajo es ponerlos en
  verde cambiando el código, no los tests.
- No cambies ni borres los tests existentes. Si un test te parece equivocado, para y explica
  por qué.
- Un comportamiento nuevo es un test nuevo.

## Código

- Fuera de los tests no hay `unwrap()`, `expect()`, `panic!`, `todo!()` ni `unimplemented!()`.
  Los errores se devuelven con `Result` y un tipo de error propio.
- No añadas `.clone()` para calmar al borrow checker. Prueba primero con un préstamo (`&`,
  `&mut`) o cambia el orden de las operaciones.
- No uses `as` para convertir números si se puede perder el valor: existe `TryFrom` /
  `try_into()`.
- `unsafe` está prohibido por los lints del workspace. No intentes esquivar la prohibición.
- No añadas dependencias sin que te lo pidan. Si no hay forma de hacerlo sin un crate,
  proponlo y explica para qué, pero no lo añadas por tu cuenta.
- Documenta las funciones y los tipos públicos con comentarios `///`.
- Los identificadores van en inglés; los comentarios y los mensajes para personas, en español.

## Tamaño de los cambios

Una tarea es un cambio lógico. No toques archivos que no tengan que ver con la tarea y no hagas
refactorizaciones "de paso".
