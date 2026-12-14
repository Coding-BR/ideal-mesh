# Registro de mudança — árvore exata de features rust-libp2p (P356)

- **Data:** 14/12/2026.
- **Objetivo:** reproduzir a ativação de features Rustls no harness interop e no perfil mínimo P25 do mesmo SHA candidato.
- **Fonte:** checkout temporário limpo de `v0.57.1`, SHA `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`.
- **Ambiente:** Cargo/rustc 1.100.1, host Windows x86_64, target `x86_64-unknown-linux-gnu`; comandos `cargo tree -e features -i rustls@0.23.45 --locked --offline` com seleção de pacote/perfil no relatório.
- **Resultado:** harness amplo ativa Rustls `aws-lc-rs` e `ring`; Ring vem tanto de DTLS/WebRTC quanto de `futures-rustls`/WebSocket, e AWS-LC vem de `libp2p-tls` e `reqwest`/`hyper-rustls`. O perfil `noise,quic` ativa `aws-lc-rs`, mas não `rustls/ring`.
- **Interfaces e arquivos afetados:** relatório P356, ficha rust-libp2p, inventário de candidatos, Etapa 00, README e CHANGELOG; documentação A00 somente.
- **Verificação:** ambos os `cargo tree` offline/locked terminaram com exit code 0. Nenhum build, teste, script de build, runtime ou interop foi executado.
- **Limites:** target Linux selecionado em host Windows; não satisfaz P35 nem é execução Linux nativa. Não seleciona provider nem valida correção do panic upstream.
- **Arquitetura:** sem alteração de código, dependências, snapshot ou ADR. P292-LIB-03, P35 e Gate A00 permanecem pendentes.
