//! La taquilla de un cine después de la revisión: ventas, devoluciones, cambios de
//! asiento, SMS al cliente y registro de operaciones. La usan varios hilos y también
//! handlers asíncronos.
//!
//! Todo lo que debe cambiar a la vez (asientos, dinero, registro) está bajo un solo
//! bloqueo. No hay orden de bloqueos, porque solo hay uno. Mientras está tomado no hay
//! ni un `.await` ni un segundo intento de tomarlo.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

pub const PRICE: u64 = 350;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ticket {
    pub seat: usize,
    pub customer: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub enum DeskError {
    Taken,
    NotSold,
}

/// Envío de un SMS al cliente.
pub trait Sms {
    fn send(&self, customer: u32, text: String) -> impl Future<Output = ()> + Send;
}

/// Todo el estado de la taquilla. Solo cambia bajo el bloqueo `Desk::state`.
#[derive(Debug)]
struct State {
    owners: Vec<Option<u32>>,
    cash: u64,
    log: Vec<String>,
}

impl State {
    fn is_free(&self, seat: usize) -> bool {
        self.owners.get(seat) == Some(&None)
    }

    fn sell(&mut self, seat: usize, customer: u32) -> Result<Ticket, DeskError> {
        if !self.is_free(seat) {
            return Err(DeskError::Taken);
        }
        self.owners[seat] = Some(customer);
        self.cash += PRICE;
        self.log.push(format!("vendido el asiento {seat} al cliente {customer}"));
        Ok(Ticket { seat, customer })
    }
}

#[derive(Debug)]
pub struct Desk {
    state: Mutex<State>,
    operations: AtomicU64,
}

impl Desk {
    pub fn new(seats: usize) -> Self {
        Desk {
            state: Mutex::new(State { owners: vec![None; seats], cash: 0, log: Vec::new() }),
            operations: AtomicU64::new(0),
        }
    }

    /// Un panic bajo el bloqueo deja el estado coherente: cada operación primero
    /// comprueba y luego cambia. Por eso el envenenamiento no impide seguir leyendo.
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn count(&self) {
        // Solo es un contador para la pantalla, sin relación con nada: basta Relaxed.
        self.operations.fetch_add(1, Ordering::Relaxed);
    }

    pub fn operations(&self) -> u64 {
        self.operations.load(Ordering::Relaxed)
    }

    pub fn cash(&self) -> u64 {
        self.state().cash
    }

    /// Una copia del registro: desde fuera no se ve el bloqueo.
    pub fn log(&self) -> Vec<String> {
        self.state().log.clone()
    }

    pub fn sell(&self, seat: usize, customer: u32) -> Result<Ticket, DeskError> {
        let ticket = self.state().sell(seat, customer)?;
        self.count();
        Ok(ticket)
    }

    pub fn refund(&self, seat: usize) -> Result<u32, DeskError> {
        let mut state = self.state();
        let customer =
            state.owners.get_mut(seat).and_then(Option::take).ok_or(DeskError::NotSold)?;
        state.cash -= PRICE;
        state.log.push(format!("devuelto el asiento {seat}"));
        drop(state);
        self.count();
        Ok(customer)
    }

    /// Vende el primer asiento libre de los deseados: busca y vende bajo un solo bloqueo.
    pub fn sell_best(&self, wanted: &[usize], customer: u32) -> Option<Ticket> {
        let mut state = self.state();
        let seat = wanted.iter().copied().find(|&s| state.is_free(s))?;
        let ticket = state.sell(seat, customer).ok();
        drop(state);
        self.count();
        ticket
    }

    /// Cambia al cliente de asiento: comprueba, libera y reserva bajo un solo bloqueo.
    pub fn move_seat(&self, from: usize, to: usize) -> Result<(), DeskError> {
        let mut state = self.state();
        if !state.is_free(to) {
            return Err(DeskError::Taken);
        }
        let customer =
            state.owners.get_mut(from).and_then(Option::take).ok_or(DeskError::NotSold)?;
        state.owners[to] = Some(customer);
        state.log.push(format!("cambio {from} -> {to}"));
        drop(state);
        self.count();
        Ok(())
    }

    /// Vende un asiento y avisa al cliente por SMS. El bloqueo se suelta antes del
    /// `.await`: una pasarela de SMS lenta no retiene la taquilla.
    pub async fn sell_and_notify(
        &self,
        seat: usize,
        customer: u32,
        sms: &impl Sms,
    ) -> Result<Ticket, DeskError> {
        let ticket = self.sell(seat, customer)?;
        sms.send(customer, format!("Tu asiento {seat}")).await;
        Ok(ticket)
    }
}
