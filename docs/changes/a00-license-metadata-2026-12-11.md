# A00 — inventário preliminar de metadados de licença (11/12/2026)

## Mudanças

- Criado `docs/analysis/A00-P4-DEPENDENCY-LICENSES-2026-12-11.csv` com 2.017 registros Cargo, fixados aos SHAs das três releases.
- Criado `docs/analysis/A00-P4-LICENSE-METADATA-2026-12-11.md` com contagens, lacunas locais e limites do inventário.
- O all-features do Freenet tem 11 membros locais sem campo `license` nem `license-file`; dependências externas nos três grafos têm pelo menos uma dessas declarações no metadata consultado.
- README, matriz e histórico apontam para P4. A matriz continua N/D; nenhuma seleção, integração ou avaliação jurídica foi feita.

## Método e efeitos locais

- Executado `cargo metadata --locked --all-features --format-version 1` nos clones fixados de FIPS, Freenet core e rust-libp2p. Não houve build, execução de script, teste, fuzz, benchmark ou execução de binário.
- O Cargo baixou arquivos de crate para o cache local durante a resolução dos metadados. Nenhum código foi copiado para o Ideal Mesh e nenhum Cargo.lock foi alterado.
- O CSV reproduz campos declarados em manifests. Não inspeciona texto de licenças, headers, notices, assets ou conteúdo embarcado.

## Verificação e limites

- A planilha CSV foi reaberta pelo PowerShell; 2.017 linhas de dados foram lidas e a separação dos 11 registros sem licença corresponde a membros locais do workspace Freenet.
- `git diff --check` será usado antes do commit; testes Rust não foram executados.
- Compatibilidade depende de definir a licença do Ideal Mesh, resolver features/alvos de distribuição e realizar inspeção arquivo a arquivo com revisão humana.

Rollback: reverter o commit desta documentação e o CSV derivado.
