# Registro de mudança — árvores de features em Linux container (P357)

- **Data:** 14/12/2026.
- **Objetivo:** repetir a seleção Rustls dos perfis P356 com Cargo Linux host=target Linux.
- **Fonte:** tag rust-libp2p v0.57.1, SHA `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`; checkout e cache Cargo montados somente leitura.
- **Ambiente:** imagem `rust:1.100.1-slim` por digest `sha256:391b75c3f92c9be38199a8c5b93a4e05394f1b33e288aac99f327706f918a578`; Cargo/rustc 1.100.1; container Docker Desktop Linux, `--network none`, usuário 1000, root filesystem somente leitura, capabilities removidas, sem privilégios adicionais, limites de memória/CPU/processos e tmpfs restrito.
- **Resultado:** os dois `cargo tree -e features -i rustls@0.23.45 --locked --offline` terminaram com exit code 0 e reproduziram P356: o harness amplo ativa AWS-LC e Ring; P25 ativa AWS-LC sem `rustls/ring`.
- **Interfaces e arquivos afetados:** relatório P357, ficha rust-libp2p, inventário de candidatos, Etapa 00, README e CHANGELOG; documentação A00 somente.
- **Verificação:** leitura de manifests/lock/metadata Cargo. Nenhum build, teste, build script, interop ou runtime do candidato foi executado.
- **Limites:** container sem rede é evidência de isolamento para esta coleta, não valida egress efetivo do host nem aceita P35 para suites/builds. Sem decisão de provider; P292-LIB-03 e Gate A00 permanecem pendentes.
- **Arquitetura:** sem alteração de código, dependências, snapshot ou ADR.
