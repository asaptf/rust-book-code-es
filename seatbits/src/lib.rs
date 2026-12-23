//! Envoltorio seguro para la biblioteca en C seatbits (la cabecera es `csrc/seatbits.h`).
//!
//! Todo el `unsafe` del paquete está aquí, con un comentario `SAFETY` por bloque.
//! Desde fuera solo se ve el tipo seguro [`Hall`].

use std::ffi::CStr;
use std::ptr::NonNull;
use std::sync::{Mutex, MutexGuard};

/// Declaraciones directas de las funciones de `csrc/seatbits.h`. El módulo es privado: una
/// llamada que no pasara por [`Hall`] se saltaría el bloqueo `LIBRARY`.
mod ffi {
    use std::ffi::c_char;
    use std::ffi::c_int;

    /// Sala opaca de C.
    #[repr(C)]
    pub struct sb_hall {
        _private: [u8; 0],
    }

    unsafe extern "C" {
        pub fn sb_new(rows: u32, cols: u32) -> *mut sb_hall;
        pub fn sb_free(hall: *mut sb_hall);
        pub fn sb_take(hall: *mut sb_hall, row: u32, col: u32) -> c_int;
        pub fn sb_free_seats(hall: *const sb_hall, out: *mut u32, cap: usize) -> usize;
        pub fn sb_last_error() -> *const c_char;
    }
}

/// Error de la biblioteca: el texto de `sb_last_error`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeatError(pub String);

impl std::fmt::Display for SeatError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for SeatError {}

/// Resultado de `take`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Taken {
    /// Esta llamada ha ocupado el asiento.
    Now,
    /// El asiento ya estaba ocupado.
    Already,
}

/// Una sala. Es dueña de la sala de C y la libera al destruirse.
///
/// Una sala se puede pasar a otro hilo (`Send`), pero no se puede usar la misma sala desde
/// dos hilos a la vez (no hay `Sync`):
///
/// ```compile_fail
/// let hall = seatbits::Hall::new(2, 2).unwrap();
/// std::thread::scope(|s| {
///     s.spawn(|| hall.free_seats());
///     s.spawn(|| hall.free_seats());
/// });
/// ```
pub struct Hall {
    raw: NonNull<ffi::sb_hall>,
}

// SAFETY: la sala de C no está ligada a un hilo, se puede usar y liberar en otro. LIBRARY
// evita la carrera por el búfer de error común: toda llamada a la biblioteca se hace con
// ese bloqueo tomado. No implementamos Sync: nadie necesita &Hall desde dos hilos a la vez.
unsafe impl Send for Hall {}

/// La biblioteca no es segura entre hilos: `sb_last_error` es un solo búfer para todo el
/// programa. Cada llamada, y la lectura del error, se hace con este bloqueo tomado.
static LIBRARY: Mutex<()> = Mutex::new(());

fn library() -> MutexGuard<'static, ()> {
    // Mutex<()> no guarda datos: que quede envenenado tras un panic no estropea nada.
    LIBRARY.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl Hall {
    /// Crea una sala de `rows × cols`; da error si una medida está fuera de 1..=1000.
    pub fn new(rows: u32, cols: u32) -> Result<Hall, SeatError> {
        let lock = library();
        // SAFETY: sb_new admite cualquier valor y avisa de los errores con NULL.
        let raw = unsafe { ffi::sb_new(rows, cols) };
        match NonNull::new(raw) {
            Some(raw) => Ok(Hall { raw }),
            None => Err(last_error(&lock)),
        }
    }

    /// Ocupa un asiento; da error si ese asiento no existe.
    pub fn take(&mut self, row: u32, col: u32) -> Result<Taken, SeatError> {
        let lock = library();
        // SAFETY: self.raw viene de sb_new y aún no se ha liberado (solo lo hace Drop);
        // &mut self garantiza que nadie más está usando la sala en este momento.
        match unsafe { ffi::sb_take(self.raw.as_ptr(), row, col) } {
            0 => Ok(Taken::Now),
            1 => Ok(Taken::Already),
            _ => Err(last_error(&lock)),
        }
    }

    /// Códigos de los asientos libres (`fila * 1000 + asiento`) en orden ascendente.
    pub fn free_seats(&self) -> Vec<u32> {
        let _lock = library();
        // SAFETY: con cap = 0, out no se lee ni se escribe; la sala está viva, como en take.
        let total = unsafe { ffi::sb_free_seats(self.raw.as_ptr(), std::ptr::null_mut(), 0) };
        // Un vector de ceros en vez de with_capacity y set_len: un unsafe menos.
        let mut seats = vec![0; total];
        // SAFETY: out apunta a seats.len() elementos u32; la biblioteca escribe como máximo
        // cap = seats.len(). La sala no ha cambiado entre las dos llamadas: take necesita
        // &mut self, y no se puede obtener mientras viva nuestro &self.
        unsafe { ffi::sb_free_seats(self.raw.as_ptr(), seats.as_mut_ptr(), seats.len()) };
        seats
    }
}

impl Drop for Hall {
    fn drop(&mut self) {
        let _lock = library();
        // SAFETY: self.raw viene de sb_new y se libera exactamente una vez: Hall no
        // implementa Clone, y después de drop nadie puede llegar a él.
        unsafe { ffi::sb_free(self.raw.as_ptr()) }
    }
}

/// Copia el texto del último error antes de que lo sobrescriba el siguiente.
/// Recibe el bloqueo como prueba: sin él no se puede llamar a la función, y hay que
/// tomarlo antes de la llamada que ha fallado.
fn last_error(_lock: &MutexGuard<'static, ()>) -> SeatError {
    // SAFETY: función sin argumentos que solo devuelve un puntero.
    let ptr = unsafe { ffi::sb_last_error() };
    // SAFETY: ptr apunta al búfer estático de la biblioteca, que acaba en cero y vive tanto
    // como el programa. El error siguiente lo sobrescribirá, así que copiamos la cadena de
    // inmediato, con el mismo bloqueo tomado que la llamada que ha fallado.
    let text = unsafe { CStr::from_ptr(ptr) };
    SeatError(text.to_string_lossy().into_owned())
}
