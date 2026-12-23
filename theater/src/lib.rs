//! Una sala de cine repartida en módulos. Capítulo 14.
//!
//! Desde fuera solo se ve lo que aparece en los `pub use` de abajo: `Money`, `Hall`,
//! `SellError`. Las filas, el formato del informe y el contador de asientos vendidos son
//! detalles internos que se pueden cambiar sin romper el código que llama.

mod hall;
mod money;
mod report;

pub use hall::{Hall, SellError};
pub use money::Money;
