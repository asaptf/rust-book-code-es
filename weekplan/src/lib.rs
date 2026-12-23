//! Horario semanal de sesiones por salas: lo mismo que `hallplan`, y además cancelar,
//! mover y copiar un día.
//!
//! Es la versión posterior a la revisión. La regla principal, que entre dos sesiones de
//! una sala hay una pausa para la limpieza, se comprueba en un solo lugar, `first_clash`,
//! y por él pasan todas las formas de poner una sesión: `add`, `shift` y
//! `copy_day`.

/// Minutos que hacen falta para limpiar la sala entre sesiones.
pub const CLEANING: u32 = 15;

/// Minutos que tiene un día.
pub const DAY: u32 = 24 * 60;

/// Días del horario.
pub const DAYS: u32 = 7;

/// Número de una sesión en el horario; se asigna al añadirla.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SessionId(pub u32);

/// Sesión: sala, inicio y duración, en minutos desde el comienzo de la semana.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Session {
    pub hall: u32,
    pub start: u32,
    pub length: u32,
}

impl Session {
    /// Minuto en que la sala vuelve a estar libre: fin de la sesión más la limpieza.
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

/// Por qué el horario no ha cambiado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditError {
    /// La sesión choca con otra de la misma sala; se indica la que empieza antes.
    Overlap { with: SessionId },
    /// Sesión de duración cero.
    Empty,
    /// Esa sesión no está en el horario.
    NoSuchSession(SessionId),
    /// El inicio de la sesión o el número del día cae fuera de la semana.
    OutOfRange,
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

    /// La primera sesión con la que choca `session`. La sesión `skip` no cuenta:
    /// al moverla, una sesión no choca consigo misma.
    fn first_clash(&self, session: &Session, skip: Option<SessionId>) -> Option<SessionId> {
        self.sessions
            .iter()
            .filter(|(id, other)| Some(*id) != skip && session.clashes(other))
            .min_by_key(|(_, other)| other.start)
            .map(|(id, _)| *id)
    }

    fn push(&mut self, session: Session) -> SessionId {
        let id = SessionId(self.next_id);
        self.next_id += 1;
        self.sessions.push((id, session));
        id
    }

    /// Añade una sesión y devuelve su número.
    ///
    /// # Errors
    ///
    /// `Empty` si la sesión dura cero minutos, `OutOfRange` si empieza después
    /// del final de la semana, `Overlap` si choca con otra.
    pub fn add(&mut self, session: Session) -> Result<SessionId, EditError> {
        if session.length == 0 {
            return Err(EditError::Empty);
        }
        if session.start >= DAYS * DAY {
            return Err(EditError::OutOfRange);
        }
        if let Some(with) = self.first_clash(&session, None) {
            return Err(EditError::Overlap { with });
        }
        Ok(self.push(session))
    }

    /// Las sesiones de una sala, por orden de inicio.
    pub fn hall(&self, hall: u32) -> Vec<Session> {
        let mut list: Vec<Session> =
            self.sessions.iter().map(|(_, s)| *s).filter(|s| s.hall == hall).collect();
        list.sort_by_key(|s| s.start);
        list
    }

    /// Cancela una sesión y la devuelve.
    ///
    /// # Errors
    ///
    /// `NoSuchSession` si la sesión no existe: cancelarla dos veces es un fallo del código.
    pub fn cancel(&mut self, id: SessionId) -> Result<Session, EditError> {
        let index = self.index_of(id)?;
        Ok(self.sessions.remove(index).1)
    }

    /// Mueve una sesión `minutes` minutos, también hacia atrás. Si hay un error,
    /// el horario no cambia.
    ///
    /// # Errors
    ///
    /// `NoSuchSession`; `OutOfRange` si el inicio se sale de la semana (también por
    /// debajo de cero); `Overlap` si en el sitio nuevo la sesión choca con otra.
    pub fn shift(&mut self, id: SessionId, minutes: i32) -> Result<(), EditError> {
        let index = self.index_of(id)?;
        let (_, old) = self.sessions[index];
        let start = i64::from(old.start) + i64::from(minutes);
        let start = u32::try_from(start)
            .ok()
            .filter(|start| *start < DAYS * DAY)
            .ok_or(EditError::OutOfRange)?;
        let moved = Session { start, ..old };
        if let Some(with) = self.first_clash(&moved, Some(id)) {
            return Err(EditError::Overlap { with });
        }
        self.sessions[index].1 = moved;
        Ok(())
    }

    /// Copia todas las sesiones del día `from_day` al día `to_day` (contando desde cero)
    /// y devuelve los números de las copias. Se copian todas las sesiones o ninguna.
    ///
    /// # Errors
    ///
    /// `OutOfRange` para un día fuera de `0..DAYS`, `Overlap` si alguna copia
    /// choca con una sesión que ya está en el horario. Copiar un día sobre sí
    /// mismo da siempre `Overlap`: cada copia choca con su original.
    pub fn copy_day(&mut self, from_day: u32, to_day: u32) -> Result<Vec<SessionId>, EditError> {
        if from_day >= DAYS || to_day >= DAYS {
            return Err(EditError::OutOfRange);
        }
        let day = from_day * DAY..(from_day + 1) * DAY;
        let copies: Vec<Session> = self
            .sessions
            .iter()
            .map(|(_, s)| *s)
            .filter(|s| day.contains(&s.start))
            .map(|s| Session { start: s.start - day.start + to_day * DAY, ..s })
            .collect();
        // Primero comprobamos todas las copias y luego las añadimos: si no, al fallar la
        // tercera, las dos primeras ya estarían en el horario. Entre sí las copias no
        // chocan: el día de origen era correcto y todas se mueven lo mismo.
        if let Some(with) = copies.iter().find_map(|copy| self.first_clash(copy, None)) {
            return Err(EditError::Overlap { with });
        }
        Ok(copies.into_iter().map(|copy| self.push(copy)).collect())
    }

    /// Cuántos minutos ocupan la sala las sesiones, sin la limpieza.
    pub fn minutes_booked(&self, hall: u32) -> u64 {
        self.hall(hall).iter().map(|s| u64::from(s.length)).sum()
    }

    fn index_of(&self, id: SessionId) -> Result<usize, EditError> {
        self.sessions.iter().position(|(sid, _)| *sid == id).ok_or(EditError::NoSuchSession(id))
    }
}
