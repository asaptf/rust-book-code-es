//! Reglas para asignar asientos. Estos tests se escribieron antes que la implementación.

use seating::{Hall, Seat, allocate};

fn seats(row: usize, numbers: std::ops::RangeInclusive<usize>) -> Vec<Seat> {
    numbers.map(|number| Seat { row, number }).collect()
}

#[test]
fn empty_hall_puts_the_group_in_the_middle() {
    let hall = Hall::new(5, 10);
    assert_eq!(allocate(&hall, 2), Some(seats(3, 5..=6)));
}

#[test]
fn odd_group_in_even_row_leans_left() {
    let hall = Hall::new(5, 10);
    assert_eq!(allocate(&hall, 3), Some(seats(3, 4..=6)));
}

#[test]
fn even_number_of_rows_prefers_the_farther_of_two_middle_rows() {
    let hall = Hall::new(4, 10);
    assert_eq!(allocate(&hall, 2), Some(seats(3, 5..=6)));
}

#[test]
fn taken_middle_moves_the_group_aside_in_the_same_row() {
    let mut hall = Hall::new(5, 10);
    for number in 4..=7 {
        hall.take(Seat { row: 3, number });
    }
    // Están libres 1–3 y 8–10, igual de lejos del centro: elegimos el izquierdo.
    assert_eq!(allocate(&hall, 3), Some(seats(3, 1..=3)));
}

#[test]
fn a_better_row_is_skipped_rather_than_leaving_a_single_seat() {
    let mut hall = Hall::new(5, 10);
    for number in 4..=7 {
        hall.take(Seat { row: 3, number });
    }
    // En la tercera fila, dos personas dejarían suelto el asiento 1, 3, 8 o 10.
    assert_eq!(allocate(&hall, 2), Some(seats(4, 5..=6)));
}

#[test]
fn never_leaves_a_single_empty_seat() {
    let mut hall = Hall::new(1, 6);
    hall.take(Seat { row: 1, number: 1 });
    // Los asientos 2–6 están libres. Un grupo de cuatro en 2–5 dejaría suelto el 6;
    // en 3–6, el 2. No se les puede sentar, aunque asientos no faltan.
    assert_eq!(allocate(&hall, 4), None);
}

#[test]
fn an_already_single_seat_does_not_block_the_row() {
    let mut hall = Hall::new(1, 5);
    hall.take(Seat { row: 1, number: 2 });
    // El asiento 1 ya estaba suelto sin nosotros. El grupo de tres se sienta en 3–5.
    assert_eq!(allocate(&hall, 3), Some(seats(1, 3..=5)));
}

#[test]
fn group_larger_than_a_row_or_empty_is_not_seated() {
    let hall = Hall::new(5, 10);
    assert_eq!(allocate(&hall, 11), None);
    assert_eq!(allocate(&hall, 0), None);
}

#[test]
fn full_middle_row_sends_the_group_one_row_back() {
    let mut hall = Hall::new(5, 10);
    for number in 1..=10 {
        hall.take(Seat { row: 3, number });
    }
    assert_eq!(allocate(&hall, 2), Some(seats(4, 5..=6)));
}

#[test]
fn rule_two_wins_even_when_it_keeps_a_lone_viewer_out() {
    // Consecuencia de la regla 2, hallada al comparar salas al azar: en una fila de dos,
    // una persona sola dejaría suelto el asiento de al lado. Sentarla o no lo decide la
    // taquilla, no la implementación. Mientras la regla sea esta, el test lo deja fijado.
    let hall = Hall::new(3, 2);
    assert_eq!(allocate(&hall, 1), None);
}
