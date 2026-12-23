//! Una fila de la sala. El módulo es privado: fuera del crate las filas no se ven.

/// Una fila de asientos; `true` significa que el asiento está vendido.
#[derive(Debug, Clone)]
pub(super) struct Row {
    seats: Vec<bool>,
}

impl Row {
    pub(super) fn new(seats: usize) -> Row {
        Row { seats: vec![false; seats] }
    }

    /// Ocupa un asiento (se cuentan desde uno). `None` si no existe ese asiento,
    /// `Some(false)` si ya está ocupado.
    pub(super) fn take(&mut self, seat: usize) -> Option<bool> {
        let place = self.seats.get_mut(seat.checked_sub(1)?)?;
        if *place {
            return Some(false);
        }
        *place = true;
        Some(true)
    }

    pub(super) fn free(&self) -> usize {
        self.seats.iter().filter(|taken| !**taken).count()
    }
}
