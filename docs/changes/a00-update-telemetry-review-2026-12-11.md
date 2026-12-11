# A00 P26 — update e telemetria

Data: 11/12/2026.

Revisão somente estática nos SHAs primários. P26 identificou auto-update via GitHub e reporter de telemetria HTTP externo ligado por padrão no Freenet; FIPS responde métricas no control socket e não apresentou exporter/update cliente no `src` consultado; a facade libp2p delega update e exportação e não inclui feature `metrics` no perfil escolhido.

As três fichas parciais foram atualizadas. O [relatório P26](../analysis/A00-P26-UPDATE-TELEMETRY-2026-12-11.md) lista fontes, risco de privacidade, escopo e lacunas. Sem build, teste, execução, mudança de requisitos ou arquitetura; gate A00 segue pendente.
