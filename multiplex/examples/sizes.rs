//! Qué está en la pila y qué en el heap: `cargo run -p multiplex --example sizes`.

use std::mem::size_of;

use multiplex::empty_hall;

fn main() {
    println!("[[bool; 8]; 5]  {:>3} bytes", size_of::<[[bool; 8]; 5]>());
    println!("Vec<Vec<bool>>  {:>3} bytes", size_of::<Vec<Vec<bool>>>());
    println!("String          {:>3} bytes", size_of::<String>());

    let hall = empty_hall(12, 20);
    println!("\nsala de 12×20: len {}, capacity {}", hall.len(), hall.capacity());
    println!("las filas están en el heap en  {:p}", hall.as_ptr());

    let moved = hall; // movimiento: se copian 24 bytes, el heap no se toca
    println!("después del movimiento         {:p}", moved.as_ptr());

    let copy = moved.clone(); // clonación: memoria nueva para todas las filas
    println!("las filas del clon             {:p}", copy.as_ptr());
}
