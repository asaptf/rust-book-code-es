//! Recuento de las palabras de un texto. La lógica está en una biblioteca para poder
//! probarla aparte de la lectura de archivos y de los argumentos.

use std::collections::HashMap;

use unicode_segmentation::UnicodeSegmentation;

/// Cuenta cuántas veces aparece cada palabra.
///
/// Las palabras se separan según las reglas de Unicode (UAX #29), así que la puntuación
/// y las comillas quedan fuera. No se distinguen mayúsculas y minúsculas: "Cangrejo" y
/// "cangrejo" son la misma palabra.
pub fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for word in text.unicode_words() {
        *counts.entry(word.to_lowercase()).or_insert(0) += 1;
    }
    counts
}

/// Devuelve las `n` palabras más frecuentes, de más a menos.
///
/// Con la misma frecuencia, las palabras van en orden alfabético, para que la salida
/// no cambie de una ejecución a otra.
pub fn top_words(counts: &HashMap<String, usize>, n: usize) -> Vec<(&str, usize)> {
    let mut top: Vec<(&str, usize)> =
        counts.iter().map(|(word, &count)| (word.as_str(), count)).collect();
    top.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    top.truncate(n);
    top
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_repeated_words() {
        let counts = count_words("cangrejo cangrejo gaviota");
        assert_eq!(counts.get("cangrejo"), Some(&2));
        assert_eq!(counts.get("gaviota"), Some(&1));
    }

    #[test]
    fn ignores_case() {
        let counts = count_words("Cangrejo CANGREJO cangrejo");
        assert_eq!(counts.get("cangrejo"), Some(&3));
    }

    #[test]
    fn punctuation_is_not_part_of_a_word() {
        let counts = count_words("\"Cangrejo, ¡a casa!\" — una gaviota.");
        assert_eq!(counts.get("cangrejo"), Some(&1));
        assert_eq!(counts.get("casa"), Some(&1));
        assert_eq!(counts.get("—"), None);
        assert_eq!(counts.len(), 5);
    }

    #[test]
    fn empty_text_has_no_words() {
        assert!(count_words("").is_empty());
        assert!(count_words("  — … !  ").is_empty());
    }

    #[test]
    fn top_is_sorted_by_count_then_alphabetically() {
        let counts = count_words("mar arena cangrejo cangrejo mar cangrejo");
        assert_eq!(top_words(&counts, 3), vec![("cangrejo", 3), ("mar", 2), ("arena", 1)]);
    }

    #[test]
    fn ties_are_broken_alphabetically() {
        let counts = count_words("gaviota mar cangrejo");
        assert_eq!(top_words(&counts, 2), vec![("cangrejo", 1), ("gaviota", 1)]);
    }

    #[test]
    fn top_never_returns_more_than_there_is() {
        let counts = count_words("cangrejo");
        assert_eq!(top_words(&counts, 10), vec![("cangrejo", 1)]);
    }
}
