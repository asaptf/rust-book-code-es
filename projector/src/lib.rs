//! Una sesión que pasa por los estados "programada → venta abierta → cerrada"
//! y la interpretación de los comandos de la taquilla con patrones.

use std::marker::PhantomData;

/// El estado de una sesión. Solo los tipos de este crate pueden ser estados.
pub trait State: sealed::Sealed {
    /// El nombre del estado, para el log.
    const NAME: &'static str;
}

mod sealed {
    pub trait Sealed {}
}

/// La sesión está programada, las entradas no están a la venta.
#[derive(Debug)]
pub enum Scheduled {}
/// La venta está abierta.
#[derive(Debug)]
pub enum Open {}
/// La venta está cerrada, la sesión está en curso o ya terminó.
#[derive(Debug)]
pub enum Closed {}

impl sealed::Sealed for Scheduled {}
impl sealed::Sealed for Open {}
impl sealed::Sealed for Closed {}

impl State for Scheduled {
    const NAME: &'static str = "programada";
}
impl State for Open {
    const NAME: &'static str = "venta abierta";
}
impl State for Closed {
    const NAME: &'static str = "cerrada";
}

/// Una sesión en el estado `S`. El estado existe solo en el tipo, no en memoria.
#[derive(Debug)]
pub struct Screening<S: State> {
    film: String,
    seats: u32,
    sold: u32,
    state: PhantomData<S>,
}

impl<S: State> Screening<S> {
    pub fn film(&self) -> &str {
        &self.film
    }

    pub fn sold(&self) -> u32 {
        self.sold
    }

    pub fn status(&self) -> &'static str {
        S::NAME
    }

    fn into_state<T: State>(self) -> Screening<T> {
        Screening { film: self.film, seats: self.seats, sold: self.sold, state: PhantomData }
    }
}

impl Screening<Scheduled> {
    pub fn new(film: &str, seats: u32) -> Screening<Scheduled> {
        Screening { film: film.to_string(), seats, sold: 0, state: PhantomData }
    }

    /// Abre la venta. El valor anterior se consume.
    pub fn open_sales(self) -> Screening<Open> {
        self.into_state()
    }
}

impl Screening<Open> {
    /// Vende `count` entradas si hay asientos suficientes.
    pub fn sell(&mut self, count: u32) -> Result<u32, SellError> {
        let free = self.seats - self.sold;
        if count == 0 || count > free {
            return Err(SellError { asked: count, free });
        }
        self.sold += count;
        Ok(self.seats - self.sold)
    }

    pub fn close_sales(self) -> Screening<Closed> {
        self.into_state()
    }
}

/// No hay asientos suficientes o se piden cero entradas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SellError {
    pub asked: u32,
    pub free: u32,
}

/// Un comando de la taquilla.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Sell(u32),
    Close,
    Report,
}

/// Interpreta una línea como "vender 3", "cerrar" o "informe".
pub fn parse_command(line: &str) -> Option<Command> {
    let words: Vec<&str> = line.split_whitespace().collect();
    match words.as_slice() {
        ["vender", count] => {
            let Ok(count) = count.parse::<u32>() else {
                return None;
            };
            Some(Command::Sell(count))
        }
        ["cerrar"] => Some(Command::Close),
        ["informe" | "inf"] => Some(Command::Report),
        _ => None,
    }
}

/// En palabras: cuántas entradas se vendieron ("билет" es "entrada" en ruso).
pub fn describe(sold: u32) -> String {
    let word = match (sold % 10, sold % 100) {
        (_, 11..=14) => "билетов",
        (1, _) => "билет",
        (2..=4, _) => "билета",
        _ => "билетов",
    };
    format!("{sold} {word}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sells_until_full() {
        let mut screening = Screening::new("Stalker", 5).open_sales();
        assert_eq!(screening.sell(3), Ok(2));
        assert_eq!(screening.sell(3), Err(SellError { asked: 3, free: 2 }));
        let closed = screening.close_sales();
        assert_eq!((closed.sold(), closed.status()), (3, "cerrada"));
        assert_eq!(
            std::mem::size_of::<Screening<Open>>(),
            std::mem::size_of::<Screening<Closed>>()
        );
    }

    #[test]
    fn parses_commands() {
        assert_eq!(parse_command("vender 2"), Some(Command::Sell(2)));
        assert_eq!(parse_command(" inf "), Some(Command::Report));
        assert_eq!(parse_command("vender dos"), None);
        assert_eq!(parse_command("vender 2 3"), None);
        assert_eq!(
            [1, 2, 5, 11, 21, 112].map(describe),
            ["1 билет", "2 билета", "5 билетов", "11 билетов", "21 билет", "112 билетов"]
        );
    }
}
