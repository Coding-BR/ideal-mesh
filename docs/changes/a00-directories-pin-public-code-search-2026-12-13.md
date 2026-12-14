# Registro de mudança — busca pública pelo pin de `directories@6.0.0`

- **Data:** 13/12/2026
- **Etapa:** A00, recuperação de pin de dependência.
- **Objetivo e escopo:** ampliar a busca pelo SHA `7ff1b6d3222e752c76d0e9aa786b399f620320af` após P248/P254, sem adotar fonte alternativa.
- **Resultado:** Sourcegraph localizou uma ocorrência em metadados vendorizados no repositório PandoraLauncher; a cópia repete o SHA do crate e não contém objeto/histórico Git do upstream. A cobertura de indexação é incompleta. Software Heritage apresentou desafio anti-bot e grep.app retornou HTTP 429; nenhum dos dois deu evidência utilizável. O pin permanece `source-unavailable`.
- **Arquivos atualizados:** relatório P261, ficha Freenet, `README.md`, `CHANGELOG.md`, `docs/audit/ETAPA-00.md`, `docs/audit/MATRIZ.md`, `docs/audit/CANDIDATOS.md` e este registro.
- **Verificação:** consulta estática de busca pública e leitura do arquivo downstream fixado no commit `7340d04edecb2775775b9fa2d69ac1e6ad73e7b9`; `git diff --check`. Sem build, teste, Cargo, script ou execução de código.
- **Arquitetura e snapshots:** sem mudança; ADRs, requisitos, dependências, notas e snapshots permanecem inalterados.
- **Limite:** não se recuperou o objeto upstream nem se autenticou a publicação; Gate A00 continua PENDENTE.
