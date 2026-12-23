//! Cartelera: líneas como `18:30;Stalker;sala 1`, interpretadas sin copiar nada.

/// Una sesión cuyos campos apuntan dentro del texto original.
///
/// `'a` es el tiempo de vida de ese texto: la sesión no puede vivir más que la
/// cadena de la que salió.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Session<'a> {
    pub time: &'a str,
    pub film: &'a str,
    pub hall: &'a str,
}

impl<'a> Session<'a> {
    /// Interpreta una línea. Si hay campos vacíos o `;` de más, devuelve `None`.
    pub fn parse(line: &'a str) -> Option<Session<'a>> {
        let mut parts = line.split(';').map(str::trim);
        let session = Session { time: parts.next()?, film: parts.next()?, hall: parts.next()? };
        let complete = !session.time.is_empty() && !session.film.is_empty();
        (complete && !session.hall.is_empty() && parts.next().is_none()).then_some(session)
    }

    /// Una copia que es dueña de sus cadenas y no depende del texto.
    pub fn to_owned_session(&self) -> OwnedSession {
        OwnedSession {
            time: self.time.to_string(),
            film: self.film.to_string(),
            hall: self.hall.to_string(),
        }
    }
}

/// La misma sesión, pero con cadenas propias.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnedSession {
    pub time: String,
    pub film: String,
    pub hall: String,
}

/// Todas las sesiones del texto; las líneas que no se entienden se omiten.
pub fn parse_schedule(text: &str) -> Vec<Session<'_>> {
    text.lines().filter_map(Session::parse).collect()
}

/// El título de película más largo del horario.
///
/// El resultado vive tanto como el texto, no tanto como el slice de sesiones.
pub fn longest_title<'a>(sessions: &[Session<'a>]) -> Option<&'a str> {
    sessions.iter().map(|s| s.film).max_by_key(|film| film.chars().count())
}

/// La hora de una cadena como "18:30". El tiempo de vida sale de las reglas de elisión.
pub fn hour(time: &str) -> &str {
    time.split_once(':').map_or(time, |(hour, _)| hour)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_skips_bad_lines() {
        let text = String::from("18:30;Andrei Rublev;sala 1\nbasura\n21:00; Solaris ;sala 2\n;;\n");
        let sessions = parse_schedule(&text);
        assert_eq!(sessions.len(), 2);
        assert_eq!(sessions[1].film, "Solaris");
        assert_eq!(longest_title(&sessions), Some("Andrei Rublev"));
        assert_eq!(hour(sessions[1].time), "21");
    }

    #[test]
    fn owned_session_outlives_text() {
        let owned = {
            let text = String::from("10:00;El espejo;sala 3");
            parse_schedule(&text)[0].to_owned_session()
        };
        assert_eq!(owned.film, "El espejo");
    }
}
