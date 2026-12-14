# Registro de mudança — recheck das flags P99/P100 do Freenet

- **Data:** 14/12/2026
- **Etapa:** A00, recheck de privacidade e precedência de configuração.
- **Objetivo e escopo:** revalidar as flags `reference-ping-enabled` e `iface-tx-enabled`, os gates de inicialização e os payloads nos pins `v0.2.177` e `main` atual.
- **Resultado:** ambas continuam booleanas e `false` por padrão; um `true` persistido ainda prevalece sobre estado falso/ausente em CLI/env. Os probes só iniciam com telemetria principal ativa, fora de teste e com a respectiva flag ligada. Payloads continuam associados ao `peer_id`; P99 faz DNS UDP externo fixo e P100 estima TX do host Linux não-loopback.
- **Arquivos atualizados:** relatório P264, relatórios P99/P100, ficha Freenet, `README.md`, `CHANGELOG.md`, `docs/audit/ETAPA-00.md`, `docs/audit/MATRIZ.md`, `docs/audit/CANDIDATOS.md` e este registro.
- **Verificação:** `git ls-remote` confirmou tag `v0.2.177` no commit `725d894...` e `main` em `50ebd68...`; leitura estática dos arquivos de configuração, gates, probes e emissão dos dois pins; `git diff --check`. Nenhum teste, build, script, query DNS, medição de interface ou tráfego foi executado.
- **Arquitetura e snapshots:** sem mudança; ADRs, requisitos, dependências, notas e snapshots permanecem inalterados.
- **Limite:** configuração dos gateways em produção, entrega dos eventos e política do collector não foram verificados. Os probes são opt-in por padrão; o problema analisado é a impossibilidade de desligá-los individualmente via CLI/env depois de persistido `true`. Gate A00 continua PENDENTE.
