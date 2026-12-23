//! Los errores de lectura indican la línea, contando desde uno. Este test apareció tras
//! ejecutar `cargo mutants` (capítulo 26): ninguna propiedad comprobaba el número de línea.

use discounts::{ParseError, parse};

#[test]
fn errors_name_the_line_counting_from_one() {
    let error = parse("Palomitas;300;1\nCola;cien;1\n").unwrap_err();
    assert_eq!(error, ParseError::Number { line: 2 });
    assert_eq!(error.to_string(), "línea 2: precio y cantidad son números");
}
