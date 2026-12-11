# A00 P33 — subprocesso Cargo no ramo Windows

Leitura estática de `tun 0.8.14` identificou um `cargo metadata` filho sem `--locked`, `--offline` ou `--no-deps`, seguido da cópia de uma DLL empacotada de `wintun-bindings`. A dependência `tun` do FIPS está sob `cfg(unix)`: o ramo não é ativo no perfil Linux analisado e não faz parte do build nativo Windows da matriz FIPS. A interação de host/alvo em cross-compilação e o comportamento de rede do Cargo filho não foram observados.

Relatório [P33](../analysis/A00-P33-WINDOWS-BUILD-SUBPROCESS-REVIEW-2026-12-11.md). Nenhum script ou build executado; gate A00 permanece pendente.
