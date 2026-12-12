# A00 P179 — isolamento de configuração local no Freenet

- **Data:** 12/12/2026
- **Objetivo:** revisar o PR Freenet #6797, incluído em `v0.2.177`.
- **Escopo:** seleção/persistência de config por modo, seed local, gateways, telemetria e consumidores `open`/`service report`.
- **Resultado:** `freenet local` grava em `config_dir/local`, sem reescrever config e gateways do modo Network; a origem compartilhada é usada como seed antes do primeiro arquivo local. Leitura estática confirma os caminhos principais e os testes-fonte correspondentes.
- **Limites:** o opt-out compartilhado pode ser ignorado se TOML inválido faz `peek_telemetry_opt_out` retornar falso; consumidores `open`/`report` não leem JSON local quando a gravação TOML falha. Ambos condicionais; sem caminho remoto demonstrado.
- **Verificação:** leitura estática de código e testes-fonte; scripts, build, testes e rede não executados. Tag sem assinatura verificada.
- **Decisão:** nenhuma nota muda; matriz N/D e Gate A00 PENDENTE.
- **Arquitetura e snapshots:** sem mudança no Ideal Mesh; ADRs e snapshots inalterados.
- **Relatório:** [A00-P179-FREENET-LOCAL-CONFIG-ISOLATION-REVIEW-2026-12-12.md](../analysis/A00-P179-FREENET-LOCAL-CONFIG-ISOLATION-REVIEW-2026-12-12.md).
