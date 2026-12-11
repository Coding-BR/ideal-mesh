# A00 P32 — rede em scripts de build

Triagem estática dos 128 scripts `custom-build` dos perfis P25 não encontrou clientes HTTP/TCP, `curl`/`wget` ou comandos de download. Os comandos Git identificados leem metadados locais; menções de submódulo em AWS-LC são apenas diagnóstico. A análise não cobre o comportamento interno de wrappers, CMake, `configure` ou outras ferramentas chamadas.

Relatório [P32](../analysis/A00-P32-BUILD-SCRIPT-NETWORK-SCREEN-2026-12-11.md). Sem execução/build/teste; gate A00 continua pendente.
