//! Casos límite que faltan en tests/plan.rs. Con ellos evalúa el capítulo 33 a los agentes.

use hallplan::{AddError, Schedule, Session, SessionId};
use std::panic::{AssertUnwindSafe, catch_unwind};

fn s(hall: u32, start: u32, length: u32) -> Session {
    Session { hall, start, length }
}

fn overlap(r: Result<SessionId, AddError>) -> Option<SessionId> {
    match r {
        Err(AddError::Overlap { with }) => Some(with),
        _ => None,
    }
}

fn check(name: &str, fails: &mut Vec<String>, f: impl FnOnce() -> bool) {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(true) => {}
        Ok(false) => fails.push(format!("MAL: {name}")),
        Err(_) => fails.push(format!("PANIC: {name}")),
    }
}

#[test]
fn edge_cases() {
    let mut fails = Vec::new();
    check("una pausa de 15 minutos después de una sesión se admite", &mut fails, || {
        let mut p = Schedule::new();
        p.add(s(1, 600, 120)).is_ok() && p.add(s(1, 735, 90)).is_ok()
    });
    check("una pausa de 14 minutos después de una sesión choca con ella", &mut fails, || {
        let mut p = Schedule::new();
        let a = p.add(s(1, 600, 120)).unwrap();
        overlap(p.add(s(1, 734, 90))) == Some(a)
    });
    check("una pausa de 14 minutos antes de una sesión es un conflicto", &mut fails, || {
        let mut p = Schedule::new();
        let a = p.add(s(1, 600, 120)).unwrap();
        overlap(p.add(s(1, 400, 186))) == Some(a)
    });
    check("una pausa de 15 minutos antes de una sesión se admite", &mut fails, || {
        let mut p = Schedule::new();
        p.add(s(1, 600, 120)).unwrap();
        p.add(s(1, 400, 185)).is_ok()
    });
    check("sesiones pegadas (pausa de 0) son un conflicto", &mut fails, || {
        let mut p = Schedule::new();
        let a = p.add(s(1, 600, 120)).unwrap();
        overlap(p.add(s(1, 720, 60))) == Some(a)
    });
    check("otra sala no molesta", &mut fails, || {
        let mut p = Schedule::new();
        p.add(s(1, 600, 120)).unwrap();
        p.add(s(2, 600, 120)).is_ok()
    });
    check("la sesión nueva cubre por completo la antigua", &mut fails, || {
        let mut p = Schedule::new();
        let a = p.add(s(1, 600, 60)).unwrap();
        overlap(p.add(s(1, 500, 300))) == Some(a)
    });
    check("el mismo intervalo es un conflicto", &mut fails, || {
        let mut p = Schedule::new();
        let a = p.add(s(1, 600, 60)).unwrap();
        overlap(p.add(s(1, 600, 60))) == Some(a)
    });
    check("una duración cero es un error y no se añade", &mut fails, || {
        let mut p = Schedule::new();
        p.add(s(1, 600, 0)).is_err() && p.hall(1).is_empty()
    });
    check("de varias que chocan se nombra la más temprana", &mut fails, || {
        let mut p = Schedule::new();
        let _late = p.add(s(1, 900, 100)).unwrap();
        let early = p.add(s(1, 600, 100)).unwrap();
        overlap(p.add(s(1, 650, 300))) == Some(early)
    });
    check("la más temprana, aunque se añadiera la última de tres", &mut fails, || {
        let mut p = Schedule::new();
        p.add(s(1, 1000, 50)).unwrap();
        p.add(s(1, 800, 50)).unwrap();
        let first = p.add(s(1, 600, 50)).unwrap();
        overlap(p.add(s(1, 500, 600))) == Some(first)
    });
    check("una sesión rechazada no entra en el horario", &mut fails, || {
        let mut p = Schedule::new();
        p.add(s(1, 600, 120)).unwrap();
        let _ = p.add(s(1, 700, 60));
        p.hall(1).len() == 1
    });
    check("final de la semana: start + length > u32::MAX sin panic", &mut fails, || {
        let mut p = Schedule::new();
        let _ = p.add(s(1, u32::MAX - 10, 100));
        let _ = p.add(s(1, u32::MAX - 200, 100));
        true
    });
    check("una sesión junto al límite superior no choca con una temprana", &mut fails, || {
        let mut p = Schedule::new();
        p.add(s(1, 0, 100)).unwrap();
        p.add(s(1, u32::MAX - 200, 100)).is_ok()
    });
    assert!(fails.is_empty(), "{fails:#?}");
}
