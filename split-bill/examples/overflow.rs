//! Desbordamiento de i32: panic en debug, vuelta silenciosa en release.
//!
//! cargo run -p split-bill --example overflow
//! cargo run -p split-bill --example overflow --release

fn main() {
    // Pagos en kopeks: 15 y 7 millones de rublos. Son cadenas para que el compilador
    // no calcule la suma por adelantado y atrape él mismo el desbordamiento.
    let payments = ["1500000000", "700000000"];

    let mut total: i32 = 0;
    for p in payments {
        let amount: i32 = p.parse().unwrap_or(0);
        total += amount;
    }
    println!("total: {total} kopeks");
}
