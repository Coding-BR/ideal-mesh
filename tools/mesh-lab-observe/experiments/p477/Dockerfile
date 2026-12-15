FROM rust@sha256:391b75c3f92c9be38199a8c5b93a4e05394f1b33e288aac99f327706f918a578 AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
COPY tools/mesh-architecture/Cargo.toml ./tools/mesh-architecture/Cargo.toml
COPY tools/mesh-architecture/src ./tools/mesh-architecture/src
COPY tools/mesh-lab-observe/Cargo.toml ./tools/mesh-lab-observe/Cargo.toml
COPY tools/mesh-lab-observe/src ./tools/mesh-lab-observe/src
RUN RUSTFLAGS="-C target-feature=+crt-static" cargo build --locked --release -p mesh-lab-observe

FROM ideal-mesh-p476-prototype:local
COPY --from=build /src/target/release/mesh-lab-observe /opt/p477/root/bin/mesh-lab-observe
RUN set -eu; \
    install -D -m 0755 /usr/sbin/ip /opt/p477/root/bin/ip; \
    install -D -m 0755 /usr/bin/df /opt/p477/root/bin/df; \
    for executable in /usr/sbin/ip /usr/bin/df; do \
      ldd "$executable" | awk '/=> \// {print $3} $1 ~ /^\// {print $1}' | \
        while IFS= read -r file; do install -D -m 0755 "$file" "/opt/p477/root$file"; done; \
    done; \
    /opt/p476/probe pack-extra /bin/busybox /opt/p476/e1000.ko /opt/p477/initrd /opt/p477/root; \
    cd /opt/p477; sha256sum initrd > SHA256SUMS
COPY tools/mesh-lab-observe/p35-manifest.example.json tools/mesh-lab-observe/p35-dedicated-manifest.example.json /opt/p479/
RUN cd /opt/p479; sha256sum *.json > SHA256SUMS
WORKDIR /tmp
