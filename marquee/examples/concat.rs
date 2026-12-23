//! Tres maneras de construir una cadena: `push_str`, `+` y `format!`.

fn main() {
    let mut line = String::from("Stalker");
    line.push_str(", ");
    line.push('2');
    line.push_str(" entradas");
    println!("{line}");

    let title = String::from("Hermano");
    let time = String::from("21:00");
    // `+` se queda con la cadena de la izquierda y le añade la derecha por referencia.
    let show = title + " " + &time;
    println!("{show}");
    // println!("{title}"); // E0382: title se movió a show

    let hall = 2;
    let show = format!("{show}, sala {hall}");
    println!("{show}");
}
