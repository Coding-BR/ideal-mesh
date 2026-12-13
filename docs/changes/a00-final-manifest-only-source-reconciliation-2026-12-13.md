# Registro P224 — reconciliação final de sources manifest-only

- **Objetivo:** examinar os 18 casos finais P222 sem sinal textual além do manifest.
- **Escopo:** 18 archives; pins de `.cargo_vcs_info.json`; sete repositórios.
- **Achados:** SHA dos archives confere em 18/18. Quarenta e quatro de 45 arquivos selecionados coincidem byte a byte; `match-lookup/src/lib.rs` coincide após normalizar quebras LF/CRLF. Treze sources têm documentação integral: asn1-rs, 11 crates Wasmtime e o arquivo MIT de `match-lookup` com espaço inicial no nome. Cinco árvores não apresentam arquivo convencional de licença/notice.
- **Arquivos:** relatório/CSV P224; atualização de changelog, índice P25, fichas libp2p/FIPS/Freenet, matriz e ETAPA-00.
- **Checagens:** contagens e hashes validados; links locais e `git diff --check` conferidos antes do commit. Nenhum build/teste executado.
- **Limites:** source presente não prova redistribuição; nomes não convencionais podem escapar à varredura; sem conclusão jurídica ou seleção. Gate A00 pendente.
