# Registro P222 — triagem textual dos archives sem caminho de licença

- **Objetivo:** examinar os 35 archives únicos que restaram sem caminho convencional em P220 após P221.
- **Achados:** 35/35 hashes e declarações Cargo conferem com P220/P219. Dezesseis archives têm marcador adicional em README ou header de `src/lib.rs`; 19 só apresentaram a declaração Cargo no escopo textual lido. Links locais de `const-str`, `delegate` e Rust Nostr apontam para arquivos ausentes no `.crate`; quatro badges OpenTelemetry apontam para licenças externas. `bitcoin_hashes` tem header SPDX CC0 e dois archives bitcoin não carregam `.cargo_vcs_info.json`.
- **Arquivos:** relatório/CSV P222; atualização de README, changelog, índice P25, ledger A00, candidatos, matriz e fichas FIPS, Freenet e rust-libp2p.
- **Checagens:** leitura por archive sem executar conteúdo; comparação SHA e manifest 35/35; CSV com 35 linhas, 16 marcadores adicionais e 19 resultados somente de manifest no escopo; links locais e `git diff --check` passaram. Nenhum build/teste executado.
- **Limites:** scan limitado a manifests, README e 50 linhas iniciais de `src/lib.rs`; sem comparação da árvore upstream e sem conclusão jurídica. Gate A00 continua pendente.
