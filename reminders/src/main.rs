//! reminders: una pasada de recordatorios con el reloj a las 18:00 y una pasarela que
//! imprime los mensajes en lugar de enviarlos.

use reminders::{Booking, Clock, Minutes, Sms, SmsError, remind};

struct Evening;

impl Clock for Evening {
    fn now(&self) -> Minutes {
        18 * 60
    }
}

struct Console;

impl Sms for Console {
    fn send(&self, phone: &str, text: &str) -> Result<(), SmsError> {
        println!("{phone}: {text}");
        Ok(())
    }
}

fn main() {
    let films = [
        ("Dune", 18 * 60 + 20),
        ("El Señor de los Anillos: El retorno del Rey. Versión extendida", 18 * 60 + 45),
        ("Solaris", 21 * 60),
    ];
    let mut bookings: Vec<Booking> = films
        .iter()
        .enumerate()
        .map(|(n, &(film, starts_at))| Booking {
            phone: format!("+7000000000{}", n + 1),
            film: film.to_string(),
            starts_at,
            reminded: false,
        })
        .collect();
    let report = remind(&mut bookings, &Evening, &Console);
    println!("\n{report}");
}
