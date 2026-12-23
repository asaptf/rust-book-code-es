//! Venta con carga: base en archivo, pool de ocho conexiones, peticiones simultáneas.
//! En memoria y con una sola conexión estos errores no se ven: todo va por turno.

use std::collections::HashSet;
use std::sync::atomic::{AtomicUsize, Ordering};

use sqlx::sqlite::SqlitePool;
use ticketdb::{SellError, SellRequest, add_session, connect, sell, tickets_for};

static N: AtomicUsize = AtomicUsize::new(0);

/// Una base nueva en su archivo: los tests van en paralelo y no deben compartir datos.
async fn fresh() -> SqlitePool {
    let dir = std::env::temp_dir().join(format!("ticketdb-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("la carpeta temporal se crea");
    let path = dir.join(format!("db-{}.sqlite", N.fetch_add(1, Ordering::SeqCst)));
    connect(&format!("sqlite://{}", path.display()), 8).await.expect("la base se abre")
}

fn request(key: &str, session_id: i64, seat: i64) -> SellRequest {
    SellRequest { key: key.to_string(), session_id, seat, price: 45_000 }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 8)]
async fn fifty_buyers_one_seat() {
    let pool = fresh().await;
    let session = add_session(&pool, "Dune", 1, 10).await.expect("la sesión se añade");
    let tasks: Vec<_> = (0..50)
        .map(|i| {
            let pool = pool.clone();
            tokio::spawn(async move { sell(&pool, &request(&format!("k{i}"), session, 5)).await })
        })
        .collect();
    let (mut sold, mut taken) = (0, 0);
    for task in tasks {
        match task.await.expect("la tarea no entra en panic") {
            Ok(_) => sold += 1,
            Err(SellError::SeatTaken) => taken += 1,
            Err(e) => panic!("error inesperado: {e}"),
        }
    }
    assert_eq!((sold, taken), (1, 49));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 8)]
async fn twenty_retries_one_ticket() {
    let pool = fresh().await;
    let session = add_session(&pool, "Dune", 1, 10).await.expect("la sesión se añade");
    let tasks: Vec<_> = (0..20)
        .map(|_| {
            let pool = pool.clone();
            tokio::spawn(async move { sell(&pool, &request("same", session, 7)).await })
        })
        .collect();
    let mut ids = HashSet::new();
    for task in tasks {
        let ticket = task.await.expect("la tarea no entra en panic").expect("repetir da entrada");
        ids.insert(ticket.id);
    }
    assert_eq!(ids.len(), 1);
    assert_eq!(tickets_for(&pool, session).await.expect("las entradas se leen").len(), 1);
}

#[tokio::test]
async fn a_key_belongs_to_one_purchase() {
    let pool = fresh().await;
    let session = add_session(&pool, "Dune", 1, 10).await.expect("la sesión se añade");
    sell(&pool, &request("k", session, 1)).await.expect("la primera venta");
    assert!(matches!(sell(&pool, &request("k", session, 2)).await, Err(SellError::KeyReused)));
    // Un intento fallido no quema la clave: estaba ocupado y se eligió otro asiento.
    assert!(matches!(sell(&pool, &request("other", session, 1)).await, Err(SellError::SeatTaken)));
    assert!(sell(&pool, &request("other", session, 2)).await.is_ok());
    assert!(matches!(sell(&pool, &request("x", session, 11)).await, Err(SellError::NoSeat)));
    assert!(matches!(sell(&pool, &request("y", 999, 1)).await, Err(SellError::NoSession)));
}
