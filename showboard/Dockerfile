# Imagen del panel. Se compila desde la raíz del workspace:
#   docker build -f showboard/Dockerfile -t showboard .
# Hace falta la raíz porque allí están Cargo.lock y el manifiesto del workspace.

# Compilación. En Alpine, Rust compila por defecto para musl: el binario es estático y no
# necesita libc en la imagen. La versión de Rust es la misma que en rust-toolchain.toml.
FROM rust:1.100-alpine AS build
WORKDIR /src
COPY . .
# La caché del registro y de target se conserva entre compilaciones, pero no llega a las
# capas de la imagen. Por eso copiamos el binario desde target en el mismo RUN.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked -p showboard \
    && cp target/release/showboard /showboard

# Ejecución: imagen vacía, solo el binario y la cartelera. Sin shell ni gestor de paquetes.
FROM scratch
COPY --from=build /showboard /showboard
COPY showboard/data/films.json /data/films.json
# Al 127.0.0.1 del contenedor no se llega desde fuera: escuchamos en todas las direcciones.
ENV SHOWBOARD_ADDR=0.0.0.0:8080 SHOWBOARD_FILMS=/data/films.json
# En scratch no hay /etc/passwd, así que el usuario se indica con un número.
USER 10001:10001
EXPOSE 8080
ENTRYPOINT ["/showboard"]
