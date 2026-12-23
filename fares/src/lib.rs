//! Precios de las entradas: el precio base de cada cine y un descuento de martes con flag.
//!
//! El flag vive en la misma configuración que los precios. El servicio la relee en marcha:
//! el descuento se activa cine por cine y se desactiva entero sin publicar otra versión.

use axum::{
    Json, Router,
    extract::{Query, State},
    http::StatusCode,
    routing::get,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeSet, HashMap},
    str::FromStr,
};
use tokio::sync::watch;

/// El día de la semana de la sesión.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Weekday {
    Mon,
    Tue,
    Wed,
    Thu,
    Fri,
    Sat,
    Sun,
}

/// Una abreviatura desconocida del día de la semana.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownDay(pub String);

impl FromStr for Weekday {
    type Err = UnknownDay;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "mon" => Ok(Weekday::Mon),
            "tue" => Ok(Weekday::Tue),
            "wed" => Ok(Weekday::Wed),
            "thu" => Ok(Weekday::Thu),
            "fri" => Ok(Weekday::Fri),
            "sat" => Ok(Weekday::Sat),
            "sun" => Ok(Weekday::Sun),
            other => Err(UnknownDay(other.to_string())),
        }
    }
}

/// Activación gradual: un interruptor general y la lista de cines donde ya funciona.
///
/// El interruptor va aparte de la lista: en una emergencia se desactiva todo con un campo
/// y luego se vuelve a activar sin tener que recordar hasta qué cines se había llegado.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rollout {
    /// Interruptor general. Con `false`, la funcionalidad está desactivada en todas partes.
    pub enabled: bool,
    /// Cines donde la funcionalidad está activada.
    pub cinemas: BTreeSet<String>,
}

impl Rollout {
    /// Indica si la funcionalidad está activada en este cine.
    pub fn is_on(&self, cinema: &str) -> bool {
        self.enabled && self.cinemas.contains(cinema)
    }
}

/// La configuración de los precios.
///
/// Los campos desconocidos se ignoran sin avisar (no hay `deny_unknown_fields`): la versión
/// anterior leerá la configuración de la nueva, y ese archivo no impedirá volver atrás.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Config {
    /// Cine → precio base en rublos.
    pub cinemas: HashMap<String, u32>,
    /// Descuento del 30% los martes. Si no está en el archivo, está desactivado.
    #[serde(default)]
    pub tuesday_discount: Rollout,
}

impl Config {
    /// Lee la configuración de un JSON.
    pub fn parse(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }

    /// Precio de una entrada en un cine para ese día. `None` si el cine es desconocido.
    pub fn price(&self, cinema: &str, day: Weekday) -> Option<u32> {
        let base = *self.cinemas.get(cinema)?;
        if day == Weekday::Tue && self.tuesday_discount.is_on(cinema) {
            Some(seventy_percent(base))
        } else {
            Some(base)
        }
    }
}

/// El 70% del precio, redondeado al rublo, la mitad hacia arriba: 455 → 318.5 → 319.
fn seventy_percent(price: u32) -> u32 {
    // El 70% de un u32 siempre es menor que u32::MAX: aquí no puede haber error.
    u32::try_from((u64::from(price) * 7 + 5) / 10).unwrap_or(price)
}

#[derive(Deserialize)]
struct PriceQuery {
    cinema: String,
    day: String,
}

/// La respuesta a una consulta de precio.
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PriceAnswer {
    /// El cine.
    pub cinema: String,
    /// El día de la semana.
    pub day: Weekday,
    /// El precio en rublos.
    pub price: u32,
}

/// Rutas: `/health`, `/price?cinema=…&day=…` y `/flags`, que dice qué flags están activos.
///
/// Cada petición lee la última configuración de un canal `watch`; la envía quien relee el
/// archivo (ver `main.rs`) o un test.
pub fn app(config: watch::Receiver<Config>) -> Router {
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/price", get(price))
        .route("/flags", get(flags))
        .with_state(config)
}

async fn price(
    State(config): State<watch::Receiver<Config>>,
    Query(q): Query<PriceQuery>,
) -> Result<Json<PriceAnswer>, (StatusCode, String)> {
    let day: Weekday = q
        .day
        .parse()
        .map_err(|UnknownDay(d)| (StatusCode::BAD_REQUEST, format!("día desconocido \"{d}\"")))?;
    let price = config
        .borrow()
        .price(&q.cinema, day)
        .ok_or_else(|| (StatusCode::NOT_FOUND, format!("cine desconocido \"{}\"", q.cinema)))?;
    Ok(Json(PriceAnswer { cinema: q.cinema, day, price }))
}

/// Respuesta de `/flags`: el estado de los flags tal como lo ve ahora esta instancia.
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Flags {
    /// El descuento de los martes.
    pub tuesday_discount: Rollout,
}

async fn flags(State(config): State<watch::Receiver<Config>>) -> Json<Flags> {
    Json(Flags { tuesday_discount: config.borrow().tuesday_discount.clone() })
}
