-- Sesiones y entradas vendidas.
CREATE TABLE sessions (
    id     INTEGER PRIMARY KEY,
    film   TEXT    NOT NULL,
    hall   INTEGER NOT NULL,
    seats  INTEGER NOT NULL CHECK (seats > 0)
);

CREATE TABLE tickets (
    id              INTEGER PRIMARY KEY,
    session_id      INTEGER NOT NULL REFERENCES sessions (id),
    seat            INTEGER NOT NULL,
    price           INTEGER NOT NULL,
    -- La clave que envía la taquilla. Repetir la petición con la misma clave
    -- no debe vender una segunda entrada.
    idempotency_key TEXT    NOT NULL UNIQUE,
    UNIQUE (session_id, seat)
);
