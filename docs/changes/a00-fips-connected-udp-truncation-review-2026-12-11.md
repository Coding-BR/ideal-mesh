# A00 — limite de recepção UDP conectado no FIPS

**Objetivo:** comparar o tamanho de buffer e o tratamento de truncagem entre o receive wildcard e o fast path UDP conectado.

**Escopo/interfaces:** leitura estática do FIPS v0.5.3 fixado no SHA registrado no relatório P70; `UdpConfig.mtu`, `PeerRecvDrain`, `ReceivedPacket` e validação FMP. Nenhuma alteração de código upstream ou arquitetura no Ideal Mesh.

**Risco:** o drain conectado usa 1600 bytes fixos em vez de `mtu + 100` e ignora `MSG_TRUNC`; a diferença pode ampliar o ingresso no default ou truncar datagramas com MTU configurado maior. Efeito de SO/runtime permanece sem prova.

**Aceite desta análise:** comparar os dois caminhos, conferir uso das flags Linux/macOS e limitar conclusões condicionais. `git diff --check`; sem build, testes ou runtime.
