# A00 P30 — revisão estática dos workflows de CI

Data: 11/12/2026.

## Escopo

Leitura selecionada de `.github/workflows` nos commits fixados pelo P25: FIPS `f4a5b4a8e61e340e6be7551608109a5c399f8353`, Freenet `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac` e rust-libp2p `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`. Foram priorizados CI, builds de distribuição, publicação e interoperabilidade. Os arquivos descrevem automações upstream; nenhum workflow, script ou build foi executado, e resultados de runs do GitHub não foram consultados.

## O que os workflows declaram

| Projeto | Toolchain e cobertura declaradas | Ações, distribuição e limites observados |
|---|---|---|
| FIPS | `rust-toolchain.toml` fixa Rust 1.94.1. CI cobre build Linux x86_64/ARM64, macOS e Windows, checagem Android e suites `nextest`; Linux instala D-Bus e `nftables`. | `ci.yml` inclui checagem de que as actions usam SHA de commit (`testing/check-action-pins.sh`); as actions amostradas e as de empacotamento/publicação estão fixadas por SHA. `crate.yml` restringe `cargo publish` a tag estável `v*` e declara ambiente `crates-io` com aprovação de mantenedor. A configuração real do ambiente e o resultado da checagem de pins não foram verificados. |
| Freenet | `rust-toolchain.toml` e jobs selecionados usam Rust 1.95.0. CI em push/PR/merge queue declara `cargo fmt`, Clippy `--locked`, `nextest`, simulação e validação NAT. Cross-compile usa Ubuntu 24.04 para Linux musl x86_64 e fixa `-march=x86-64 -mtune=generic`; builds de `freenet` e `fdev` são separados e um passo verifica que o binário `freenet` não recebeu a feature `testing`. | Workflows selecionados usam refs de actions como `@v7`, `@stable`, `@v2` e `@master`, que não fixam o conteúdo por SHA. O workflow manual `cross-compile.yml` injeta chaves de assinatura no passo que compila `freenet-release-sign`; gatilho e escopo de refs exigem revisão humana. Há ainda job Windows com `id-token: write` e assinatura Azure; comentários da própria fonte dizem que o ambiente `release` não tem regras de proteção/política de branch. Política efetiva do repositório e da identidade Azure não foi consultada. |
| rust-libp2p | CI em PR/push declara testes por crate com `--all-features`, build `--no-default-features`, checks cross-target, MSRV 1.88.0 extraída do manifest e uma matriz seletiva (`mdns tcp dns tokio`). | Várias actions usam tags móveis (`checkout@v7`, `rust-toolchain@stable/nightly/master`). O teste de interoperabilidade usa actions de `libp2p/test-plans@master` e credenciais S3; o job condiciona PRs a cabeçalho no próprio repositório ou push, deixando PRs de fork fora desse caminho. Não foi localizada entrada dedicada `noise,quic` na matriz seletiva; `--all-features` não prova a combinação mínima exata do perfil P25. |

## Pontos para revisão humana

- Confirmar a política de branch/ref e aprovação para o workflow manual Freenet que recebe as chaves Ed25519 e PQ no ambiente de uma etapa que compila código do repositório. A inspeção estática aponta uma fronteira de credenciais a revisar; não demonstra exfiltração ou exploração.
- Revisar o job de assinatura Windows/OIDC do Freenet: a fonte declara `id-token: write`, usa actions Azure por tags e comenta que o ambiente não tem proteção de branch/revisores. A configuração Azure e as regras externas não foram verificadas.
- Para rust-libp2p, fixar ou justificar referências `@master`/tags de actions externas e obter evidência de build/teste do perfil exato Noise+QUIC antes de considerar a compatibilidade comprovada.
- Em FIPS, confirmar no GitHub a aprovação/configuração do ambiente `crates-io` e consultar resultados reais dos jobs; a presença do gate nos YAML não prova que ele passou.

## Limites e estado do gate

Esta é uma leitura parcial de configuração, sem auditoria completa de permissões, dependências de actions, scripts chamados, logs, resultados, proveniência de artefatos ou configuração dos serviços externos. Os comandos registrados são intenção do workflow, não evidência de que foram executados ou passaram. Não houve nota, adoção, alteração de arquitetura, build ou teste; gate A00 permanece PENDENTE.
