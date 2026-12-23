//! El panel sobre la taquilla de un cine: títulos de películas y horas de las sesiones.
//! Hay títulos en ruso, así que el ancho del panel se cuenta en caracteres, no en bytes.

use std::borrow::Cow;

/// Acorta el título a `max` caracteres. Si el título no cabe,
/// el último carácter pasa a ser unos puntos suspensivos, `…`.
///
/// Un título corto se devuelve tal cual, sin copiarlo:
/// `Cow::Borrowed` con el mismo slice. Solo se crea una cadena nueva si
/// hubo que cortar el título.
///
/// Aquí un carácter es un `char`. Una letra escrita con dos caracteres (por ejemplo,
/// "é" como "e" y un acento aparte) puede partirse en el punto de corte.
pub fn shorten(title: &str, max: usize) -> Cow<'_, str> {
    if title.chars().count() <= max {
        return Cow::Borrowed(title);
    }
    if max == 0 {
        return Cow::Borrowed("");
    }
    // Posición en bytes del carácter número `max - 1`: ahí cortamos.
    // Dentro de un carácter no se puede cortar, así que la posición la da `char_indices`.
    match title.char_indices().nth(max - 1) {
        Some((end, _)) => Cow::Owned(format!("{}…", &title[..end])),
        None => Cow::Borrowed(title),
    }
}

/// Línea del panel, de `width` caracteres justos: título a la izquierda, hora a la derecha.
pub fn board_line(title: &str, time: &str, width: usize) -> String {
    let room = width.saturating_sub(time.chars().count() + 1);
    let title = shorten(title, room);
    format!("{title:<room$} {time}")
}

/// Títulos en los que aparece `query`, sin distinguir mayúsculas de minúsculas.
/// Devuelve referencias a los títulos originales; los títulos no se copian.
pub fn find_titles<'a>(titles: &[&'a str], query: &str) -> Vec<&'a str> {
    let query = query.to_lowercase();
    titles.iter().filter(|title| title.to_lowercase().contains(&query)).copied().collect()
}

/// Primera palabra del título: un slice de la cadena original hasta el primer espacio.
pub fn first_word(title: &str) -> &str {
    match title.find(' ') {
        Some(end) => &title[..end],
        None => title,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_title_is_borrowed() {
        let title = "Сталкер";
        assert!(matches!(shorten(title, 10), Cow::Borrowed("Сталкер")));
    }

    #[test]
    fn long_title_is_cut_by_chars() {
        assert_eq!(shorten("Москва слезам не верит", 10), "Москва сл…");
        assert_eq!(shorten("Apocalypse Now", 10), "Apocalyps…");
    }

    #[test]
    fn zero_width() {
        assert_eq!(shorten("Сталкер", 0), "");
    }

    #[test]
    fn board_line_has_exact_width() {
        for title in ["Сталкер", "Москва слезам не верит", "Heat"] {
            let line = board_line(title, "13:30", 22);
            assert_eq!(line.chars().count(), 22, "{line}");
        }
    }

    #[test]
    fn find_ignores_case() {
        let titles = ["Сталкер", "Москва слезам не верит", "Брат"];
        assert_eq!(find_titles(&titles, "МОСКВА"), ["Москва слезам не верит"]);
        assert!(find_titles(&titles, "титаник").is_empty());
    }

    #[test]
    fn first_word_is_a_slice() {
        assert_eq!(first_word("Москва слезам не верит"), "Москва");
        assert_eq!(first_word("Сталкер"), "Сталкер");
    }
}
