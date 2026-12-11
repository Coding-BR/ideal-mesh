# A00 P41 — primitives do Noise no perfil P25

Data: 11/12/2026.

## Objetivo, escopo e aceite

Objetivo: aprofundar P40 no caminho Noise do perfil P25, confirmando a compatibilidade entre o padrão escolhido e o resolver, a origem declarada do RNG e os limites de limpeza dos segredos X25519.

Escopo: leitura estática do checkout `libp2p/rust-libp2p` no commit `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`, perfil `--no-default-features --features noise,quic`, alvo `x86_64-unknown-linux-gnu`, e fontes locais fixadas por `Cargo.lock`: `snow 0.10.0`, `rand 0.10.3` e `x25519-dalek 3.0.0`. Nenhum código, build, teste, handshake ou binário do candidato foi executado.

Aceite: ligar o padrão Noise configurado às escolhas suportadas pelo resolver, reconstruir a cadeia declarada de seed e identificar qualquer limpeza de segredo que não esteja explícita no caminho revisado, sem alegar prova de runtime ou vulnerabilidade.

## Caminho de primitives

| Fronteira | Evidência estática | Resultado e limite |
|---|---|---|
| Padrão Noise | `transports/noise/src/protocol.rs:36-39` define `Noise_XX_25519_ChaChaPoly_SHA256`. O resolver nativo encaminha hash/cipher a `snow::resolvers::RingResolver` (`protocol.rs:183-207`). | `snow 0.10.0/src/resolvers/ring.rs:30-41` retorna implementações para SHA256 e ChaChaPoly; os wrappers usam `ring::digest::SHA256` e `ring::aead::CHACHA20_POLY1305` (`ring.rs:146-206,224-252`). A combinação configurada é suportada no código-fonte. Isto não é execução de handshake nem auditoria das primitivas internas de Ring. |
| RNG do Noise | `protocol.rs:171-173,212-218` instancia `rand::make_rng::<rand::rngs::StdRng>()` e adapta a saída à trait `snow::Random`; portanto não usa o `RingResolver` RNG neste resolver customizado. O manifest do workspace usa `rand = "0.10"` com features padrão; o lock fixa `rand 0.10.3`. | `rand 0.10.3/src/lib.rs:103-111` cria `StdRng` a partir de `rng()` quando `thread_rng` está ativo; `rngs/thread.rs:88,162` documenta seed via `SysRng` e reseed após cada 64 KiB. `rngs/std.rs:14,20-24,104` identifica ChaCha12 e classifica `StdRng` como CSPRNG (`TryCryptoRng`). Isso confirma a cadeia pretendida no código e na documentação da dependência, não a qualidade da fonte de entropia de um host em execução. |
| DH Curve25519 | `protocol.rs:175-180,236-278` implementa a trait DH com `x25519-dalek::x25519`; a chave secreta do wrapper tem `Drop` que chama `zeroize` (`protocol.rs:128-134`). `set` e `generate` limpam o array local `secret`. | A dependência P25 é `x25519-dalek 3.0.0`, cujo manifest ativa `zeroize` por padrão. No caminho `dh`, porém, `ss = x25519(...)` retorna um `[u8; 32]` e é copiado para o buffer do Snow sem limpeza explícita de `ss` antes do retorno (`protocol.rs:270-278`). O helper cru `x25519-dalek/src/x25519.rs:390-391` também recebe/retorna arrays; a limpeza de `SharedSecret` tipado não demonstra limpeza deste array cru. |

## Risco e classificação

P41 confirma que o padrão selecionado corresponde aos casos SHA256/ChaChaPoly cobertos pelo `RingResolver`, e que o RNG parte do mecanismo `make_rng` de `rand 0.10.3`, com `StdRng` classificado pela própria dependência como CSPRNG. Não apareceu incompatibilidade estática entre padrão e resolver.

Ponto para revisão especializada: o valor intermediário `ss` do DH é material secreto e o caminho inspecionado não o zera explicitamente depois de copiá-lo. Isso indica uma lacuna de limpeza explícita no código-fonte analisado; não demonstra que os bytes permaneçam recuperáveis, nem constitui vulnerabilidade confirmada. A auditoria não examinou código de máquina, comportamento do otimizador, buffers internos do Snow nem o restante da implementação Curve25519.

## Escopo, interfaces e decisão

- Objetivo limitado a primitives, seed do RNG e tratamento local do valor DH no Noise do perfil P25.
- Nenhum código, manifest, API, interface ou configuração do Ideal Mesh foi alterado. Sem mudança arquitetural; ADRs, snapshots e atlas permanecem inalterados.
- Não executados: build, teste, handshake, fuzzing, análise de binário ou medição de memória.
- A compatibilidade fonte a fonte não fecha a revisão FFI/`unsafe` transitiva de Ring, a revisão independente do RNG, o ponto de limpeza do segredo nem os testes negativos exigidos pelo gate.

Nenhuma nota, veto, decisão de dependência ou adoção decorre desta rodada. A matriz permanece N/D e o gate A00 permanece PENDENTE.
