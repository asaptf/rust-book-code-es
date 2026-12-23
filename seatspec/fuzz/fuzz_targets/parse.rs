#![no_main]

use libfuzzer_sys::fuzz_target;
use seatspec::{MAX_NUMBER, MAX_SEATS, parse};

fuzz_target!(|spec: &str| {
    // Ninguna entrada puede provocar un panic; y si la lista se ha interpretado,
    // tiene que cumplir lo que promete la documentación.
    if let Ok(seats) = parse(spec) {
        assert!(!seats.is_empty() && seats.len() <= MAX_SEATS);
        assert!(seats.iter().all(|s| (1..=MAX_NUMBER).contains(&s.number)));
    }
});
