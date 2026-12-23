//! Panel de sesiones. SHOWBOARD_ADDR es la dirección; SHOWBOARD_FILMS, la cartelera.

use std::env;

#[tokio::main]
async fn main() {
    let addr = env::var("SHOWBOARD_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".to_string());
    let path = env::var("SHOWBOARD_FILMS").unwrap_or_else(|_| "data/films.json".to_string());

    let json = match tokio::fs::read_to_string(&path).await {
        Ok(json) => json,
        Err(e) => {
            eprintln!("no se puede leer la cartelera {path}: {e}");
            std::process::exit(1);
        }
    };
    let showings = match showboard::parse(&json) {
        Ok(showings) => showings,
        Err(e) => {
            eprintln!("la cartelera {path} está dañada: {e}");
            std::process::exit(1);
        }
    };

    let listener = match tokio::net::TcpListener::bind(&addr).await {
        Ok(listener) => listener,
        Err(e) => {
            eprintln!("no se puede abrir {addr}: {e}");
            std::process::exit(1);
        }
    };
    println!("el panel escucha en {addr}, sesiones: {}", showings.len());
    let server = axum::serve(listener, showboard::app(showings)).with_graceful_shutdown(stop());
    if let Err(e) = server.await {
        eprintln!("el servidor se ha detenido: {e}");
        std::process::exit(1);
    }
}

/// Espera Ctrl+C o SIGTERM. SIGTERM lo envía `docker stop`: sin un manejador, un proceso
/// con PID 1 no se entera, y a los 10 segundos matan el contenedor.
async fn stop() {
    let ctrl_c = async {
        if let Err(e) = tokio::signal::ctrl_c().await {
            eprintln!("no se puede suscribir a Ctrl+C: {e}");
            std::future::pending::<()>().await;
        }
    };
    #[cfg(unix)]
    let term = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut term) => {
                term.recv().await;
            }
            Err(e) => {
                eprintln!("no se puede suscribir a SIGTERM: {e}");
                std::future::pending::<()>().await;
            }
        }
    };
    #[cfg(not(unix))]
    let term = std::future::pending::<()>();
    tokio::select! {
        () = ctrl_c => {}
        () = term => {}
    }
    println!("el panel se detiene");
}
