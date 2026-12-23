//! Longitud de una cadena en bytes y en caracteres (`char`) para distintos alfabetos.
//! `Ame\u{301}lie` es el mismo "Amélie", pero con la é escrita con dos caracteres:
//! una "e" y un acento aparte.

use marquee::shorten;

fn main() {
    for s in ["Heat", "Брат", "Amélie", "Ame\u{301}lie", "🎬"] {
        println!("{s:<8} bytes: {:>2}  caracteres: {}", s.len(), s.chars().count());
    }

    let title = "Брат";
    println!("get(..2) = {:?}", title.get(..2));
    println!("get(..3) = {:?}", title.get(..3));

    // Cortamos por caracteres, pero el acento es un carácter aparte y se pierde.
    println!("{}", shorten("Ame\u{301}lie", 4));
}
