# A00 P469 — condições de backend de `curve25519-dalek`

**Análise estática de RUSTSEC-2026-0620.** A presença nos SBOMs P217/P218 requer qualificação por versão, compilação e CPU. Nenhuma execução dos candidatos ocorreu.

O [RustSec](https://rustsec.org/advisories/RUSTSEC-2026-0620.html) descreve resultados aritméticos incorretos no backend AVX-512 para pontos Edwards/Ristretto fornecidos externamente. O advisory distingue os backends serial e AVX2 e informa correção a partir de `5.1.0`. A multiplicação x-only usada por x25519-dalek não é afetada segundo o aviso.

| Perfil | Condição observada | Interpretação |
| --- | --- | --- |
| Freenet, `4.1.3` | O [backend](https://docs.rs/crate/curve25519-dalek/4.1.3/source/src/backend/mod.rs) inclui AVX-512 sob `cfg(nightly)` e detecção de CPU. O pin Freenet declara Rust estável `1.95.0`. | Com essa toolchain e sem alteração do cfg, o ramo AVX-512 observado não é compilado. O checkout também contém uma dependência dev 5.x; o perfil P217 consultado usa 4.1.3. |
| rust-libp2p, `5.0.0` | O [build.rs](https://docs.rs/crate/curve25519-dalek/5.0.0/source/build.rs) seleciona AVX-512 quando o alvo e as features `avx512ifma` e `avx512vl` permitem, ou por override explícito. O [backend](https://docs.rs/crate/curve25519-dalek/5.0.0/source/src/backend.rs) verifica a CPU em execução. | O alvo genérico precisa ser distinguido de builds com flags específicas ou `target-cpu=native`. O plano P449 propõe Rust `1.93.1`; a compilação desse perfil permanece pendente. |

O `rustc 1.95.0 --print cfg --target x86_64-unknown-linux-gnu` local listou `fxsr`, `sse` e `sse2`. Essa consulta não executa o candidato e não comprova as flags de uma futura rodada. A busca nos manifests, workflows e scripts examinados dos dois pins não encontrou override explícito de backend AVX-512. O ambiente externo ainda pode fornecer flags.

## Caminhos e limites

- Em [Freenet](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/transport/quic/identity.rs#L140-L210), a validação de identidade usa pontos Edwards, inclusive teste de subgrupo. A [implementação 4.1.3](https://docs.rs/crate/curve25519-dalek/4.1.3/source/src/edwards.rs) encaminha a multiplicação ao backend. O caminho requer análise do backend efetivo e dos pontos de entrada.
- Em [rust-libp2p](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/identity/src/ed25519.rs#L140-L147), a verificação Ed25519 chama `ed25519-dalek`; a [versão 3.0.0](https://docs.rs/crate/ed25519-dalek/3.0.0/source/src/verifying.rs) usa multiplicação dupla na verificação. O aviso descreve uma possível rejeição de assinatura válida sob chave escolhida pelo atacante. Não há demonstração de aceitação de assinatura inválida neste perfil.

Os archives das três versões foram comparados aos hashes P217/P218. Os arquivos de seleção de backend e verificação lidos coincidem com seus membros nos archives. Para P35, registrar versão do compilador, cfg/flags efetivos, capacidades da CPU e backend selecionado; verificar vetores de referência nos alvos suportados. Avaliar atualização de dependência e compatibilidade em rodada autorizada. A00 continua pendente, sem nota ou seleção.
