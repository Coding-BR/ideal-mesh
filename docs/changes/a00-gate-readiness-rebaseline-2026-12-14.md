# Registro de mudança — rebaseline de prontidão A00 (P265)

- **Data:** 14/12/2026.
- **Objetivo:** atualizar a fotografia P252 com as evidências P253–P264 e consultar os ponteiros dos comparadores prioritários.
- **Escopo:** documentação de auditoria; confirmação read-only de branches e tags FIPS, Freenet e rust-libp2p; nenhuma alteração em candidato.
- **Resultado:** FIPS `master`, Freenet `main` e rust-libp2p `master` permanecem nos SHAs já auditados. Os releases-base também permanecem fixados. As comparações adicionais de archives reduzem lacunas de conteúdo, mas não provam publicação reproduzível nem proveniência; Gate A00 continua pendente.
- **Arquivos:** relatório P265; `README.md`; `CHANGELOG.md`; `docs/audit/ETAPA-00.md`; `docs/audit/MATRIZ.md`; `docs/audit/CANDIDATOS.md`; `docs/audit/FICHA-RUST-LIBP2P.md`; este registro.
- **Verificação:** `git ls-remote` para branches e tags; consulta à página oficial de releases rust-libp2p; leitura dos relatórios P213/P214 e P248/P253–P264; `git diff --check` após a edição. Não executei testes, builds, scripts ou tráfego.
- **Arquitetura e limites:** sem mudança em arquitetura, ADR, requisito, dependência, snapshot, nota ou seleção. A matriz permanece N/D; licenças, runtime, interop, benchmarks e revisão humana continuam pendentes.
