//! Club de espectadores habituales: puntos, salas, cartelera.
//!
//! En la versión original no compilaba ninguna de las tres funciones: E0502, E0499 y E0515.
//! Aquí están arregladas de modo que no hagan falta `clone`, `RefCell` ni `'static`.

use std::cmp::Ordering;

/// Un espectador del club.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Guest {
    pub id: u32,
    pub name: String,
    pub visits: u32,
}

/// El club: los espectadores y el registro de los puntos concedidos.
#[derive(Debug, Default)]
pub struct Club {
    pub guests: Vec<Guest>,
    pub bonus_log: Vec<u32>,
    pub points_issued: u64,
}

/// El registro, aparte de la lista de espectadores: puede cambiar mientras esta se lee.
struct Ledger<'a> {
    log: &'a mut Vec<u32>,
    issued: &'a mut u64,
}

impl Ledger<'_> {
    fn award(&mut self, id: u32) {
        self.log.push(id);
        *self.issued += 100;
    }
}

impl Club {
    /// Da 100 puntos a cada espectador con 10 visitas o más.
    pub fn give_bonuses(&mut self) {
        // El E0502 venía de `self.award(..)`: el método toma `&mut self` entero y el
        // bucle ya tiene `&self.guests`. Separamos el struct en campos: los préstamos
        // de campos distintos son independientes para el compilador.
        let Club { guests, bonus_log, points_issued } = self;
        let mut ledger = Ledger { log: bonus_log, issued: points_issued };
        for guest in guests.iter().filter(|g| g.visits >= 10) {
            ledger.award(guest.id);
        }
    }
}

/// Una sala: su número y la lista de asientos ocupados.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hall {
    pub number: u32,
    pub taken: Vec<u32>,
}

/// Por qué no se ha trasladado al público.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveError {
    /// `from` y `to` son la misma sala.
    SameHall,
    /// Ese índice no existe en la lista de salas.
    NoSuchHall(usize),
}

/// Traslada todos los asientos ocupados de la sala `from` a la `to` (índices en `halls`).
///
/// ```
/// use loyalclub::{Hall, MoveError, move_audience};
///
/// let mut halls = [Hall { number: 1, taken: vec![5] }, Hall { number: 2, taken: vec![] }];
/// assert_eq!(move_audience(&mut halls, 0, 1), Ok(()));
/// assert_eq!(halls[1].taken, [5]);
/// assert_eq!(move_audience(&mut halls, 1, 1), Err(MoveError::SameHall));
/// assert_eq!(move_audience(&mut halls, 0, 7), Err(MoveError::NoSuchHall(7)));
/// ```
pub fn move_audience(halls: &mut [Hall], from: usize, to: usize) -> Result<(), MoveError> {
    for index in [from, to] {
        if index >= halls.len() {
            return Err(MoveError::NoSuchHall(index));
        }
    }
    // E0499: dos `&mut` a un mismo slice. `split_at_mut` lo corta en dos partes que
    // no se solapan, y de cada una se puede tomar un `&mut` propio.
    // (`get_disjoint_mut` hace lo mismo con menos código, pero es estable desde Rust
    // 1.86, y la MSRV del workspace es la 1.85.)
    // Los índices ya están comprobados, así que los `[ ]` de abajo no se salen.
    let (source, target) = match from.cmp(&to) {
        Ordering::Equal => return Err(MoveError::SameHall),
        Ordering::Less => {
            let (left, right) = halls.split_at_mut(to);
            (&mut left[from], &mut right[0])
        }
        Ordering::Greater => {
            let (left, right) = halls.split_at_mut(from);
            (&mut right[0], &mut left[to])
        }
    };
    target.taken.append(&mut source.taken);
    Ok(())
}

/// La cartelera: títulos de películas.
#[derive(Debug, Default)]
pub struct Poster {
    pub films: Vec<String>,
}

impl Poster {
    /// El título más largo, en mayúsculas, para el banner.
    ///
    /// E0515: las mayúsculas son una cadena nueva que no está en `self`, y no se puede
    /// devolver una referencia a ella. Devolvemos `String`. Sin películas, cadena vacía.
    pub fn banner(&self) -> String {
        self.films
            .iter()
            .map(|title| title.to_uppercase())
            .max_by_key(|title| title.chars().count())
            .unwrap_or_default()
    }
}
