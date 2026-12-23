//! La propiedad de las reglas 1 y 2: comprobamos cualquier sala, no nueve elegidas.

use proptest::prelude::*;
use seating::{Hall, Seat, allocate};

/// Una sala de hasta 6 filas de 12 asientos, ocupada al azar, y el tamaño del grupo.
fn hall_and_size() -> impl Strategy<Value = (Hall, usize)> {
    (1..=6usize, 1..=12usize).prop_flat_map(|(rows, seats)| {
        (prop::collection::vec(any::<bool>(), rows * seats), 0..=seats + 1).prop_map(
            move |(taken, size)| {
                let mut hall = Hall::new(rows, seats);
                for (index, _) in taken.iter().enumerate().filter(|(_, taken)| **taken) {
                    hall.take(Seat { row: index / seats + 1, number: index % seats + 1 });
                }
                (hall, size)
            },
        )
    })
}

/// El bloque cumple las reglas 1 y 2: todos los asientos están libres y al lado no
/// aparece un nuevo asiento libre suelto.
fn fits(hall: &Hall, row: usize, first: usize, size: usize) -> bool {
    // Un asiento fuera de la fila, incluido el "cero", cuenta como ocupado.
    let free =
        |number: Option<usize>| number.is_some_and(|number| hall.is_free(Seat { row, number }));
    let last = first + size - 1;
    let lone_left = free(first.checked_sub(1)) && !free(first.checked_sub(2));
    let lone_right = free(Some(last + 1)) && !free(Some(last + 2));
    (first..=last).all(|number| free(Some(number))) && !lone_left && !lone_right
}

proptest! {
    #[test]
    fn a_seated_group_obeys_rules_one_and_two((hall, size) in hall_and_size()) {
        match allocate(&hall, size) {
            Some(block) => {
                prop_assert_eq!(block.len(), size);
                let row = block[0].row;
                for (offset, seat) in block.iter().enumerate() {
                    prop_assert_eq!(seat.row, row);
                    prop_assert_eq!(seat.number, block[0].number + offset);
                }
                prop_assert!(fits(&hall, row, block[0].number, size));
            }
            None => {
                // La negativa es honesta: no hay ni un bloque adecuado en toda la sala.
                let seats = hall.seats_per_row();
                if (1..=seats).contains(&size) {
                    for row in 1..=hall.rows() {
                        for first in 1..=seats - size + 1 {
                            prop_assert!(!fits(&hall, row, first, size), "fila {row}, n.º {first}");
                        }
                    }
                }
            }
        }
    }
}
