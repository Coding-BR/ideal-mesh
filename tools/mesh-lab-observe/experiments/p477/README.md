# P477 — ensaio do observador em Linux

O ensaio compila o próprio `mesh-lab-observe` e executa seus comandos `observe` e `probe` em dois kernels Linux QEMU. Cada guest tem uma interface Ethernet privada ligada ao outro. O ensaio confirma comunicação nos dois sentidos, duas negações com controles positivos locais e rejeição de uma rota padrão temporária em cada guest.

## Executar

Requer Docker com contêineres Linux amd64. A construção acessa o registro de imagens, Debian e crates.io. A execução desativa a rede do contêiner e usa apenas seu loopback para os controles.

```bash
docker build --platform linux/amd64 -t ideal-mesh-p476-prototype:local tools/mesh-lab-observe/experiments/p476
docker build --platform linux/amd64 -f tools/mesh-lab-observe/experiments/p477/Dockerfile \
  -t ideal-mesh-p477-observer:local .
docker run --rm --network none --read-only --cap-drop ALL --cap-add NET_ADMIN \
  --security-opt no-new-privileges --tmpfs /tmp:rw,nosuid,size=512m \
  ideal-mesh-p477-observer:local sh -c '
    set -eu
    test "$(ls /sys/class/net)" = lo
    ip link set lo up
    ip addr add 192.0.2.1/32 dev lo
    ip addr add 192.0.2.2/32 dev lo
    cd /opt/p476; sha256sum -c SHA256SUMS
    cd /opt/p477; sha256sum -c SHA256SUMS
    /opt/p476/probe run-observer /opt/p476/vmlinuz /opt/p477/initrd /tmp/p477-logs || {
      for log in /tmp/p477-logs/*; do echo "--- $log"; tail -70 "$log"; done
      exit 1
    }
  '
```

O resultado esperado contém `P477_GUEST_VERIFIED` para ambos os nós e `P477_OBSERVER_OK guests=2 controls=2`. O workflow manual **P477 real guest observer** repete o ensaio na CI.

## Limites

Os controles são listeners no mesmo contêiner. O host e o kernel do contêiner são compartilhados. A rota temporária existe somente no guest descartável. Os relatórios preservam `lab_acceptance=not_assessed`. O ensaio não comprova isolamento físico, capacidade, destinos externos reais ou execução dos candidatos P35.
