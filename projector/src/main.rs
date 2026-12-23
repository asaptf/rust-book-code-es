//! projector: una sesión, de programada a cerrada, según los comandos de la taquilla.

use projector::{Command, Screening, describe, parse_command};

fn main() {
    let screening = Screening::new("Solaris", 8);
    println!("\"{}\": {}", screening.film(), screening.status());
    let mut screening = screening.open_sales();
    println!("\"{}\": {}", screening.film(), screening.status());

    let script = ["vender 3", "informe", "vender 9", "vender cien", "vender 5", "cerrar"];
    for line in script {
        let Some(command) = parse_command(line) else {
            println!("  {line:<12} → no entiendo el comando");
            continue;
        };
        match command {
            Command::Sell(count) => match screening.sell(count) {
                Ok(left) => println!("  {line:<12} → vendido, libres: {left}"),
                Err(e) => {
                    println!("  {line:<12} → no se puede: piden {}, libres: {}", e.asked, e.free)
                }
            },
            Command::Report => println!("  {line:<12} → {}", describe(screening.sold())),
            Command::Close => break,
        }
    }
    let closed = screening.close_sales();
    println!("\"{}\": {}, {}", closed.film(), closed.status(), describe(closed.sold()));
}
