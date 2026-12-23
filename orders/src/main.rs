//! orders: vende entradas a partir de un archivo de pedidos e imprime un informe.
//!
//! `cargo run -p orders` lee `orders/orders.txt`,
//! `cargo run -p orders -- ruta` lee cualquier otro archivo.

use std::{env, fs};

use anyhow::Context;
use orders::{Hall, Money, process};

fn main() -> anyhow::Result<()> {
    let path = env::args()
        .nth(1)
        .unwrap_or_else(|| concat!(env!("CARGO_MANIFEST_DIR"), "/orders.txt").to_string());
    let text = fs::read_to_string(&path)
        .with_context(|| format!("no se han podido leer los pedidos de {path}"))?;

    let mut hall = Hall::new(5, 8, Money::rubles(400));
    let report = process(&mut hall, &text);

    for (order, paid) in &report.sold {
        println!("fila {}, asiento {}: {:?}, {paid}", order.row + 1, order.seat + 1, order.ticket);
    }
    for error in &report.errors {
        eprintln!("{error}");
    }
    println!(
        "vendidas {}, errores {}, recaudación {}",
        report.sold.len(),
        report.errors.len(),
        report.revenue()
    );
    Ok(())
}
