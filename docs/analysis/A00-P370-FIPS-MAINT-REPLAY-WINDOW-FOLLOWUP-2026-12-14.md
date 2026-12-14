# A00 P370 — follow-up da replay window no FIPS `maint`

Data: 14/12/2026. Leitura estática da branch remota FIPS `maint` no SHA `968dc97b8db3041aaba8d63eb764fe5c4941882a`; nenhum código upstream foi executado.

## Objetivo, escopo e aceite

Verificar se mudanças recentes na branch `maint` alteram a evidência de replay ARM32 de P296/P369.

Aceite: revalidar os refs públicos release/master/maint; identificar o escopo exato da correção `a3615284`; confirmar por leitura da implementação e dos testes se o alias acima de `2^32` foi fechado.

**Escopo:** refs públicos do repositório FIPS e `src/noise/replay.rs`, `src/noise/mod.rs`, `src/noise/tests.rs`, `src/noise/session.rs` e `src/node/decrypt_worker.rs` no branch fixado. **Riscos:** tratar branch de manutenção como release, ou confundir uma guarda contra panic com a correção do narrowing. **Interfaces afetadas:** somente documentação A00; sem mudança upstream, requisito, nota, seleção ou arquitetura.

## Refs consultados

| Ref remoto | SHA observado | Alcance |
|---|---|---|
| Tag `v0.5.3` | `f4a5b4a8e61e340e6be7551608109a5c399f8353` | Pin de release usado em P292/P296/P369. |
| Branch `master` | `b3f89101f18eb8beeb3b25706df83231d5b9df72` | Branch de desenvolvimento já tratado em P360/P368. |
| Branch `maint` | `968dc97b8db3041aaba8d63eb764fe5c4941882a` | Branch móvel de manutenção; inclui `a3615284`. |

A consulta pública de tags versionadas encontrou `v0.5.3` como a tag de versão mais alta observada; não apareceu tag `v0.5.4` ou `v0.6.0`. Isso não transforma `maint` em release nem altera o pin de auditoria.

## O que mudou em `maint`

O commit `a3615284f8be3f168ee8f4002dcad1d648c0df22` (“Guard the Noise replay window and explicit-counter decrypts”, 01/12/2026) acrescentou duas proteções distintas:

1. `ReplayWindow::accept`, quando recebe diretamente um counter menor ou igual ao maior, agora retorna se a distância convertida para `usize` está fora da janela. Isso evita indexar o bitmap fora dos limites em uma chamada direta a `accept` que não tenha sido precedida por `check`.
2. `decrypt_with_counter` e sua variante com AAD recusam ciphertext maior que `MAX_MESSAGE_SIZE` antes de autenticar.

Os testes desse commit cobrem o `accept` antigo fora da janela em distâncias comuns e o limite de tamanho do ciphertext. São mudanças e casos de teste úteis para o branch `maint`, mas não testam a truncagem ARM32 acima de `2^32`.

## Estado do alias ARM32 no head atual de `maint`

No SHA `968dc97`, `ReplayWindow::check` ainda calcula `diff` em `u64` e converte para `usize` antes da comparação com `REPLAY_WINDOW_SIZE`. O ramo de avanço de `accept` ainda faz o mesmo com `shift`; a nova guarda no ramo antigo também compara `diff as usize`, portanto sofre a mesma truncagem. `REPLAY_WINDOW_SIZE` permanece 2048. A busca nos arquivos dirigidos de teste/worker não encontrou um caso com `2^32`, `4294967297` ou `usize::BITS`.

A sequência qualificada em P369 continua aplicável ao código de `maint`: autenticar e aceitar counters 0 e 2048; autenticar e aceitar `2^32 + 1`; então reapresentar o frame autenticado de counter 0. O counter 2048 faz a bitmap ser limpa; o salto seguinte ainda é maior que 2048 depois do cast ARM32; na checagem do frame antigo, `2^32 + 1` vira 1, e a guarda nova de `accept` também vê distância 1. O source mantém os caminhos Noise/FMP sujeitos à janela comum. Isso permanece dedução estática, não reprodução.

## Resultado e próximo critério

P370 adiciona `maint` ao quadro comparativo: o branch contém correções contra panic de `accept` fora da janela e contra ciphertext excessivo, mas a revisão estática não encontra correção do narrowing nem regressão específica ARM32. P296/P369 continuam válidos quanto à existência condicional do alias; P369 fornece a sequência adequada ao tamanho 2048 e ao narrowing em ambos os ramos de `accept`.

Para encerrar esse ponto de A00, ainda é preciso obter correção upstream acompanhada de teste direcionado, ou executar a fixture Noise/FMP autenticada em runtime de 32 bits antes e depois do fix, incluindo controle 64-bit e falha AEAD sem avanço da janela. Cross-compilation e Clippy não bastam. Nenhum teste, build, emulador ou candidato foi executado nesta análise. Gate A00 e P35 permanecem pendentes; notas N/D e sem seleção.

## Referências

- [Head remoto `maint`](https://github.com/jmcorgan/fips/tree/968dc97b8db3041aaba8d63eb764fe5c4941882a).
- [Commit `a3615284` e seu diff](https://github.com/jmcorgan/fips/commit/a3615284f8be3f168ee8f4002dcad1d648c0df22).
- [ReplayWindow em `maint`](https://github.com/jmcorgan/fips/blob/968dc97b8db3041aaba8d63eb764fe5c4941882a/src/noise/replay.rs) · [testes Noise](https://github.com/jmcorgan/fips/blob/968dc97b8db3041aaba8d63eb764fe5c4941882a/src/noise/tests.rs) · [worker FMP](https://github.com/jmcorgan/fips/blob/968dc97b8db3041aaba8d63eb764fe5c4941882a/src/node/decrypt_worker.rs).
- [P369 — fixture ARM32 qualificada para o release](A00-P369-FIPS-V053-ARM32-REPLAY-FIXTURE-QUALIFICATION-2026-12-14.md) · [P360 — rebaseline anterior](A00-P360-UPSTREAM-REFERENCE-REBASELINE-2026-12-14.md).
