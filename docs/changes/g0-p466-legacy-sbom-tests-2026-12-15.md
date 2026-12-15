# G0 P466 — testes do gerador SBOM existente

- **Objetivo** — cobrir o parser, a construção do grafo e a serialização do gerador de raiz única usado na CI.
- **Escopo** — testes Rust sintéticos do comando `sbom cargo` atual. O coletor proposto em P325 permanece pendente.
- **Riscos** — dados sintéticos não comprovam cobertura de perfis upstream ou conformidade integral com o schema CycloneDX.
- **Interfaces** — nenhuma alteração de CLI ou formato. Separação interna da leitura e do parser de Cargo.lock para testar entradas inválidas.
- **Aceite** — testar grafos válidos e inválidos, colisões de identidade, lockfiles e referências/hashes da saída. Executar testes do workspace e CI.
- **Arquitetura** — sem mudança de arquitetura ou dependências. A00 e P35 permanecem pendentes.
- **Reversão** — reverter os testes e a extração interna do parser.

## Verificação

`cargo fmt --all -- --check` passou no host. `cargo test --workspace --locked --offline` passou em Linux com Rust 1.100.1, incluindo os quatro testes novos do gerador. Os ensaios Linux ignorados nessa rodada continuam sujeitos à CI. Nenhum candidato foi executado.
