//! Resumen de asientos libres: preguntamos a todos los cines de la cadena a la vez y
//! esperamos a cada uno hasta el plazo. Quien no llega aparece como "sin respuesta".

use std::time::Duration;

use tokio::task::JoinSet;
use tokio::time::timeout;

/// La respuesta de un cine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Free(u32),
    NoAnswer,
}

/// Cómo preguntar a un cine.
#[derive(Debug, Clone)]
pub enum Source {
    /// Cliente asíncrono moderno: responde al cabo de `delay`.
    Online { delay: Duration, free: u32 },
    /// Vieja biblioteca síncrona: bloquea el hilo durante `delay`.
    Legacy { delay: Duration, free: u32 },
}

/// Un cine de la cadena.
#[derive(Debug, Clone)]
pub struct Cinema {
    pub name: &'static str,
    pub source: Source,
}

/// Llamada síncrona, como en la vieja biblioteca: el hilo se queda parado mientras espera.
pub fn legacy_free_seats(delay: Duration, free: u32) -> u32 {
    std::thread::sleep(delay);
    free
}

async fn ask(source: Source) -> u32 {
    match source {
        Source::Online { delay, free } => {
            tokio::time::sleep(delay).await;
            free
        }
        // La llamada bloqueante va a un pool de hilos aparte, y los hilos de trabajo
        // del runtime siguen atendiendo a los demás cines.
        Source::Legacy { delay, free } => {
            tokio::task::spawn_blocking(move || legacy_free_seats(delay, free))
                .await
                .expect("el hilo de la consulta entró en panic")
        }
    }
}

/// Pregunta a todos los cines a la vez y espera a cada uno como mucho `limit`.
/// Las respuestas van en el orden de los cines.
pub async fn survey(cinemas: &[Cinema], limit: Duration) -> Vec<(&'static str, Answer)> {
    let mut tasks = JoinSet::new();
    for (i, cinema) in cinemas.iter().enumerate() {
        let source = cinema.source.clone();
        tasks.spawn(async move {
            let answer = match timeout(limit, ask(source)).await {
                Ok(free) => Answer::Free(free),
                Err(_) => Answer::NoAnswer,
            };
            (i, answer)
        });
    }
    let mut answers = vec![Answer::NoAnswer; cinemas.len()];
    while let Some(done) = tasks.join_next().await {
        let (i, answer) = done.expect("una tarea de consulta entró en panic");
        answers[i] = answer;
    }
    cinemas.iter().map(|c| c.name).zip(answers).collect()
}
