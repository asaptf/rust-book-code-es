//! El cangrejo Ferris camina de lado. Ejemplo de los capítulos 1 y 2:
//! con él comprobamos la instalación y vemos qué sabe hacer un IDE.

/// Posición del cangrejo en la arena.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Position {
    x: i32,
    y: i32,
}

impl Position {
    /// Un paso de lado: solo cambia `x`, porque los cangrejos no caminan hacia delante.
    fn step_sideways(self, steps: i32) -> Position {
        Position { x: self.x + steps, y: self.y }
    }
}

fn main() {
    let start = Position { x: 0, y: 0 };
    let path: Vec<Position> = (1..=3).map(|n| start.step_sideways(n)).collect();

    for p in &path {
        println!("Ferris está en ({}, {})", p.x, p.y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crab_moves_only_sideways() {
        let p = Position { x: 0, y: 0 }.step_sideways(2);
        assert_eq!(p, Position { x: 2, y: 0 });
    }
}
