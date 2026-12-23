//! La taquilla de un cine con las colecciones de la biblioteca estándar. Capítulo 13.
//!
//! - `BTreeMap`: las sesiones, ordenadas por hora;
//! - `HashMap`: las reservas por nombre del espectador;
//! - `HashSet`: los asientos ocupados;
//! - `VecDeque`: la lista de espera.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::fmt;

/// Hora de la sesión, en minutos desde la medianoche.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Time(u16);

impl Time {
    /// La hora `hours:minutes`.
    pub fn at(hours: u8, minutes: u8) -> Time {
        Time(u16::from(hours) * 60 + u16::from(minutes))
    }
}

impl fmt::Display for Time {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}:{:02}", self.0 / 60, self.0 % 60)
    }
}

/// Un asiento de la sala: fila y número, los dos a partir de uno.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Seat {
    pub row: u8,
    pub number: u8,
}

impl fmt::Display for Seat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-{}", self.row, self.number)
    }
}

/// Por qué no se pudo reservar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookError {
    /// El asiento ya está ocupado.
    Taken(Seat),
}

impl fmt::Display for BookError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BookError::Taken(seat) => write!(f, "el asiento {seat} ya está ocupado"),
        }
    }
}

impl std::error::Error for BookError {}

/// La cartelera de una sala.
#[derive(Debug, Default)]
pub struct Schedule {
    shows: BTreeMap<Time, String>,
}

impl Schedule {
    /// Pone una película a una hora. Si a esa hora ya había otra, la devuelve.
    pub fn add(&mut self, time: Time, title: &str) -> Option<String> {
        self.shows.insert(time, title.to_string())
    }

    /// Todas las sesiones a partir de `from`, por hora.
    pub fn from(&self, from: Time) -> Vec<(Time, &str)> {
        self.shows.range(from..).map(|(time, title)| (*time, title.as_str())).collect()
    }

    /// La próxima sesión, no antes de `now`.
    pub fn next(&self, now: Time) -> Option<(Time, &str)> {
        self.from(now).first().copied()
    }
}

/// Las reservas de una sesión.
#[derive(Debug, Default)]
pub struct Bookings {
    by_name: HashMap<String, Vec<Seat>>,
    taken: HashSet<Seat>,
    waitlist: VecDeque<String>,
}

impl Bookings {
    /// Reserva un asiento a nombre de un espectador.
    pub fn book(&mut self, name: &str, seat: Seat) -> Result<(), BookError> {
        if !self.taken.insert(seat) {
            return Err(BookError::Taken(seat));
        }
        self.by_name.entry(name.to_string()).or_default().push(seat);
        Ok(())
    }

    /// Los asientos de un espectador, si ha reservado algo.
    pub fn seats_of(&self, name: &str) -> Option<&[Seat]> {
        self.by_name.get(name).map(Vec::as_slice)
    }

    /// Indica si el asiento está ocupado.
    pub fn is_taken(&self, seat: Seat) -> bool {
        self.taken.contains(&seat)
    }

    /// Pone a un espectador al final de la lista de espera, si aún no está en ella.
    pub fn wait(&mut self, name: &str) {
        if !self.waitlist.iter().any(|waiting| waiting == name) {
            self.waitlist.push_back(name.to_string());
        }
    }

    /// Anula todas las reservas de un espectador. Reparte los asientos libres, de uno en
    /// uno, entre quienes llevan más tiempo esperando. Devuelve a quién le tocó cada uno.
    pub fn cancel(&mut self, name: &str) -> Vec<(String, Seat)> {
        let Some(seats) = self.by_name.remove(name) else {
            return Vec::new();
        };
        let mut given = Vec::new();
        for seat in seats {
            self.taken.remove(&seat);
            if let Some(next) = self.waitlist.pop_front() {
                self.taken.insert(seat);
                self.by_name.entry(next.clone()).or_default().push(seat);
                given.push((next, seat));
            }
        }
        given
    }

    /// Cuántos asientos tiene cada espectador, por orden alfabético.
    pub fn report(&self) -> Vec<(&str, usize)> {
        let mut rows: Vec<(&str, usize)> =
            self.by_name.iter().map(|(name, seats)| (name.as_str(), seats.len())).collect();
        rows.sort_unstable();
        rows
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seat(row: u8, number: u8) -> Seat {
        Seat { row, number }
    }

    #[test]
    fn schedule_is_ordered_by_time() {
        let mut day = Schedule::default();
        day.add(Time::at(21, 45), "Solaris");
        day.add(Time::at(12, 0), "El espejo");
        day.add(Time::at(19, 30), "Stalker");
        let titles: Vec<&str> = day.from(Time::at(13, 0)).iter().map(|s| s.1).collect();
        assert_eq!(titles, ["Stalker", "Solaris"]);
        assert_eq!(day.next(Time::at(22, 0)), None);
    }

    #[test]
    fn seat_cannot_be_booked_twice() {
        let mut b = Bookings::default();
        assert_eq!(b.book("Anna", seat(3, 5)), Ok(()));
        assert_eq!(b.book("Boris", seat(3, 5)), Err(BookError::Taken(seat(3, 5))));
        assert_eq!(b.seats_of("Boris"), None);
    }

    #[test]
    fn cancelled_seats_go_to_the_waitlist_in_order() {
        let mut b = Bookings::default();
        b.book("Anna", seat(1, 1)).unwrap();
        b.book("Anna", seat(1, 2)).unwrap();
        b.wait("Boris");
        b.wait("Vera");
        b.wait("Boris");
        let given = b.cancel("Anna");
        assert_eq!(given, [("Boris".to_string(), seat(1, 1)), ("Vera".to_string(), seat(1, 2))]);
        assert_eq!(b.report(), [("Boris", 1), ("Vera", 1)]);
    }
}
