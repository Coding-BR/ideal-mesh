# P479 — revisão dedicada com relatórios de guests

O ensaio usa o observador Rust em VMs Linux e o revisor P462 no contêiner. Três pares são executados em sequência. Cada par coleta observação, capacidade e sondas reais. Os controles positivos são medidos no contêiner enquanto os guests permanecem ativos. O revisor recebe os manifestos de exemplo e os relatórios coletados.

## Executar

Requer Docker para Linux amd64. A construção acessa os registros de imagens e pacotes. A execução usa apenas o loopback do contêiner.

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
    for dir in /opt/p476 /opt/p477 /opt/p479; do (cd "$dir"; sha256sum -c SHA256SUMS); done
    /opt/p476/probe run-evidence /opt/p476/vmlinuz /opt/p477/initrd /tmp/p479 /opt/p479 \
      /opt/p477/root/bin/mesh-lab-observe
  '
```

O resultado esperado inclui `P479_DEDICATED_REVIEW_OK`. O workflow manual **P479 synthetic dedicated review** também repete os ensaios P476 e P477.

## Limites

Os guests são recriados entre pares e compartilham host e contêiner. As capacidades observadas ficam abaixo das metas. Os controles são locais ao contêiner e os arquivos de evidência física são identificados como sintéticos. O ensaio verifica a cadeia de coleta e a rejeição de uma sonda adulterada. A identidade física, a topologia real e o aceite P35 exigem revisão independente.
