//! Dividimos la cuenta de un restaurante. Todos los importes son kopeks enteros en `u64`:
//! el dinero no tiene fracciones de kopek y `f64` no tiene decimales exactos.

/// Divide `total` kopeks entre `people` personas a partes iguales.
///
/// Los kopeks que no se pueden repartir por igual van a los primeros de la lista:
/// 100 kopeks entre tres son 34, 33 y 33. La suma de las partes siempre es `total`.
/// Devuelve `None` si no hay entre quién dividir.
pub fn split_evenly(total: u64, people: u32) -> Option<Vec<u64>> {
    if people == 0 {
        return None;
    }
    let n = u64::from(people);
    let (base, remainder) = (total / n, total % n);

    // Las dos conversiones son sin pérdida: no hay más de u32::MAX personas
    // y el resto es menor que ese número. Pero lo demuestra try_from, no nosotros.
    let len = usize::try_from(people).ok()?;
    let extra = usize::try_from(remainder).ok()?;

    let mut shares = vec![base; len];
    for share in shares.iter_mut().take(extra) {
        *share += 1;
    }
    Some(shares)
}

/// Añade a la cuenta una propina en porcentaje, redondeada al kopek con la regla
/// de siempre: medio kopek o más, hacia arriba.
///
/// Devuelve `None` si el total no cabe en un `u64`.
pub fn add_tip(total: u64, percent: u8) -> Option<u64> {
    let tip = total.checked_mul(u64::from(percent))?.checked_add(50)? / 100;
    total.checked_add(tip)
}

/// Convierte un importe en rublos, dado como cadena, en kopeks: `"19.99"` → `1999`.
///
/// El separador es un punto o una coma, y detrás van exactamente una o dos cifras
/// (`"5.5"` son 5 rublos y 50 kopeks). Los rublos enteros se pueden escribir sin
/// separador. Los signos, los espacios dentro del número y las cifras de más son un
/// error: `None`. Se admiten espacios en los extremos de la cadena.
pub fn parse_kopecks(s: &str) -> Option<u64> {
    let s = s.trim();
    let (rubles, kopecks) = match s.split_once(['.', ',']) {
        Some((rubles, kopecks)) => (rubles, Some(kopecks)),
        None => (s, None),
    };

    let rubles = parse_digits(rubles)?;
    let kopecks = match kopecks {
        None => 0,
        Some(k) if k.len() == 1 => parse_digits(k)? * 10,
        Some(k) if k.len() == 2 => parse_digits(k)?,
        Some(_) => return None,
    };
    rubles.checked_mul(100)?.checked_add(kopecks)
}

/// Solo cifras ASCII, al menos una. `str::parse` por sí solo dejaría pasar `"+5"`.
fn parse_digits(s: &str) -> Option<u64> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_evenly_when_divisible() {
        assert_eq!(split_evenly(900, 3), Some(vec![300, 300, 300]));
    }

    #[test]
    fn remainder_goes_to_the_first() {
        assert_eq!(split_evenly(100, 3), Some(vec![34, 33, 33]));
    }

    #[test]
    fn parts_always_add_up_to_total() {
        let amounts = [0, 1, 99, 100, 101, 12_345, 1_000_000_007];
        for total in amounts {
            for people in 1..=7 {
                let shares = split_evenly(total, people).unwrap_or_default();
                assert_eq!(shares.iter().sum::<u64>(), total, "{total} entre {people}");
            }
        }
    }

    #[test]
    fn nobody_to_split_between() {
        assert_eq!(split_evenly(100, 0), None);
    }

    #[test]
    fn tip_is_rounded_half_up() {
        assert_eq!(add_tip(1000, 10), Some(1100));
        assert_eq!(add_tip(1005, 10), Some(1106)); // 100.5 kopeks → 101
        assert_eq!(add_tip(1004, 10), Some(1104)); // 100.4 kopeks → 100
    }

    #[test]
    fn zero_tip_changes_nothing() {
        assert_eq!(add_tip(1999, 0), Some(1999));
    }

    #[test]
    fn huge_bill_does_not_overflow() {
        assert_eq!(add_tip(u64::MAX, 10), None);
    }

    #[test]
    fn parses_rubles_and_kopecks() {
        assert_eq!(parse_kopecks("19.99"), Some(1999));
        assert_eq!(parse_kopecks("19,99"), Some(1999));
        assert_eq!(parse_kopecks("0.01"), Some(1));
        assert_eq!(parse_kopecks("  250 "), Some(25_000));
        assert_eq!(parse_kopecks("5.5"), Some(550));
    }

    #[test]
    fn float_trap_does_not_apply() {
        // (19.99_f64 * 100.0) as u64 daría 1998.
        let prices = ["0.29", "1.15", "4.35", "19.99", "1234567.89"];
        let expected = [29, 115, 435, 1999, 123_456_789];
        for (price, kopecks) in prices.iter().zip(expected) {
            assert_eq!(parse_kopecks(price), Some(kopecks), "{price}");
        }
    }

    #[test]
    fn rejects_malformed_amounts() {
        let bad = ["", "rub", "19.", ".99", "19.999", "-5", "+5", "1 000", "1.2.3", "1e3"];
        for s in bad {
            assert_eq!(parse_kopecks(s), None, "{s:?}");
        }
    }

    #[test]
    fn rejects_amounts_that_do_not_fit() {
        assert_eq!(parse_kopecks("184467440737095516.15"), Some(u64::MAX));
        assert_eq!(parse_kopecks("184467440737095516.16"), None);
        assert_eq!(parse_kopecks("184467440737095517"), None);
        assert_eq!(parse_kopecks("99999999999999999999"), None);
    }
}
