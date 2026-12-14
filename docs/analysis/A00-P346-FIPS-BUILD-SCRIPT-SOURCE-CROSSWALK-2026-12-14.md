# A00 P346 — crosswalk source/archive dos build scripts FIPS

Data: 14/12/2026. **Reconciliação documental de metadados e comparações por arquivo; nenhum script ou candidato foi executado.**

## Objetivo, escopo, risco e aceite

- **Objetivo:** determinar se todos os 43 entrypoints de build de dependências identificados em P344 têm conteúdo correspondente ao source no pin upstream registrado.
- **Escopo:** `build.rs`/`build/build.rs` das 302 dependências Cargo no closure normal/build FIPS P218; resultados por arquivo de P233 e os dois arquivos reconciliados em P345.
- **Risco:** confundir match do entrypoint com match de todo o archive/crate ou com segurança dinâmica do script.
- **Aceite:** cada arquivo de entrypoint deve ter correspondência exata ou equivalente após normalização CRLF/LF, com origem do resultado rastreável. O crosswalk dos 43 arquivos passou; o aceite do crate completo e de P35 permanece separado.

## Evidência e resultado

| Evidência | Quantidade | Resultado |
| --- | ---: | --- |
| Entry points listados no índice por arquivo P233 | 41 | 39 byte a byte; 2 após normalização CRLF/LF (`generic-array`, `tun`) |
| Entry points ausentes do índice P233, comparados em P345 | 2 | `serde` e `serde_core`, ambos iguais após normalização LF ao commit/path VCS pinado |
| Crosswalk de entrypoints | **43/43** | todos correspondem ao source pinned segundo a comparação disponível |

O status agregado registrado em P233 é heterogêneo: entre os 43 purls, 36 crates tiveram match byte a byte completo, dois tiveram match CRLF/LF, três (`bluer`, `ring`, `libdbus-sys`) registraram diferença de conteúdo/membros e dois (`serde`, `serde_core`) não foram empacotados por causa de dependências exatas yanked. Ainda assim, o campo por arquivo de P233 mostra que os `build.rs` de `bluer`, `ring` e `libdbus-sys` coincidem byte a byte; P345 confirma os dois scripts de `serde`/`serde_core`. Portanto, as diferenças agregadas registradas em P233 não são divergências nos 43 entrypoints examinados. [P233](A00-P233-CARGO-UPSTREAM-CONTENT-COMPARISON-2026-12-13.md) · [P234 — submódulos](A00-P234-SUBMODULE-CARGO-ARCHIVE-RECONCILIATION-2026-12-13.md) · [P235 — membros residuais](A00-P235-RESIDUAL-CARGO-ARCHIVE-MEMBERSHIP-2026-12-13.md) · [P345](A00-P345-SERDE-BUILD-SCRIPT-PIN-COMPARISON-2026-12-14.md).

## Limites e consequência para P35

O resultado fecha a correspondência source/archive **dos entrypoints de build script**, não de todos os arquivos dos crates, nem a semântica completa de efeitos no host, subprocessos condicionais, wrappers ou acesso indireto à rede. P218 é o grafo de dependências normal/build, não um registro das unidades efetivamente compiladas. P35 continua **não aceito** até o laboratório e a política de egress serem demonstráveis.

Sem mudança de código, dependência, snapshot, ADR ou arquitetura. Sem execução de build, teste, script, candidato ou tráfego de validação. Gate A00 permanece pendente.
