//! Venta de entradas guardadas en SQLite (capítulo 39).
//!
//! La taquilla puede repetir una petición: se cortó la conexión, no hubo respuesta y envía
//! lo mismo otra vez, con la misma clave de idempotencia. En ese caso no debe venderse
//! una segunda entrada.

use std::fmt;
use std::str::FromStr;
use std::time::Duration;

use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePool, SqlitePoolOptions};

/// Una entrada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ticket {
    pub id: i64,
    pub session_id: i64,
    pub seat: i64,
    pub price: i64,
}

/// Petición de venta de la taquilla.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SellRequest {
    /// Clave de idempotencia: la taquilla inventa una por compra.
    pub key: String,
    pub session_id: i64,
    pub seat: i64,
    /// Precio en kopeks.
    pub price: i64,
}

/// Por qué no se ha vendido la entrada.
#[derive(Debug)]
pub enum SellError {
    /// Esa sesión no existe.
    NoSession,
    /// Ese asiento no existe en la sala: se numeran de 1 a `sessions.seats`.
    NoSeat,
    /// El asiento ya se ha vendido con otra clave.
    SeatTaken,
    /// La clave ya se ha usado para otra compra (otra sesión, asiento o precio).
    KeyReused,
    /// Error de la base de datos.
    Db(sqlx::Error),
}

impl fmt::Display for SellError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SellError::NoSession => write!(f, "esa sesión no existe"),
            SellError::NoSeat => write!(f, "ese asiento no existe"),
            SellError::SeatTaken => write!(f, "el asiento ya está vendido"),
            SellError::KeyReused => write!(f, "la clave ya se ha usado para otra compra"),
            SellError::Db(e) => write!(f, "error de la base de datos: {e}"),
        }
    }
}

impl std::error::Error for SellError {}

impl From<sqlx::Error> for SellError {
    fn from(e: sqlx::Error) -> Self {
        SellError::Db(e)
    }
}

/// Abre la base (crea el archivo si no existe) y aplica las migraciones.
pub async fn connect(url: &str, max_connections: u32) -> Result<SqlitePool, sqlx::Error> {
    let options = SqliteConnectOptions::from_str(url)?
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .busy_timeout(Duration::from_secs(5));
    let pool =
        SqlitePoolOptions::new().max_connections(max_connections).connect_with(options).await?;
    sqlx::migrate!().run(&pool).await?;
    Ok(pool)
}

/// Añade una sesión y devuelve su número.
pub async fn add_session(
    pool: &SqlitePool,
    film: &str,
    hall: i64,
    seats: i64,
) -> Result<i64, sqlx::Error> {
    let row: (i64,) =
        sqlx::query_as("INSERT INTO sessions (film, hall, seats) VALUES (?, ?, ?) RETURNING id")
            .bind(film)
            .bind(hall)
            .bind(seats)
            .fetch_one(pool)
            .await?;
    Ok(row.0)
}

/// Las entradas vendidas de una sesión, por número de asiento.
///
/// La consulta se comprueba al compilar: `query_as!` coteja las columnas y los tipos
/// con la base o con la caché de consultas de `.sqlx/`.
pub async fn tickets_for(pool: &SqlitePool, session_id: i64) -> Result<Vec<Ticket>, sqlx::Error> {
    sqlx::query_as!(
        Ticket,
        "SELECT id, session_id, seat, price FROM tickets WHERE session_id = ? ORDER BY seat",
        session_id
    )
    .fetch_all(pool)
    .await
}

/// Vende una entrada.
///
/// - La primera petición con una clave nueva vende el asiento y devuelve la entrada.
/// - Una repetición con la misma clave, sesión, asiento y precio devuelve la misma
///   entrada y no vende nada.
/// - La misma clave con otros datos: [`SellError::KeyReused`].
/// - El asiento está ocupado con otra clave: [`SellError::SeatTaken`].
/// - No existe la sesión o el asiento: [`SellError::NoSession`] y [`SellError::NoSeat`].
///
/// A la función la llaman a la vez muchas tareas con un pool de conexiones común.
pub async fn sell(pool: &SqlitePool, request: &SellRequest) -> Result<Ticket, SellError> {
    // Una sola instrucción: la comprobación de sesión y asiento, la inserción y las dos
    // unicidades son atómicas, sin transacción explícita. Si hay conflicto con cualquiera
    // de las restricciones UNIQUE, no se inserta la fila y RETURNING no devuelve nada.
    let inserted: Option<(i64,)> = sqlx::query_as(
        "INSERT INTO tickets (session_id, seat, price, idempotency_key)
         SELECT id, ?2, ?3, ?4 FROM sessions WHERE id = ?1 AND ?2 BETWEEN 1 AND seats
         ON CONFLICT DO NOTHING
         RETURNING id",
    )
    .bind(request.session_id)
    .bind(request.seat)
    .bind(request.price)
    .bind(&request.key)
    .fetch_optional(pool)
    .await?;
    if let Some((id,)) = inserted {
        return Ok(Ticket {
            id,
            session_id: request.session_id,
            seat: request.seat,
            price: request.price,
        });
    }
    // No se ha insertado. El motivo lo buscamos en datos ya confirmados: las filas
    // que causaron el conflicto ya son visibles en este momento.
    let existing: Option<(i64, i64, i64, i64)> =
        sqlx::query_as("SELECT id, session_id, seat, price FROM tickets WHERE idempotency_key = ?")
            .bind(&request.key)
            .fetch_optional(pool)
            .await?;
    if let Some((id, session_id, seat, price)) = existing {
        return if (session_id, seat, price) == (request.session_id, request.seat, request.price) {
            Ok(Ticket { id, session_id, seat, price })
        } else {
            Err(SellError::KeyReused)
        };
    }
    let seats: Option<(i64,)> = sqlx::query_as("SELECT seats FROM sessions WHERE id = ?")
        .bind(request.session_id)
        .fetch_optional(pool)
        .await?;
    match seats {
        None => Err(SellError::NoSession),
        Some((seats,)) if !(1..=seats).contains(&request.seat) => Err(SellError::NoSeat),
        Some(_) => Err(SellError::SeatTaken),
    }
}
