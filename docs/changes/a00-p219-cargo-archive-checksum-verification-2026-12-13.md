# Registro P219 — checksums dos archives Cargo

- **Objetivo:** conferir os archives dos três SBOMs nativos Linux contra os checksums registrados pelo Cargo.
- **Resultado:** 899 linhas de dependências de registry comparadas; todas coincidem em 650 identidades únicas `nome@versão`. As dez crates locais do perfil rust-libp2p são do workspace fixado e não têm archive de registry.
- **Fixação:** Freenet `725d894a545d5c80abed12f53253413d800f336f`, FIPS `f4a5b4a8e61e340e6be7551608109a5c399f8353` e rust-libp2p `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`; lockfiles rechecados e inalterados.
- **Artefatos:** relatório P219 e CSV com resultado por componente/perfil; os três SBOMs e os clones permaneceram inalterados/limpos.
- **Verificações:** `cargo fetch --locked` concluído nos três clones; SHA-256 independente dos archives comparado aos campos dos SBOMs. Sem build, teste ou execução de candidato.
- **Limites:** verificação de hash não prova publicador, proveniência independente ou presença/conformidade de licenças/notices. Sem mudança de arquitetura, nota ou seleção; Gate A00 continua PENDENTE.
