//! La taquilla: venta de una entrada con pago con tarjeta (capítulo 40).
//!
//! El orden: comprobar la clave de idempotencia, ocupar el asiento, cobrar.
//! Si el pago falla, el asiento queda libre.

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::sync::Mutex;
use std::time::Instant;

use tracing::{debug, info, warn};

/// Petición de la taquilla.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SellRequest {
    /// Clave de idempotencia: una por compra.
    pub key: String,
    pub session_id: u32,
    pub seat: u32,
    /// Precio en kopeks.
    pub price: i64,
    /// Adónde enviar la entrada.
    pub customer_email: String,
    /// Token de la tarjeta, del proveedor de pagos.
    pub card_token: String,
}

/// Una entrada vendida.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ticket {
    pub session_id: u32,
    pub seat: u32,
    pub price: i64,
    /// Número de cargo del proveedor.
    pub charge_id: String,
}

/// Error del proveedor de pagos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaymentError {
    pub message: String,
}

impl fmt::Display for PaymentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

/// Proveedor de pagos.
pub trait Payments: Send + Sync {
    /// Cobra `amount` kopeks y devuelve el número de cargo.
    fn charge(&self, card_token: &str, amount: i64) -> Result<String, PaymentError>;
}

/// Proveedor para tests: rechaza las tarjetas cuyo token termina en `0000`.
#[derive(Debug, Default)]
pub struct FakePayments {
    charges: Mutex<u64>,
}

impl Payments for FakePayments {
    fn charge(&self, card_token: &str, amount: i64) -> Result<String, PaymentError> {
        if card_token.ends_with("0000") {
            // Así responden los proveedores reales: el token va en el texto del error.
            return Err(PaymentError {
                message: format!("card {card_token} declined: insufficient funds"),
            });
        }
        let mut n = self.charges.lock().unwrap_or_else(|p| p.into_inner());
        *n += 1;
        Ok(format!("ch_{n:06}_{amount}"))
    }
}

/// Por qué no se ha vendido la entrada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SellError {
    /// El asiento lo ocupa otra compra.
    SeatTaken,
    /// La clave ya se ha usado para otra compra.
    KeyReused,
    /// El pago ha fallado.
    Declined(PaymentError),
}

impl fmt::Display for SellError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SellError::SeatTaken => write!(f, "el asiento está ocupado"),
            SellError::KeyReused => write!(f, "la clave ya se ha usado para otra compra"),
            SellError::Declined(e) => write!(f, "el pago ha fallado: {e}"),
        }
    }
}

impl std::error::Error for SellError {}

#[derive(Default)]
struct State {
    /// Clave → petición y entrada.
    done: HashMap<String, (SellRequest, Ticket)>,
    taken: HashSet<(u32, u32)>,
}

/// Una taquilla con el proveedor de pagos `P`.
pub struct Checkout<P> {
    payments: P,
    state: Mutex<State>,
}

impl<P: Payments> Checkout<P> {
    pub fn new(payments: P) -> Self {
        Self { payments, state: Mutex::new(State::default()) }
    }

    /// Vende una entrada. Con la misma clave y los mismos datos devuelve la misma entrada.
    ///
    /// Escribe un span `sell` con la sesión, el asiento y la clave, y cuenta los
    /// resultados en la métrica `checkout_sales_total`. El correo y el token de la tarjeta
    /// no los escribe en ningún sitio: ni en los logs ni en las etiquetas de las métricas.
    #[tracing::instrument(
        name = "sell",
        skip_all,
        fields(session = request.session_id, seat = request.seat, key = %request.key),
    )]
    pub fn sell(&self, request: &SellRequest) -> Result<Ticket, SellError> {
        let (outcome, result) = self.try_sell(request);
        metrics::counter!("checkout_sales_total", "outcome" => outcome.label()).increment(1);
        result
    }

    fn try_sell(&self, request: &SellRequest) -> (Outcome, Result<Ticket, SellError>) {
        {
            let mut state = self.state.lock().unwrap_or_else(|p| p.into_inner());
            if let Some((earlier, ticket)) = state.done.get(&request.key) {
                if earlier == request {
                    debug!("petición repetida, la entrada ya está vendida");
                    return (Outcome::Repeat, Ok(ticket.clone()));
                }
                info!("la clave ya se ha usado para otra compra");
                return (Outcome::KeyReused, Err(SellError::KeyReused));
            }
            if !state.taken.insert((request.session_id, request.seat)) {
                info!("el asiento está ocupado");
                return (Outcome::SeatTaken, Err(SellError::SeatTaken));
            }
        }
        // El pago va sin el bloqueo: el proveedor tarda en responder.
        let started = Instant::now();
        let charged = self.payments.charge(&request.card_token, request.price);
        let result = if charged.is_ok() { "ok" } else { "declined" };
        metrics::histogram!("checkout_payment_seconds", "result" => result)
            .record(started.elapsed().as_secs_f64());
        match charged {
            Ok(charge_id) => {
                info!(%charge_id, price = request.price, "vendida");
                let ticket = Ticket {
                    session_id: request.session_id,
                    seat: request.seat,
                    price: request.price,
                    charge_id,
                };
                let mut state = self.state.lock().unwrap_or_else(|p| p.into_inner());
                state.done.insert(request.key.clone(), (request.clone(), ticket.clone()));
                (Outcome::Sold, Ok(ticket))
            }
            Err(e) => {
                // No escribimos el error del proveedor: su texto lleva el token.
                warn!("pago rechazado, asiento liberado");
                let mut state = self.state.lock().unwrap_or_else(|p| p.into_inner());
                state.taken.remove(&(request.session_id, request.seat));
                (Outcome::Declined, Err(SellError::Declined(e)))
            }
        }
    }
}

/// Resultado de la venta para la métrica. Son cinco etiquetas, por muchas compras que haya.
#[derive(Debug, Clone, Copy)]
enum Outcome {
    Sold,
    Repeat,
    SeatTaken,
    KeyReused,
    Declined,
}

impl Outcome {
    fn label(self) -> &'static str {
        match self {
            Outcome::Sold => "sold",
            Outcome::Repeat => "repeat",
            Outcome::SeatTaken => "seat_taken",
            Outcome::KeyReused => "key_reused",
            Outcome::Declined => "declined",
        }
    }
}
