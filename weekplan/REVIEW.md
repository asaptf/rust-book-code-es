# Lista de comprobación para la revisión

1. Compara la descripción del cambio con `git show --stat`: qué archivos toca y si
   sobra alguno.
2. Empieza por los tests. ¿Cuáles se han modificado o borrado? ¿Alguna comprobación es
   ahora más débil? ¿Fallará cada test nuevo si la implementación está mal?
3. Ejecuta `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` y
   `cargo test`.
4. API pública: qué ha cambiado en las firmas `pub` y si eso rompe el código que llama.
5. Errores: ante cada `Ok(())`, `if let`, `.ok()`, `unwrap_or*` y `as`, pregúntate qué
   pasa con un dato de entrada incorrecto y si el error desaparece sin avisar.
6. Invariantes: si un tipo tiene una regla que comprueba el constructor o el método
   que añade elementos, mira si el código nuevo se la salta.
7. Líneas borradas: qué se ha ido con ellas.
8. Límites: cero, el máximo, valores negativos, colecciones vacías, argumentos iguales.
