<p align="center"><a href="https://www.amazon.es/dp/B0HXFNBTML"><img src="images/cover.png" width="280" alt="Portada de Rust para la era de los agentes: un cangrejo con una ventana de terminal en la pinza"></a></p>

<h1 align="center">Rust para la era de los agentes</h1>

<p align="center"><b>Código del libro</b> de Andrey Sapunov</p>

<p align="center"><a href="https://github.com/asaptf/rust-book-code-ru">Русский</a> · <a href="https://github.com/asaptf/rust-book-code-en">English</a> · <b>Español</b></p>

<p align="center"><a href="https://www.amazon.es/dp/B0HXFNBTML"><b>Comprar el libro en Amazon</b></a></p>

<p align="center"><a href="https://github.com/asaptf/rust-book-code-es/actions/workflows/ci.yml"><img src="https://github.com/asaptf/rust-book-code-es/actions/workflows/ci.yml/badge.svg" alt="CI"></a></p>

Todos los ejemplos de *Rust para la era de los agentes: El lenguaje que revisa el código
por ti y por tus agentes*, [disponible en Amazon](https://www.amazon.es/dp/B0HXFNBTML).
Cada ejemplo compila y pasa los tests en Linux, macOS y Windows: CI lo comprueba con cada
cambio.

## Cómo ejecutarlo

Hace falta Rust instalado con rustup (capítulo 1). La versión del compilador está fijada en
`rust-toolchain.toml`, y rustup la instalará por su cuenta la primera vez.

```bash
git clone https://github.com/asaptf/rust-book-code-es.git
cd rust-book-code-es
cargo run -p ferris-walk      # ejecutar un ejemplo
cargo run -p word-freq -- word-freq/beach.txt   # un ejemplo con argumento
cargo run -p cinema -- 4      # sentar en el cine a un grupo de cuatro
cargo test --workspace        # todos los tests
cargo clippy --workspace      # el linter
```

## Ejemplos por capítulo

| Capítulo | Carpeta | Qué contiene |
|---|---|---|
| 1. Tu lugar de trabajo | `ferris-walk` | El primer proyecto: comprobar la instalación |
| 2. Un editor que entiende Rust | `ferris-walk` | El mismo proyecto: tipos en el editor, tests y depurador en un IDE |
| 3. Rust con un agente | `beach-map` | Lectura de coordenadas: los tipos y los tests los escribió una persona; la implementación, un agente |
| 4. Hola, Cargo | `word-freq` | Las palabras más frecuentes de un archivo: una dependencia, biblioteca y programa, debug y release |
| 5. Variables, tipos, expresiones | `split-bill` | Dividir la cuenta: kopeks en `u64`, desbordamiento, `as` frente a `TryFrom`; ejemplos `overflow` y `casts` |
| 6. Funciones y flujo de control | `cinema` | Sentar a un grupo en la sala: `if` y `loop` como expresiones, etiquetas de bucles, salida anticipada, el tipo `!`; ejemplo `labels` |
| 7. Propiedad (ownership) | `multiplex` | Salas de cualquier tamaño con `Vec`: movimiento, `Clone`, devolver la propiedad si algo falla; ejemplos `sizes`, `drop_order`, `exit_buffer` |
| 8. Préstamos (borrowing) | `box-office` | Una taquilla con varias salas: `&` y `&mut`, pasar espectadores de una sala a otra en dos pasos; ejemplo `split` |
| 9. Cadenas y slices | `marquee` | El panel de la taquilla: `String` y `&str`, UTF-8, slices, `Cow`; ejemplos `lengths`, `concat` |
| 10. Structs y métodos | `showtime` | Una sesión: `Hall`, `Show`, el builder `ShowBuilder`, el dinero `Money` como newtype |
| 11. Enums y `match` | `tickets` | Tipos de entradas y estados de los asientos: `enum`, `match` exhaustivo, `Option` |
| 12. Errores | `orders` | Pedidos desde un archivo: `Result`, `?`, errores propios con `thiserror`, `anyhow` en `main` |
| 13. Colecciones | `bookings` | Cartelera, reservas y lista de espera: `BTreeMap`, `HashMap`, `HashSet`, `VecDeque` |
| 14. Módulos, crates, visibilidad | `theater` | Una sala repartida en módulos: `mod`, `pub(crate)`, `pub use`, `#[non_exhaustive]` |
| 15. Genéricos y traits | `tariffs` | Un recibo con entradas, cafetería y combos: un trait propio, funciones genéricas, `Add`, `Sum`, `FromStr` |
| 16. Trait objects y despacho | `till` | Un recibo mixto: `Box<dyn Item>`, el tamaño de los punteros gordos, un enum en lugar de un trait object |
| 17. Tiempos de vida (lifetimes) | `afisha` | Una programación sin copias: un struct con referencias, elisión, `OwnedSession` |
| 18. Closures e iteradores | `revenue` | La recaudación del día: closures, un iterador propio, un bucle y un iterador en ensamblador |
| 19. Punteros inteligentes | `loyalty` | Una cuenta de puntos familiar: `Box`, `Rc` y `Weak`, `RefCell` y `Cell`, y lo mismo sin ellos |
| 20. Patrones y tipos avanzados | `projector` | Una sesión como máquina de estados en los tipos, comandos de la taquilla leídos con patrones |
| 21. Macros | `ids` | Identificadores del cine declarados con `macro_rules!`, y una macro frente a una función |
| 22. Tests unitarios, de integración y de documentación | `refunds` | Reglas de devolución de entradas comprobadas con tests de tres clases |
| 23. Primero el test, con un agente | `seating` | Sentar a un grupo en la sala: los tests se escribieron antes que la implementación |
| 24. Propiedades en lugar de ejemplos | `discounts` | Un descuento repartido entre las líneas de un recibo, y un recibo a texto y de vuelta; tests de propiedades con proptest |
| 25. Snapshots, mocks y fixtures | `reminders` | Recordatorios de una sesión por SMS: fakes, mocks de mockall y snapshots de insta |
| 26. Fuzzing, Miri y tests de mutación | `seatspec` | Una lista de asientos en una línea; el target de fuzzing está en `seatspec/fuzz` (nightly) |
| 27. Benchmarks y cobertura | `topchart` | El ranking de taquilla a partir del registro de ventas, un benchmark con divan (`cargo bench -p topchart`) |
| 28. Hilos, `Send` y `Sync` | `sellout` | Taquillas en hilos venden asientos de una misma sala: `thread::scope`, `Mutex`, un canal, un atómico |
| 29. Paralelismo de datos | `ticketcodes` | Números y códigos de las entradas del día, en secuencia y con rayon (`cargo bench -p ticketcodes`) |
| 30. Async | `showtimes` | Asientos libres en una cadena de cines con tokio: `JoinSet`, `timeout`, `spawn_blocking`, un test con el tiempo en pausa |
| 31. Revisar código concurrente | `ticketdesk` | Una taquilla después de la revisión: un estado bajo un bloqueo, el SMS después de la venta, un test de interbloqueo con timeout |
| 32. Un proyecto cómodo para el agente | `pricelist` | Importar una lista de precios sin `f64`: lints estrictos en `Cargo.toml`, `clippy.toml` para los tests, el `AGENTS.md` propio del paquete |
| 33. Cómo plantear una tarea | `hallplan` | Horario de las salas con limpieza entre sesiones: una tarea planteada con tests, y los casos límite |
| 34. Errores típicos de los agentes | `loyalclub` | Tres errores de préstamos (E0502, E0499, E0515) corregidos sin `clone`, `RefCell` ni `'static` |
| 35. Revisar código en Rust: lista de comprobación | `weekplan` | El horario de la semana después de la revisión: un solo lugar que comprueba los solapamientos, mover y copiar un día sin errores callados; `REVIEW.md` con la lista |
| 36. Dependencias y cadena de suministro | `salesreport`, `deny.toml` | JSON y lectura de fechas con la biblioteca estándar; reglas de `cargo deny` para todo el workspace |
| 37. Una herramienta de línea de comandos | `seance` | clap con subcomandos y una variable de entorno, códigos de salida, un pipe cerrado, tests del binario |
| 38. Un servicio web | `repertoire` | axum: errores como HTTP, rechazos de los extractores en JSON, estado compartido bajo un mutex, tests sin red |
| 39. Una base de datos | `ticketdb` | sqlx y SQLite: migraciones, consultas comprobadas al compilar, una venta idempotente, tests con carga |
| 40. Observabilidad | `checkout` | tracing y metrics: spans sin datos personales, niveles para los rechazos, etiquetas de baja cardinalidad, tests de logs y métricas |
| 41. Rendimiento | `boxstats` | una búsqueda cuadrática y copias de cadenas, mediciones en release, la versión vieja como referencia de un test diferencial |
| 42. `unsafe` y FFI | `seatbits` | un envoltorio sobre una biblioteca en C: propiedad, copia del error, un bloqueo contra la carrera por un búfer común, lints para `unsafe` |
| 43. WebAssembly y sistemas embebidos | `seatmap` | `no_std` con `alloc`, impresión detrás de la feature `std`, distancias exactas en lugar de `sqrt`, la versión vieja como referencia |
| 44. Un pipeline desde cero | `ticketfmt` | tres errores que solo ve un CI completo: Windows, una feature, la versión mínima |
| 45. Barreras de calidad | `seatclass` | una API pública bajo `cargo-semver-checks`, `#[non_exhaustive]`; `quality.yml` |
| 46. Compilación y artefactos | `showboard` | una imagen de Docker con musl y `scratch`, parada con SIGTERM, compilación desde un workspace |
| 47. Publicar versiones | `seatcodes` | una versión incompatible, la 0.2.0: `include`, un CHANGELOG con la receta de migración, el README como doctest |
| 48. La entrega a producción | `fares` | un descuento detrás de un flag: interruptor y lista de cines, relectura de la configuración en marcha, vuelta atrás |
| 49. Un agente en el pipeline | `.github/` | permisos de solo lectura, actions fijadas por hash, `persist-credentials: false`, `dependabot.yml`, el job `zizmor` |

## Cómo está organizado el repositorio

- Un solo workspace de Cargo: el `Cargo.toml` de la raíz enumera todos los ejemplos, y la
  carpeta `target/`, común a todos, está a su lado.
- Las reglas comunes de los linters están en `[workspace.lints]`, en el `Cargo.toml` raíz.
- `rust-toolchain.toml` guarda la versión del compilador; `rustfmt.toml`, la configuración del formato.
- `.github/workflows/ci.yml` es el pipeline de CI (capítulo 44); `quality.yml`, las barreras de calidad (capítulo 45). El job `docker` de `ci.yml` comprueba la imagen del capítulo 46; el job `zizmor` de `quality.yml`, los propios workflows (capítulo 49).
- `AGENTS.md` contiene las reglas para los agentes de IA que trabajan con este código (capítulo 3).
  `CLAUDE.md` lo incluye para Claude Code.

¿Has encontrado un error? Abre un issue.
