//! Cuándo libera Rust los valores: `cargo run -p multiplex --example drop_order`.

/// Una entrada que avisa cuando la destruyen. Los structs son el capítulo 10;
/// el trait `Drop`, este.
struct Ticket {
    seat: String,
}

impl Drop for Ticket {
    fn drop(&mut self) {
        println!("  drop: entrada {}", self.seat);
    }
}

fn ticket(seat: &str) -> Ticket {
    Ticket { seat: seat.to_string() }
}

/// Toma la propiedad de la entrada y al final la libera.
fn use_ticket(t: Ticket) {
    println!("  pasamos a la sala con la entrada {}", t.seat);
}

fn main() {
    println!("1. Orden inverso al final del bloque:");
    {
        let _a = ticket("3-1");
        let _b = ticket("3-2");
        println!("  final del bloque");
    }

    println!("2. Movimiento a una función:");
    let c = ticket("4-7");
    use_ticket(c);
    println!("  de vuelta en main");

    println!("3. Un drop explícito:");
    let d = ticket("5-5");
    drop(d);
    println!("  después de drop");

    println!("4. Un valor nuevo en la variable:");
    let mut e = ticket("1-1");
    println!("  en la variable, la entrada {}", e.seat);
    e = ticket("1-2");
    println!("  en la variable, la entrada {}", e.seat);
    println!("final de main");
}
