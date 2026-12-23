//! Horario de las sesiones en las salas de un cine.
//!
//! Entre dos sesiones de una misma sala hace falta una pausa para la limpieza. Las reglas
//! están escritas como tests en `tests/plan.rs`: con ellos empezó la tarea.

/// Cuántos minutos hacen falta para limpiar la sala entre sesiones.
pub const CLEANING: u32 = 15;

/// Número de la sesión en el horario; se asigna al añadirla.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SessionId(pub u32);

/// Una sesión: sala, comienzo y duración, en minutos desde el inicio de la semana.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Session {
    pub hall: u32,
    pub start: u32,
    pub length: u32,
}

impl Session {
    /// Minuto en que la sala vuelve a estar libre: el final de la sesión más la limpieza.
    /// Contamos en `u64` para que una sesión al final de la semana no desborde `u32`.
    fn free_from(&self) -> u64 {
        u64::from(self.start) + u64::from(self.length) + u64::from(CLEANING)
    }

    /// Si dos sesiones chocan entre sí.
    fn clashes(&self, other: &Session) -> bool {
        self.hall == other.hall
            && u64::from(self.start) < other.free_from()
            && u64::from(other.start) < self.free_from()
    }
}

/// Por qué no se ha añadido la sesión.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddError {
    /// Choca con otra sesión de la misma sala; se nombra la que empieza antes.
    Overlap { with: SessionId },
    /// Sesión de duración cero.
    Empty,
}

/// Horario de una semana.
#[derive(Debug, Default)]
pub struct Schedule {
    sessions: Vec<(SessionId, Session)>,
    next_id: u32,
}

impl Schedule {
    pub fn new() -> Self {
        Self::default()
    }

    /// Añade una sesión y devuelve su número.
    ///
    /// ```
    /// use hallplan::{AddError, Schedule, Session};
    ///
    /// let mut plan = Schedule::new();
    /// let dune = plan.add(Session { hall: 1, start: 600, length: 120 }).unwrap();
    /// // 720 es el final de "Dune"; en 735 la sala ya está limpia.
    /// assert!(plan.add(Session { hall: 1, start: 735, length: 90 }).is_ok());
    /// assert_eq!(
    ///     plan.add(Session { hall: 1, start: 730, length: 90 }),
    ///     Err(AddError::Overlap { with: dune }),
    /// );
    /// ```
    pub fn add(&mut self, session: Session) -> Result<SessionId, AddError> {
        if session.length == 0 {
            return Err(AddError::Empty);
        }
        let first_clash = self
            .sessions
            .iter()
            .filter(|(_, other)| session.clashes(other))
            .min_by_key(|(_, other)| other.start);
        if let Some((with, _)) = first_clash {
            return Err(AddError::Overlap { with: *with });
        }
        let id = SessionId(self.next_id);
        self.next_id += 1;
        self.sessions.push((id, session));
        Ok(id)
    }

    /// Las sesiones de una sala, por orden de comienzo.
    pub fn hall(&self, hall: u32) -> Vec<Session> {
        let mut list: Vec<Session> =
            self.sessions.iter().map(|(_, s)| *s).filter(|s| s.hall == hall).collect();
        list.sort_by_key(|s| s.start);
        list
    }
}
