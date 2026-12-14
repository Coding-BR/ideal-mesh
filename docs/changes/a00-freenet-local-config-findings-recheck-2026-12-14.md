# Registro de mudança — recheck da configuração local do Freenet

- **Data:** 14/12/2026
- **Etapa:** A00, recheck de privacidade e consistência da configuração.
- **Objetivo e escopo:** revalidar P179 no release `v0.2.177` e no `main` upstream corrente, incluindo opt-out de telemetria compartilhado e consumidores de configuração local.
- **Resultado:** os dois limites de P179 continuam presentes. TOML compartilhado inválido pode fazer o opt-out falhar aberto quando `local/config.toml` já existe; em cenário somente leitura com apenas `local/config.json`, `open` e `service report` continuam restritos a TOML.
- **Arquivos atualizados:** relatório P263, recheck no relatório P179, ficha Freenet, `README.md`, `CHANGELOG.md`, `docs/audit/ETAPA-00.md`, `docs/audit/MATRIZ.md`, `docs/audit/CANDIDATOS.md` e este registro.
- **Verificação:** `git ls-remote` confirmou tag `v0.2.177` no commit `725d894...` e `main` em `50ebd68...`; leitura estática de `config.rs`, `open_link.rs`, `report.rs` e testes-fonte nos dois pins; `git diff --check`. Nenhum teste, build ou script foi executado.
- **Arquitetura e snapshots:** sem mudança; ADRs, requisitos, dependências, notas e snapshots permanecem inalterados.
- **Limite:** cenários não foram reproduzidos dinamicamente e efeitos dependem de configuração local inconsistente/somente leitura. Nenhum vetor remoto para alterar esses arquivos foi identificado. Gate A00 continua PENDENTE.
