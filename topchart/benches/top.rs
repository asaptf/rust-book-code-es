//! `cargo bench -p topchart`. Los registros se construyen de forma determinista, sin el
//! generador aleatorio de un crate externo, para que las mediciones se repitan.

fn main() {
    divan::main();
}

/// Un registro de `sales` líneas con `films` películas. Un generador lineal congruencial
/// sencillo: no necesitamos azar, sino variedad.
fn log(sales: usize, films: usize) -> String {
    let mut state: u64 = 42;
    let mut next = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        state >> 33
    };
    let mut out = String::new();
    for i in 0..sales {
        let film = next() as usize % films;
        let price = 200 + next() % 10 * 50;
        out.push_str(&format!(
            "{:02}:{:02};Largometraje número {film};{price}\n",
            i / 60 % 24,
            i % 60
        ));
    }
    out
}

/// Un día normal: cien mil entradas para veinte películas.
#[divan::bench]
fn day(bencher: divan::Bencher) {
    let log = log(100_000, 20);
    bencher.bench(|| topchart::top_films(divan::black_box(&log), 10));
}

/// Un festival: las mismas cien mil entradas para dos mil películas.
#[divan::bench]
fn festival(bencher: divan::Bencher) {
    let log = log(100_000, 2_000);
    bencher.bench(|| topchart::top_films(divan::black_box(&log), 10));
}
