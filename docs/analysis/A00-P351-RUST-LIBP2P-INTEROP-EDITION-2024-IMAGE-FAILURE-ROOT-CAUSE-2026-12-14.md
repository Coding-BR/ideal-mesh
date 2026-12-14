# A00 P351 — causa das falhas de imagem no interop rust-libp2p

Data: 14/12/2026. **Revisão read-only dos logs P350 e das fontes fixadas no commit candidato; nenhum build, teste, imagem Docker ou script foi executado nesta análise.**

## Escopo

Detalhar por que os dois jobs de transporte do run 38812671667 pararam em `cargo chef prepare`, relacionando cada erro ao Dockerfile e aos requisitos de toolchain do commit `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`.

## Evidência por job

| Job | Configuração fixada | Erro registrado | Diagnóstico |
| --- | --- | --- | --- |
| Chromium, 116689512311 | `Dockerfile.chromium` parte de `rust:1.88`, mas baixa o binário `cargo-chef` v0.1.62. | O passo `RUN cargo chef prepare --recipe-path recipe.json` falha: o parser informa `unknown variant 2024`, aceitando apenas 2015, 2018 e 2021. | O parser usado pelo `cargo chef prepare` não reconhece Edition 2024. O log não atribui essa falha à versão Rust 1.88 declarada no estágio. |
| Native, 116689512614 | `Dockerfile.native` parte de `lukemathwalker/cargo-chef:0.1.68-rust-bullseye`. | O mesmo passo falha ao ler `core/Cargo.toml`; Cargo 1.84.0 diz que `edition2024` ainda não está estabilizado. | O Cargo fornecido pela imagem nativa é anterior ao requisito do workspace, que declara `rust-version = "1.88.0"` e `edition = "2024"`. |

No Chromium, `cargo chef prepare` chega a ler o workspace e para no valor `edition = "2024"`. No native, o Cargo 1.84.0 rejeita o requisito antes de produzir a receita. São duas incompatibilidades diferentes na mesma etapa de preparação. Em ambos os jobs, o respectivo passo de teste foi `skipped`; nenhum caso de transporte foi executado.

## Próxima tentativa upstream

Para reabrir os jobs de transporte, a alteração upstream precisa satisfazer as duas condições: (1) usar um Cargo compatível com o mínimo Rust 1.88 do workspace; (2) usar uma versão do `cargo-chef` cujo parser aceite manifests Edition 2024. As versões/digests da imagem e da ferramenta devem ser fixadas. Depois, reconstruir as imagens e repetir os jobs, guardando a matriz efetivamente gerada e o resultado por par. P351 não altera o candidato nem demonstra que uma futura tentativa passará.

O pin de `libp2p/test-plans` continua recuperado em P350; a falha de preparação ainda deixa P292-LIB-03 sem evidência de interop. QUIC v1 no gerador permanece standalone e não deve ser relatado como Noise sobre QUIC.

## Fontes

- [Workflow run 38812671667 — job Chromium](https://github.com/libp2p/rust-libp2p/actions/runs/38812671667/job/116689512311) · [job native](https://github.com/libp2p/rust-libp2p/actions/runs/38812671667/job/116689512614)
- [Dockerfile Chromium no commit candidato](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/interop-tests/Dockerfile.chromium) · [Dockerfile native](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/interop-tests/Dockerfile.native)
- [Workspace Cargo.toml](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/Cargo.toml) · [core/Cargo.toml](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/core/Cargo.toml)
- [P350 — pin do plano de interop e matriz esperada](A00-P350-RUST-LIBP2P-INTEROP-ACTION-PIN-RECONCILIATION-2026-12-14.md)

## Limites e estado

Análise estática dos logs e arquivos pinados. Nenhum teste ou build foi executado localmente; os testes upstream foram pulados por falha ao preparar as imagens. Sem mudança de arquitetura, dependência ou código próprio. P292-LIB-03, P35 e Gate A00 continuam pendentes.

Uma revisão de run posterior no upstream `master` encontrou imagens Edition 2024 compatíveis, mas novos resultados de interop pendentes; ver [P352](A00-P352-RUST-LIBP2P-POST-CANDIDATE-INTEROP-RESULTS-2026-12-14.md). Esse run não usa o SHA candidato P292/P350.
