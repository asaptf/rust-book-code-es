//! Recordatorios de la sesión por SMS. La hora y la pasarela están detrás de traits para
//! poder sustituirlas en los tests.

use std::fmt;

/// Minutos desde la medianoche.
pub type Minutes = u32;

/// Una fuente de la hora actual.
pub trait Clock {
    fn now(&self) -> Minutes;
}

/// Pasarela de SMS. Un texto de más de [`SMS_LIMIT`] caracteres lo envía en varios
/// mensajes y cobra cada uno por separado, así que no escribimos textos más largos.
pub trait Sms {
    fn send(&self, phone: &str, text: &str) -> Result<(), SmsError>;
}

/// Por qué la pasarela no ha enviado el mensaje.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SmsError {
    /// El número no existe; no tiene sentido repetir.
    BadNumber,
    /// La pasarela no está disponible; esta vez tampoco se podrá enviar a los demás.
    Unavailable,
}

/// Una reserva de la que quizá haya que enviar un recordatorio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Booking {
    pub phone: String,
    pub film: String,
    pub starts_at: Minutes,
    pub reminded: bool,
}

/// Caracteres de un SMS si lleva '…', 'ó', cirílico u otro signo que no esté en GSM-7.
pub const SMS_LIMIT: usize = 70;

/// Con cuántos minutos de antelación enviamos el recordatorio.
pub const AHEAD: Minutes = 60;

/// Resultado de una pasada.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub sent: Vec<String>,
    pub bad_numbers: Vec<String>,
    /// Sin enviar porque la pasarela no está disponible; se intentará en la próxima pasada.
    pub postponed: Vec<String>,
}

/// Texto del recordatorio, de [`SMS_LIMIT`] caracteres como mucho: un título largo se
/// recorta y termina en puntos suspensivos.
pub fn message(booking: &Booking) -> String {
    let (hours, minutes) = (booking.starts_at / 60, booking.starts_at % 60);
    let text = |film: &str| format!("\"{film}\" hoy a las {hours:02}:{minutes:02}. ¡Te esperamos!");
    let full = text(&booking.film);
    let extra = full.chars().count().saturating_sub(SMS_LIMIT);
    if extra == 0 {
        return full;
    }
    let keep = booking.film.chars().count().saturating_sub(extra + 1);
    let short: String = booking.film.chars().take(keep).chain(['…']).collect();
    text(&short)
}

/// Envía recordatorios de las sesiones que empiezan en la próxima hora a quienes aún no lo
/// han recibido. Las reservas avisadas con éxito se marcan como `reminded`.
///
/// Un número incorrecto no afecta a los demás. Si la pasarela no está disponible, los
/// recordatorios restantes se aplazan a la próxima pasada, sin más intentos de envío.
pub fn remind(bookings: &mut [Booking], clock: &impl Clock, sms: &impl Sms) -> Report {
    let now = clock.now();
    let mut report = Report::default();
    let mut gateway_down = false;
    for booking in bookings.iter_mut() {
        let due = booking.starts_at > now && booking.starts_at - now <= AHEAD;
        if booking.reminded || !due {
            continue;
        }
        if gateway_down {
            report.postponed.push(booking.phone.clone());
            continue;
        }
        match sms.send(&booking.phone, &message(booking)) {
            Ok(()) => {
                booking.reminded = true;
                report.sent.push(booking.phone.clone());
            }
            Err(SmsError::BadNumber) => report.bad_numbers.push(booking.phone.clone()),
            Err(SmsError::Unavailable) => {
                gateway_down = true;
                report.postponed.push(booking.phone.clone());
            }
        }
    }
    report
}

impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "enviados: {}", self.sent.len())?;
        for phone in &self.sent {
            writeln!(f, "  {phone}")?;
        }
        writeln!(f, "números incorrectos: {}", self.bad_numbers.len())?;
        for phone in &self.bad_numbers {
            writeln!(f, "  {phone}")?;
        }
        write!(f, "aplazados: {}", self.postponed.len())?;
        for phone in &self.postponed {
            write!(f, "\n  {phone}")?;
        }
        Ok(())
    }
}
