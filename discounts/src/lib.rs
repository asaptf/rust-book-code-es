//! Un descuento sobre todo el recibo, repartido entre sus líneas, y el recibo como texto.

use std::fmt;

/// Reparte el descuento `discount` entre las líneas de `prices`, en proporción al precio.
///
/// Importes en kopeks. Cada línea recibe su parte redondeada hacia abajo; los kopeks que
/// sobran van a las líneas con el mayor resto descartado y, si hay empate, a las que están
/// antes en el recibo. Las partes suman el descuento; ninguna supera el precio de su línea.
///
/// `None` si el descuento es mayor que el total del recibo.
///
/// ```
/// assert_eq!(discounts::spread(100, &[100, 200]), Some(vec![33, 67]));
/// ```
pub fn spread(discount: u64, prices: &[u64]) -> Option<Vec<u64>> {
    let total: u128 = prices.iter().map(|&price| u128::from(price)).sum();
    if u128::from(discount) > total {
        return None;
    }
    if total == 0 {
        return Some(vec![0; prices.len()]);
    }
    let discount = u128::from(discount);
    let mut shares = Vec::with_capacity(prices.len());
    let mut rests = Vec::with_capacity(prices.len());
    for (index, &price) in prices.iter().enumerate() {
        let exact = discount * u128::from(price);
        shares.push(exact / total);
        rests.push((exact % total, index));
    }
    let given: u128 = shares.iter().sum();
    // Primero el resto mayor; si son iguales, el índice menor.
    rests.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    for &(_, index) in rests.iter().take((discount - given) as usize) {
        shares[index] += 1;
    }
    // Ninguna parte supera el precio de su línea, y el precio cabe en u64.
    shares.into_iter().map(|share| u64::try_from(share).ok()).collect()
}

/// Una línea del recibo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub title: String,
    pub price: u64,
    pub qty: u32,
}

/// Error al interpretar el texto de un recibo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    /// La línea no tiene tres campos.
    Fields { line: usize },
    /// El precio o la cantidad no es un número.
    Number { line: usize },
    /// Una barra invertida al final del nombre o delante de un carácter desconocido.
    Escape { line: usize },
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Fields { line } => write!(f, "línea {line}: deben ser tres campos con ';'"),
            ParseError::Number { line } => write!(f, "línea {line}: precio y cantidad son números"),
            ParseError::Escape { line } => {
                write!(f, "línea {line}: la secuencia de escape no es válida")
            }
        }
    }
}

impl std::error::Error for ParseError {}

/// El recibo a texto: una línea por artículo, campos separados por `;`. En el nombre, `\`,
/// `;` y el salto de línea se escapan con una barra invertida.
pub fn to_text(lines: &[Line]) -> String {
    let mut out = String::new();
    for line in lines {
        for c in line.title.chars() {
            match c {
                '\\' => out.push_str("\\\\"),
                ';' => out.push_str("\\;"),
                '\n' => out.push_str("\\n"),
                c => out.push(c),
            }
        }
        out.push_str(&format!(";{};{}\n", line.price, line.qty));
    }
    out
}

/// Interpreta un texto escrito por [`to_text`].
pub fn parse(text: &str) -> Result<Vec<Line>, ParseError> {
    let mut lines = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let line = index + 1;
        let mut fields = Vec::new();
        let mut field = String::new();
        let mut chars = raw.chars();
        while let Some(c) = chars.next() {
            match c {
                '\\' => match chars.next() {
                    Some('\\') => field.push('\\'),
                    Some(';') => field.push(';'),
                    Some('n') => field.push('\n'),
                    _ => return Err(ParseError::Escape { line }),
                },
                ';' => fields.push(std::mem::take(&mut field)),
                c => field.push(c),
            }
        }
        fields.push(field);
        let [title, price, qty] =
            <[String; 3]>::try_from(fields).map_err(|_| ParseError::Fields { line })?;
        let price = price.parse().map_err(|_| ParseError::Number { line })?;
        let qty = qty.parse().map_err(|_| ParseError::Number { line })?;
        lines.push(Line { title, price, qty });
    }
    Ok(lines)
}
