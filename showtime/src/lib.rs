//! Una sesión de cine: la sala, el precio de la entrada y la recaudación. El capítulo 10
//! reúne en structs los datos de los capítulos anteriores y convierte funciones en métodos.

use std::fmt;

/// Dinero en kopeks. El campo es privado: desde fuera no se puede crear un `Money`
/// a partir de un número cualquiera ni sumar por error dinero y asientos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Money(u64);

impl Money {
    /// Cero rublos.
    pub const ZERO: Money = Money(0);

    /// Una cantidad entera de rublos.
    pub fn rubles(rubles: u32) -> Money {
        Money(u64::from(rubles) * 100)
    }

    /// La cantidad en kopeks.
    pub fn kopecks(self) -> u64 {
        self.0
    }

    /// La suma de dos cantidades.
    pub fn plus(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }

    /// El precio con un descuento del `percent` por ciento. Los kopeks se redondean hacia
    /// abajo, a favor del espectador. Un descuento de más del 100% cuenta como 100%.
    pub fn percent_off(self, percent: u8) -> Money {
        let keep = 100 - u64::from(percent.min(100));
        Money(self.0 * keep / 100)
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{:02} ₽", self.0 / 100, self.0 % 100)
    }
}

/// Una sala: el nombre y los asientos; `true` significa "ocupado".
#[derive(Debug, Clone)]
pub struct Hall {
    name: String,
    seats: Vec<Vec<bool>>,
}

impl Hall {
    /// Una sala vacía de `rows` filas con `cols` asientos cada una.
    pub fn new(name: &str, rows: usize, cols: usize) -> Hall {
        Hall { name: name.to_string(), seats: vec![vec![false; cols]; rows] }
    }

    /// El nombre de la sala.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Cuántos asientos quedan libres.
    pub fn free_seats(&self) -> usize {
        self.seats.iter().map(|row| row.iter().filter(|&&taken| !taken).count()).sum()
    }

    /// Ocupa un asiento. `false` si el asiento no existe o ya está ocupado.
    pub fn take(&mut self, row: usize, col: usize) -> bool {
        match self.seats.get_mut(row).and_then(|r| r.get_mut(col)) {
            Some(seat) if !*seat => {
                *seat = true;
                true
            }
            _ => false,
        }
    }
}

/// Una sesión: la película, la sala, el precio de la entrada y la recaudación.
#[derive(Debug)]
pub struct Show {
    title: String,
    time: String,
    hall: Hall,
    price: Money,
    revenue: Money,
}

impl Show {
    /// Empieza a montar una sesión. Sin sala y sin precio no se puede terminar.
    pub fn builder(title: &str) -> ShowBuilder {
        ShowBuilder {
            title: title.to_string(),
            time: String::from("00:00"),
            hall: None,
            price: None,
        }
    }

    /// El título de la película.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// La sala, solo para lectura.
    pub fn hall(&self) -> &Hall {
        &self.hall
    }

    /// La recaudación de la sesión.
    pub fn revenue(&self) -> Money {
        self.revenue
    }

    /// Vende la entrada de un asiento con un descuento del `percent` por ciento y devuelve
    /// el precio. `None` si el asiento está ocupado o no existe.
    pub fn sell(&mut self, row: usize, col: usize, percent: u8) -> Option<Money> {
        if !self.hall.take(row, col) {
            return None;
        }
        let paid = self.price.percent_off(percent);
        self.revenue = self.revenue.plus(paid);
        Some(paid)
    }

    /// Una línea para la cartelera.
    pub fn summary(&self) -> String {
        format!("{} \"{}\", {}, entrada {}", self.time, self.title, self.hall.name(), self.price)
    }
}

/// El builder de la sesión: los parámetros opcionales se dan encadenando llamadas.
#[derive(Debug)]
pub struct ShowBuilder {
    title: String,
    time: String,
    hall: Option<Hall>,
    price: Option<Money>,
}

impl ShowBuilder {
    /// La hora de inicio, `00:00` por defecto.
    pub fn time(mut self, time: &str) -> ShowBuilder {
        self.time = time.to_string();
        self
    }

    /// La sala de la sesión.
    pub fn hall(mut self, hall: Hall) -> ShowBuilder {
        self.hall = Some(hall);
        self
    }

    /// El precio de la entrada.
    pub fn price(mut self, price: Money) -> ShowBuilder {
        self.price = Some(price);
        self
    }

    /// La sesión terminada, o `None` si falta la sala o el precio.
    pub fn build(self) -> Option<Show> {
        Some(Show {
            title: self.title,
            time: self.time,
            hall: self.hall?,
            price: self.price?,
            revenue: Money::ZERO,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn money_displays_rubles_and_kopecks() {
        assert_eq!(Money::rubles(350).to_string(), "350,00 ₽");
        assert_eq!(Money::rubles(350).percent_off(15).to_string(), "297,50 ₽");
    }

    #[test]
    fn discount_rounds_down() {
        // 333.33 ₽ − 15% = 283.3305 ₽ → 283.33 ₽
        assert_eq!(Money(33_333).percent_off(15), Money(28_333));
        assert_eq!(Money::rubles(100).percent_off(200), Money::ZERO);
    }

    #[test]
    fn seat_is_sold_once() {
        let mut show = Show::builder("Stalker")
            .hall(Hall::new("Sala 1", 2, 3))
            .price(Money::rubles(400))
            .build()
            .expect("la sala y el precio están puestos");
        assert_eq!(show.sell(0, 1, 0), Some(Money::rubles(400)));
        assert_eq!(show.sell(0, 1, 0), None);
        assert_eq!(show.sell(5, 0, 0), None);
        assert_eq!(show.sell(1, 2, 50), Some(Money::rubles(200)));
        assert_eq!(show.revenue(), Money::rubles(600));
        assert_eq!(show.hall().free_seats(), 4);
    }

    #[test]
    fn builder_needs_hall_and_price() {
        assert!(Show::builder("Hermano").price(Money::rubles(300)).build().is_none());
        assert!(Show::builder("Hermano").hall(Hall::new("Sala 2", 1, 1)).build().is_none());
    }
}
