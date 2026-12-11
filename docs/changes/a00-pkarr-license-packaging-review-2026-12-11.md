# A00 — registro documental: licença e pacotes Rust PKARR

Data: 11/12/2026

## Escopo

P18 examinou o release Pubky/PKARR `v9.0.0` (`345230027f17b94a322df385d8ce7b3dac294de3`), os manifests de `pkarr 9.0.0` e `pkarr-relay 3.0.0`, e os respectivos artefatos `.crate`.

## Evidência registrada

- Os dois manifests declaram `MIT`.
- Os dois arquivos `.crate` publicados contêm um `LICENSE` regular de 1.067 bytes.
- O texto de licença extraído de ambos começa com “The MIT License (MIT)” e tem SHA-256 igual (`089e801f…39a29594`).
- Os SHA-256 dos `.crate` e os links dos artefatos estão no relatório P18.
- Não foram avaliados o grafo transitivo, headers/notices por arquivo, pacote JavaScript ou outros formatos.

## Impacto e verificações

Somente documentação e índices A00. Sem mudança normativa, dependência, API, código ou arquitetura. Foram listados/extraídos os membros `LICENSE` dos artefatos e calculados hashes; não houve build, teste ou execução de código upstream. Matriz continua N/D; nenhum candidato foi selecionado.

## Risco e reversão

A evidência é de metadado declarado e conteúdo de arquivo distribuído; não é parecer jurídico nem revisão completa de licenças. Reverter o registro e suas entradas remove apenas evidência documental.
