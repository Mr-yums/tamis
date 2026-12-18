# Tamis — image en deux étapes : compilation Rust, puis exécution minimale.
FROM rust:1-slim-bookworm AS construction
WORKDIR /src
COPY Cargo.toml Cargo.lock rustfmt.toml ./
COPY crates crates
COPY web web
COPY docs docs
RUN cargo build --release --locked -p tamis

FROM debian:bookworm-slim
RUN apt-get update \
 && apt-get install -y --no-install-recommends tzdata \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --system --uid 10001 --home-dir /app tamis \
 && mkdir -p /donnees /cle && chown tamis /donnees /cle && chmod 700 /donnees /cle
WORKDIR /app
COPY --from=construction /src/target/release/tamis /usr/local/bin/tamis
COPY exemples /app/exemples
COPY docker/entree.sh /usr/local/bin/tamis-entree
RUN chmod -R a+rX /app/exemples && chmod 755 /usr/local/bin/tamis-entree
ENV TAMIS_ADRESSE=0.0.0.0:8890 \
    TAMIS_DONNEES=/donnees \
    TAMIS_CLE_SECRETS=/cle/cle-secrets \
    TAMIS_REJEU_FICHIER=/app/exemples/snapshot-glassdoor-lyon-20.json \
    TZ=Europe/Paris
# Pas de USER : le point d'entrée démarre en root le temps de rendre /exports inscriptible, puis
# lance Tamis sous le compte « tamis » (docker/entree.sh).
VOLUME ["/donnees", "/cle"]
EXPOSE 8890
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s CMD ["tamis", "sante"]
ENTRYPOINT ["tamis-entree"]
CMD ["tamis"]
