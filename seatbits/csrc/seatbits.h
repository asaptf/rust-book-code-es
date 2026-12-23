/* seatbits: mapa de los asientos ocupados de una sala. La biblioteca tiene quince años y la
 * usan taquillas escritas en C. No se puede cambiar: Rust tiene que usarla tal como es. */
#ifndef SEATBITS_H
#define SEATBITS_H

#include <stddef.h>
#include <stdint.h>

typedef struct sb_hall sb_hall;

/* Crea una sala de rows × cols con todo libre. Filas y asientos se numeran desde 1.
 * Devuelve NULL si rows o cols es 0 o mayor que 1000, o si no hay memoria suficiente;
 * el motivo está en sb_last_error(). Se libera con sb_free. */
sb_hall *sb_new(uint32_t rows, uint32_t cols);

/* Libera la sala. Se admite NULL. No se puede liberar dos veces la misma sala. */
void sb_free(sb_hall *hall);

/* Ocupa un asiento. 0: ocupado ahora, 1: ya estaba ocupado, -1: no existe ese asiento
 * (el motivo está en sb_last_error()). */
int sb_take(sb_hall *hall, uint32_t row, uint32_t col);

/* Escribe en out los códigos de los asientos libres (row * 1000 + col) en orden ascendente,
 * cap como máximo. Devuelve el total de asientos libres, que puede ser mayor que cap. out
 * puede ser NULL si cap es 0: así se averigua cuánto espacio hace falta. */
size_t sb_free_seats(const sb_hall *hall, uint32_t *out, size_t cap);

/* Texto del último error. La cadena vive en un búfer estático de la biblioteca y el error
 * siguiente la sobrescribe. La biblioteca no es segura entre hilos: una misma sala y
 * sb_last_error no se pueden usar desde varios hilos a la vez. */
const char *sb_last_error(void);

#endif
