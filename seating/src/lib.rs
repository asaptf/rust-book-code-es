//! Asignación de asientos a un grupo de espectadores en la sala.

use std::cmp::Reverse;

/// Un asiento de la sala. Las filas y los asientos se numeran desde uno.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Seat {
    pub row: usize,
    pub number: usize,
}

/// La sala: un rectángulo de filas en el que cada asiento está libre u ocupado.
#[derive(Debug, Clone)]
pub struct Hall {
    taken: Vec<Vec<bool>>,
}

impl Hall {
    /// Una sala vacía de `rows` filas con `seats` asientos cada una.
    pub fn new(rows: usize, seats: usize) -> Hall {
        Hall { taken: vec![vec![false; seats]; rows] }
    }

    /// Marca el asiento como ocupado. Los asientos de fuera de la sala se ignoran.
    pub fn take(&mut self, seat: Seat) {
        if let Some(cell) = self.cell_mut(seat) {
            *cell = true;
        }
    }

    /// Si el asiento está libre. Un asiento de fuera de la sala no lo está.
    pub fn is_free(&self, seat: Seat) -> bool {
        seat.row >= 1
            && seat.number >= 1
            && self.taken.get(seat.row - 1).and_then(|row| row.get(seat.number - 1)) == Some(&false)
    }

    pub fn rows(&self) -> usize {
        self.taken.len()
    }

    pub fn seats_per_row(&self) -> usize {
        self.taken.first().map_or(0, Vec::len)
    }

    fn cell_mut(&mut self, seat: Seat) -> Option<&mut bool> {
        let row = self.taken.get_mut(seat.row.checked_sub(1)?)?;
        row.get_mut(seat.number.checked_sub(1)?)
    }
}

/// Busca para un grupo `size` asientos seguidos en una misma fila.
///
/// Reglas, por orden de importancia:
/// 1. Todos los asientos en una misma fila, seguidos.
/// 2. Después de sentar al grupo no queda en la fila ningún asiento libre suelto que no
///    hubiera antes: un asiento así ya no lo compra nadie.
/// 3. La fila más cercana al centro; de dos iguales, la más alejada de la pantalla.
/// 4. En la fila, lo más cerca posible del centro; si hay empate, a la izquierda.
///
/// `None` si no se puede sentar al grupo.
pub fn allocate(hall: &Hall, size: usize) -> Option<Vec<Seat>> {
    let (rows, seats) = (hall.rows(), hall.seats_per_row());
    if size == 0 || size > seats {
        return None;
    }
    let block = |row: usize, first: usize| -> Vec<Seat> {
        (first..first + size).map(|number| Seat { row, number }).collect()
    };
    (1..=rows)
        .flat_map(|row| (1..=seats - size + 1).map(move |first| (row, first)))
        .filter(|&(row, first)| {
            let candidate = block(row, first);
            candidate.iter().all(|&seat| hall.is_free(seat)) && !leaves_orphan(hall, &candidate)
        })
        .min_by_key(|&(row, first)| {
            (
                // Distancias por dos, para que el centro entre dos filas sea un entero.
                (2 * row).abs_diff(rows + 1),
                Reverse(row),
                (2 * first + size - 1).abs_diff(seats + 1),
                first,
            )
        })
        .map(|(row, first)| block(row, first))
}

/// Si el bloque deja un nuevo asiento libre suelto a su izquierda o a su derecha.
fn leaves_orphan(hall: &Hall, block: &[Seat]) -> bool {
    let (Some(first), Some(last)) = (block.first(), block.last()) else {
        return false;
    };
    let row = first.row;
    let free = |number: usize| number >= 1 && hall.is_free(Seat { row, number });
    let left_orphan = first.number >= 2 && free(first.number - 1) && !free(first.number - 2);
    let right_orphan = free(last.number + 1) && !free(last.number + 2);
    left_orphan || right_orphan
}
