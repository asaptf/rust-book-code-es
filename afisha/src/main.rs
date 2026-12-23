//! afisha: el horario de hoy, el título más largo y las sesiones por hora.

use afisha::{OwnedSession, hour, longest_title, parse_schedule};

const SCHEDULE: &str = "\
10:00;El espejo;sala 3
12:30;La infancia de Iván;sala 1
15:00;Stalker;sala 1
línea rota
18:30;Solaris;sala 2
21:00;Andrei Rublev;sala 1
";

fn main() {
    let sessions = parse_schedule(SCHEDULE);
    for s in &sessions {
        println!("{:>5}  {:<21}{}", s.time, s.film, s.hall);
    }
    if let Some(title) = longest_title(&sessions) {
        println!("\ntítulo más largo: {title}");
    }

    let evening: Vec<OwnedSession> = sessions
        .iter()
        .filter(|s| hour(s.time).parse::<u8>().is_ok_and(|h| h >= 18))
        .map(|s| s.to_owned_session())
        .collect();
    println!("sesiones de noche: {}", evening.len());
}
