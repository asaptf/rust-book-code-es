//! `repertoire`: un servicio HTTP sobre la biblioteca del horario de sesiones.

use std::process::ExitCode;

use repertoire::api::{Shared, app};

#[tokio::main]
async fn main() -> ExitCode {
    match serve().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("repertoire: {e}");
            ExitCode::FAILURE
        }
    }
}

async fn serve() -> Result<(), String> {
    let port = match std::env::var("PORT") {
        Ok(s) => s
            .parse::<u16>()
            .map_err(|_| format!("PORT debe ser un número de 0 a 65535, no `{s}`"))?,
        Err(_) => 3000,
    };
    // Solo la interfaz local: un servicio sin autenticación no debe verse desde la red.
    // En un contenedor aquí va 0.0.0.0: es una decisión, no un valor por defecto (cap. 46).
    let address = ("127.0.0.1", port);
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .map_err(|e| format!("no se pudo ocupar 127.0.0.1:{port}: {e}"))?;
    let local = listener.local_addr().map_err(|e| e.to_string())?;
    eprintln!("repertoire: escuchando en http://{local}");
    axum::serve(listener, app(Shared::default()))
        .await
        .map_err(|e| format!("el servidor se detuvo: {e}"))
}
