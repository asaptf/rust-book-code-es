//! Emisión de las entradas de un día: cada sesión tiene su propia numeración y cada
//! entrada, un código que se comprueba en la puerta.
//!
//! La regla: las entradas de una sesión se numeran desde 1 en el orden de las ventas.
//! Quien compró antes recibe el número menor.

use std::collections::HashMap;

use rayon::prelude::*;

/// Una venta del registro de la taquilla.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sale {
    pub show: u32,
    pub customer: u32,
}

/// Una entrada emitida.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ticket {
    pub show: u32,
    pub customer: u32,
    pub number: u32,
    pub code: u64,
}

/// El código de la entrada: `rounds` rondas que mezclan el secreto, la sesión y el número.
/// Cuantas más rondas, más caro es falsificar el código y más se tarda en calcularlo.
pub fn stamp(secret: u64, show: u32, number: u32, rounds: u32) -> u64 {
    let mut x = secret ^ (u64::from(show) << 32 | u64::from(number));
    for _ in 0..rounds {
        // Los pasos son de splitmix64.
        x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        x ^= x >> 31;
    }
    x
}

/// Números en el orden de las ventas: barato y solo en secuencia.
fn numbers(sales: &[Sale]) -> Vec<u32> {
    let mut next: HashMap<u32, u32> = HashMap::new();
    sales
        .iter()
        .map(|sale| {
            let n = next.entry(sale.show).or_insert(0);
            *n += 1;
            *n
        })
        .collect()
}

/// La versión secuencial.
pub fn issue(sales: &[Sale], secret: u64, rounds: u32) -> Vec<Ticket> {
    sales
        .iter()
        .zip(numbers(sales))
        .map(|(sale, number)| Ticket {
            show: sale.show,
            customer: sale.customer,
            number,
            code: stamp(secret, sale.show, number, rounds),
        })
        .collect()
}

/// La versión paralela: los números, en secuencia; los códigos, en todos los núcleos.
/// El `collect` de rayon conserva el orden: el resultado es el mismo que en [`issue`].
pub fn issue_par(sales: &[Sale], secret: u64, rounds: u32) -> Vec<Ticket> {
    let numbers = numbers(sales);
    sales
        .par_iter()
        .zip(numbers.par_iter())
        .map(|(sale, &number)| Ticket {
            show: sale.show,
            customer: sale.customer,
            number,
            code: stamp(secret, sale.show, number, rounds),
        })
        .collect()
}
