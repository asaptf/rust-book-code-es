//! Sentamos a un grupo en una sala de cine. La sala es un rectángulo de asientos,
//! `true` significa "el asiento está ocupado". Primero intentamos sentar a todos juntos,
//! en las filas más cercanas al centro; si no se puede, dividimos el grupo.

/// Filas de la sala.
pub const ROWS: usize = 5;
/// Asientos por fila.
pub const COLS: usize = 8;

/// La sala: `hall[row][col]`, las filas y los asientos se cuentan desde cero.
pub type Hall = [[bool; COLS]; ROWS];

/// Varios asientos seguidos: la fila, el primer asiento y cuántos son.
pub type Block = (usize, usize, usize);

/// El orden en que elegimos las filas: de la central hacia los extremos.
/// Para cinco filas es 2, 3, 1, 4, 0.
pub fn row_order(rows: usize) -> Vec<usize> {
    let mut order = Vec::with_capacity(rows);
    if rows == 0 {
        return order;
    }
    let center = (rows - 1) / 2;
    order.push(center);

    let mut step = 1;
    while order.len() < rows {
        if center + step < rows {
            order.push(center + step);
        }
        if step <= center {
            order.push(center - step);
        }
        step += 1;
    }
    order
}

/// Busca `n` asientos libres seguidos, recorriendo las filas del centro a los extremos.
/// Devuelve la fila y el número del primer asiento, o `None` si no hay asientos así.
pub fn find_block(hall: Hall, n: usize) -> Option<(usize, usize)> {
    if n == 0 || n > COLS {
        return None;
    }
    for row in row_order(ROWS) {
        let mut free_in_a_row = 0;
        for (col, taken) in hall[row].into_iter().enumerate() {
            if taken {
                free_in_a_row = 0;
                continue;
            }
            free_in_a_row += 1;
            if free_in_a_row == n {
                return Some((row, col + 1 - n));
            }
        }
    }
    None
}

/// Sienta a un grupo de `n` personas. Si no caben todas juntas, divide
/// el grupo: cada vez ocupa el tramo libre más largo de una fila.
///
/// Devuelve la sala nueva y los bloques ocupados. Si hay menos asientos que personas,
/// devuelve `None` y la sala original se queda como estaba.
pub fn seat_group(hall: Hall, n: usize) -> Option<(Hall, Vec<Block>)> {
    let mut hall = hall;
    let mut blocks = Vec::new();
    let mut left = n;

    while left > 0 {
        let mut size = left.min(COLS);
        let (row, start) = loop {
            if size == 0 {
                return None; // no quedan asientos libres
            }
            if let Some(found) = find_block(hall, size) {
                break found;
            }
            size -= 1;
        };

        for seat in hall[row].iter_mut().skip(start).take(size) {
            *seat = true;
        }
        blocks.push((row, start, size));
        left -= size;
    }
    Some((hall, blocks))
}

/// Precio de un asiento en kopeks: las dos filas junto a la pantalla son más baratas.
pub fn seat_price(row: usize) -> u64 {
    if row < 2 { 35_000 } else { 50_000 }
}

/// Cuánto cuestan todos los asientos de los bloques, en kopeks. `None` si la suma
/// no cabe en un `u64` (en esta sala no va a pasar, pero la función
/// no lo sabe).
pub fn total_price(blocks: &[Block]) -> Option<u64> {
    let mut total: u64 = 0;
    for &(row, _, size) in blocks {
        let seats = u64::try_from(size).ok()?;
        total = total.checked_add(seat_price(row).checked_mul(seats)?)?;
    }
    Some(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EMPTY: Hall = [[false; COLS]; ROWS];

    fn taken_seats(hall: Hall) -> usize {
        let mut count = 0;
        for row in hall {
            for taken in row {
                if taken {
                    count += 1;
                }
            }
        }
        count
    }

    #[test]
    fn rows_go_from_center_to_edges() {
        assert_eq!(row_order(5), vec![2, 3, 1, 4, 0]);
        assert_eq!(row_order(4), vec![1, 2, 0, 3]);
        assert_eq!(row_order(1), vec![0]);
        assert_eq!(row_order(0), Vec::<usize>::new());
    }

    #[test]
    fn every_row_appears_exactly_once() {
        for rows in 0..=50 {
            let mut order = row_order(rows);
            order.sort_unstable();
            let expected: Vec<usize> = (0..rows).collect();
            assert_eq!(order, expected, "rows = {rows}");
        }
    }

    #[test]
    fn empty_hall_seats_in_center_row() {
        assert_eq!(find_block(EMPTY, 3), Some((2, 0)));
    }

    #[test]
    fn impossible_sizes_find_nothing() {
        assert_eq!(find_block(EMPTY, 0), None);
        assert_eq!(find_block(EMPTY, COLS + 1), None);
    }

    #[test]
    fn block_skips_taken_seats() {
        let mut hall = EMPTY;
        hall[2][3] = true; // en la fila central están libres 0..3 y 4..8
        assert_eq!(find_block(hall, 4), Some((2, 4)));
        assert_eq!(find_block(hall, 5), Some((3, 0)));
    }

    #[test]
    fn whole_row_fits_exactly() {
        assert_eq!(find_block(EMPTY, COLS), Some((2, 0)));
    }

    #[test]
    fn group_sits_together_when_possible() {
        let (hall, blocks) = seat_group(EMPTY, 4).unwrap();
        assert_eq!(blocks, vec![(2, 0, 4)]);
        assert_eq!(taken_seats(hall), 4);
    }

    #[test]
    fn big_group_is_split() {
        let (hall, blocks) = seat_group(EMPTY, COLS + 3).unwrap();
        assert_eq!(blocks, vec![(2, 0, COLS), (3, 0, 3)]);
        assert_eq!(taken_seats(hall), COLS + 3);
    }

    #[test]
    fn nobody_is_seated_twice() {
        let mut hall = EMPTY;
        hall[2][1] = true;
        hall[3][6] = true;
        for n in 1..=ROWS * COLS - 2 {
            let (after, _) = seat_group(hall, n).unwrap();
            assert_eq!(taken_seats(after), 2 + n, "n = {n}");
        }
    }

    #[test]
    fn full_hall_leaves_original_untouched() {
        let mut hall = EMPTY;
        hall[0][0] = true;
        assert_eq!(seat_group(hall, ROWS * COLS), None);
        assert_eq!(taken_seats(hall), 1);
    }

    #[test]
    fn prices_depend_on_row() {
        assert_eq!(seat_price(0), 35_000);
        assert_eq!(seat_price(2), 50_000);
        assert_eq!(total_price(&[(1, 0, 2), (2, 4, 3)]), Some(2 * 35_000 + 3 * 50_000));
        assert_eq!(total_price(&[]), Some(0));
    }
}
