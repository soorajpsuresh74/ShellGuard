FROM rust:1-bookworm AS build
WORKDIR /src
COPY . .
RUN cargo build --release -p shellguard-server

FROM debian:bookworm-slim
RUN useradd --system --create-home --uid 10001 shellguard && mkdir /data && chown shellguard /data
COPY --from=build /src/target/release/shellguard-server /usr/local/bin/shellguard-server
USER shellguard
ENV SHELLGUARD_DATA_DIR=/data
EXPOSE 8080
VOLUME /data
ENTRYPOINT ["shellguard-server"]
