# P476 — topologia sintética em VMs

O protótipo inicia três kernels Linux em QEMU TCG dentro de um contêiner descartável. Cada VM recebe duas interfaces ligadas diretamente aos outros nós. O ensaio verifica mensagens TCP nos três pares, ausência de rota padrão IPv4 e IPv6 utilizável e recusa de conexão a dois controles IPv4. Os controles são listeners locais ao contêiner, verificados antes do ensaio.

## Executar

Requer Docker com suporte a contêineres Linux amd64. A construção acessa os repositórios Debian e o registro de imagens. A execução usa `--network none`, sistema de arquivos somente leitura e apenas `NET_ADMIN` para configurar o loopback do contêiner.

```bash
docker build --platform linux/amd64 -t ideal-mesh-p476-prototype tools/mesh-lab-observe/experiments/p476
docker run --rm --network none --read-only --cap-drop ALL --cap-add NET_ADMIN \
  --security-opt no-new-privileges --tmpfs /tmp:rw,nosuid,size=512m \
  ideal-mesh-p476-prototype sh -c '
    set -eu
    test "$(ls /sys/class/net)" = lo
    ip link set lo up
    ip addr add 192.0.2.1/32 dev lo
    ip addr add 192.0.2.2/32 dev lo
    cd /opt/p476
    sha256sum -c SHA256SUMS
    cat kernel-package.txt packages.txt
    if ./probe; then exit 1; else status=$?; test "$status" -eq 2; fi
    ./probe run /opt/p476/vmlinuz /opt/p476/initrd /tmp/p476-logs || {
      for log in /tmp/p476-logs/*; do echo "--- $log"; tail -35 "$log"; done
      exit 1
    }
  '
```

O resultado esperado inclui `P476_GUEST_VERIFIED` para cada nó e `P476_TOPOLOGY_OK guests=3 pairs=3 controls=2`. O workflow manual **P476 synthetic VM prototype** executa a mesma verificação na CI.

## Limites

- O host e o kernel do contêiner são compartilhados. Os enlaces são sockets locais do QEMU e os controles pertencem ao mesmo contêiner.
- O ensaio negativo cobre dois destinos IPv4 locais. A inspeção de rotas IPv6 não substitui sondagens IPv6 externas.
- O teste não avalia desempenho, hardware físico dedicado, Windows, ARM ou candidatos P35. A capacidade estimada em P461 e a revisão independente continuam pendentes.
- A imagem base usa um digest fixo. Os pacotes Debian vêm dos repositórios disponíveis na construção e suas versões e hashes são registrados na imagem. Os hashes internos detectam alterações locais, sem atestar a origem de forma independente.
