# A00 P199 — conntrack após remoção de port-forward

- **Objetivo e escopo:** analisar o efeito de remover uma regra inbound `port_forwards[]` no FIPS `master` `f89d36765d0e2acf028aea2e5a82481036c13052` enquanto há sessão estabelecida.
- **Mudança:** criado o relatório [A00-P199](../analysis/A00-P199-FIPS-MASTER-NAT-CONNTRACK-PORT-FORWARD-REVOCATION-REVIEW-2026-12-12.md), comparando rebuild/cleanup do gateway com o comportamento NAT do kernel Linux fixado.
- **Efeito:** regras novas deixam de criar DNAT; sessões conntrack existentes podem conservar o binding NAT até expiração. O gateway não faz flush seletivo nem drena conexões de um port-forward, e o firewall empacotado aceita `established,related` antes dos drop-ins de restrição.
- **Limites:** efeito restrito a sessões existentes e condicionado aos hooks/rotas permanecerem. Não demonstra acesso a novos fluxos ou exploração; requisito de corte imediato não está especificado. Nenhum runtime/build/teste executado.
- **Arquivos/índices:** relatório P199, este registro, `CHANGELOG.md`, `docs/audit/ETAPA-00.md`, `docs/audit/MATRIZ.md`, `docs/audit/CANDIDATOS.md` e `docs/audit/FICHA-FIPS.md`.
- **Arquitetura:** sem mudança; ADRs e snapshots mantidos.
