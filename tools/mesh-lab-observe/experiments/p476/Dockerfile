FROM rust@sha256:391b75c3f92c9be38199a8c5b93a4e05394f1b33e288aac99f327706f918a578

RUN set -eu; \
    apt-get update; \
    DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
      qemu-system-x86 busybox-static xz-utils zstd iproute2; \
    mkdir -p /opt/p476 /tmp/p476-build; \
    cd /tmp/p476-build; \
    kernel_pkg="$(apt-cache depends linux-image-amd64 | awk '/Depends: linux-image-/ {print $2; exit}')"; \
    test -n "$kernel_pkg"; \
    apt-get download "$kernel_pkg"; \
    set -- ./*.deb; test "$#" -eq 1; \
    dpkg-deb -f "$1" Package Version > /opt/p476/kernel-package.txt; \
    dpkg-deb -x "$1" /tmp/p476-build/kernel; \
    module="$(find /tmp/p476-build/kernel -name 'e1000.ko*' | head -1)"; \
    kernel="$(find /tmp/p476-build/kernel/boot -name 'vmlinuz-*' | head -1)"; \
    test -n "$module"; test -n "$kernel"; \
    cp "$kernel" /opt/p476/vmlinuz; \
    case "$module" in \
      *.xz) xz -dc "$module" > /opt/p476/e1000.ko ;; \
      *.zst) zstd -dc "$module" > /opt/p476/e1000.ko ;; \
      *.gz) gzip -dc "$module" > /opt/p476/e1000.ko ;; \
      *) cp "$module" /opt/p476/e1000.ko ;; \
    esac; \
    dpkg-query -W qemu-system-x86 busybox-static xz-utils zstd iproute2 > /opt/p476/packages.txt; \
    rm -rf /tmp/p476-build /var/lib/apt/lists/*

COPY prototype.rs evidence.rs /opt/p476/
RUN set -eu; \
    rustc --edition=2024 -C target-feature=+crt-static /opt/p476/prototype.rs -o /opt/p476/probe; \
    rustc --edition=2024 --test /opt/p476/prototype.rs -o /tmp/p476-tests; \
    /tmp/p476-tests; rm /tmp/p476-tests; \
    /opt/p476/probe pack /bin/busybox /opt/p476/e1000.ko /opt/p476/initrd; \
    cd /opt/p476; \
    sha256sum vmlinuz e1000.ko probe initrd kernel-package.txt packages.txt > SHA256SUMS

WORKDIR /tmp
