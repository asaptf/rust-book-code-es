//! Varias taquillas venden entradas para una sala, cada una en su propio hilo.
//!
//! El cliente nombra los asientos por orden de preferencia y recibe el primero libre.
//! La regla principal: un asiento, una entrada, por muchas taquillas que trabajen.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, mpsc};
use std::thread;

/// Un cliente en la cola de una taquilla.
#[derive(Debug, Clone)]
pub struct Request {
    pub customer: u32,
    /// Números de asiento, empezando por el que más desea.
    pub wanted: Vec<usize>,
}

/// Una entrada vendida.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ticket {
    pub seat: usize,
    pub customer: u32,
}

/// La sala: a quién se ha vendido cada asiento.
#[derive(Debug)]
pub struct Hall {
    owners: Vec<Option<u32>>,
}

impl Hall {
    pub fn new(seats: usize) -> Self {
        Hall { owners: vec![None; seats] }
    }

    /// Vende el primero libre de los asientos deseados. Comprobar y vender es una llamada:
    /// nadie puede colarse en medio mientras dure el `&mut self`.
    pub fn sell(&mut self, request: &Request) -> Option<Ticket> {
        let seat = request.wanted.iter().copied().find(|&s| self.owners.get(s) == Some(&None))?;
        self.owners[seat] = Some(request.customer);
        Some(Ticket { seat, customer: request.customer })
    }

    pub fn sold(&self) -> usize {
        self.owners.iter().filter(|o| o.is_some()).count()
    }
}

/// El resultado de un día de ventas.
#[derive(Debug)]
pub struct Day {
    pub tickets: Vec<Ticket>,
    pub sold: usize,
    pub revenue: u64,
}

/// Cada cola es una taquilla con su propio hilo. Una entrada cuesta `price`.
pub fn run_box_offices(seats: usize, price: u64, queues: &[Vec<Request>]) -> Day {
    let hall = Mutex::new(Hall::new(seats));
    let revenue = AtomicU64::new(0);
    let (tx, rx) = mpsc::channel();
    thread::scope(|s| {
        for queue in queues {
            let tx = tx.clone();
            let (hall, revenue) = (&hall, &revenue);
            s.spawn(move || {
                for request in queue {
                    // Tenemos el bloqueo justo lo que dura una venta.
                    let ticket = hall.lock().unwrap().sell(request);
                    if let Some(ticket) = ticket {
                        revenue.fetch_add(price, Ordering::Relaxed);
                        tx.send(ticket).unwrap();
                    }
                }
            });
        }
    });
    // Todos los emisores, salvo el original, se han ido con los hilos; sin este `drop`
    // el bucle de abajo esperaría para siempre.
    drop(tx);
    let tickets: Vec<Ticket> = rx.iter().collect();
    let sold = hall.into_inner().unwrap().sold();
    Day { tickets, sold, revenue: revenue.into_inner() }
}
