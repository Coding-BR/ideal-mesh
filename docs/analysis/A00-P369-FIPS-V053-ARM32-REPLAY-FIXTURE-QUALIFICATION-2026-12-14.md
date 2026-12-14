# A00 P369 — qualificação de fixtures para replay FIPS ARM32

Data: 14/12/2026. Leitura estática do FIPS v0.5.3 no SHA `f4a5b4a8e61e340e6be7551608109a5c399f8353`. Nenhum código upstream, build, teste, emulador ou candidato foi executado.

## Objetivo, escopo e aceite

Refinar a evidência P296 para o tamanho real da janela do pin e verificar se as fixtures autenticadas pedidas por P292-FIP-01 são construíveis com APIs e seams já existentes nos testes do release.

Aceite desta análise:

1. Confirmar a constante `REPLAY_WINDOW_SIZE` no SHA exato e corrigir a referência errada no P296.
2. Descrever fixtures Noise e FMP que exercitem os caminhos de produção relevantes sem alterar o pin.
3. Distinguir o desenho estático do resultado que ainda depende de runtime ARM32.

**Escopo:** `src/noise/{mod.rs,replay.rs,session.rs,tests.rs}`, `src/proto/fmp/wire.rs` e `src/node/decrypt_worker.rs` no release v0.5.3. **Riscos:** converter um desenho de teste em alegação de resultado ARM32, ou confundir um construtor de sessão de teste com handshake de produção. **Interfaces afetadas:** somente documentação Ideal Mesh; nenhum código, API, dependência, nota, seleção ou arquitetura foi alterado.

## Correção da sequência P296

O pin define `REPLAY_WINDOW_SIZE = 2048` em `src/noise/mod.rs`, não 8192. A fixture precisa de quatro envios válidos: counters 0 e 2048; depois `2^32 + 1`; por fim a cópia antiga de counter 0. O passo intermediário importa porque `accept` também converte `shift` para `usize` antes do limite: partindo diretamente de 0, o salto `2^32 + 1` viraria 1 em ARM32 e não limparia a bitmap. Após aceitar 2048, o salto até `2^32 + 1` é `2^32 - 2047`, que continua acima da janela mesmo em `usize` de 32 bits e limpa o bitmap. Na checagem ARM32, a diferença até o antigo counter 0 é `2^32 + 1`, que vira 1; o bit 1 recém-limpo está livre. Em `usize` de 64 bits, a diferença permanece maior que a janela e a checagem rejeita. Essa é uma dedução do código; nenhum alvo executou o cenário.

A reaceitação requer AEAD válido no counter original. Depois que o primeiro replay for autenticado e aceito, a bitmap marca o bit 1; a repetição subsequente passa a ser rejeitada por esse bit. Assim, o caso proposto mede uma reaceitação após o salto, não aceitação ilimitada da mesma cópia.

## Fixture Noise disponível no pin

`noise/tests.rs` já demonstra handshake e proteção de replay normal. Para isolar a transição da sessão sem repetir bilhões de envios, uma fixture de teste pode criar um `CipherState` com chave fixa, ajustar seu campo de counter de teste antes de `encrypt`, e gerar ciphertexts válidos para counters 0, 2048 e `2^32 + 1`. `NoiseSession::from_handshake` é visível à árvore de testes `noise`; com um `recv_cipher` construído da mesma chave, permite chamar o método de produção `decrypt_with_replay_check` nessa ordem e então reapresentar a cópia autenticada de counter 0. O construtor começa no estado pós-handshake: não comprova o handshake nem o fluxo de rede completo.

O teste também deve enviar uma tag inválida para um counter alto antes da cópia válida e verificar que falha de AEAD não avança a janela. Uma vez corrigido o narrowing, o resultado esperado do caso de replay deve ser rejeição tanto em 32 quanto em 64 bits.

## Fixture FMP disponível no pin

O teste `worker_preserves_fmp_flags_through_fallback` em `decrypt_worker.rs` já sela payloads com `ring::LessSafeKey` em um counter explícito e chama `handle_job` com um estado de sessão do worker. `build_established_header(receiver_idx, counter, flags, payload_len)` grava o counter nos bytes 8–15, e o cabeçalho inteiro serve de AAD. Um helper pode gerar e autenticar os frames de counter 0, 2048 e `2^32 + 1`, derivar `fmp_counter`/`fmp_header` do header parseado e enviar os jobs em série ao mesmo estado `OwnedSessionState`. Reenviar o pacote original testa a replay window FMP no caminho de produção do worker.

O helper existente de flags deixa o header zerado embora o `DecryptJob` receba counter separado; para esta regressão, a fixture deve construir o header real com `build_established_header` e manter counter, AAD, pacote e campos do job consistentes. Após a falha de autenticação de um counter alto, confirmar que o estado da janela não avançou. O worker pode descartar replay sem evento; o teste precisa observar o estado/evento correspondente sem interpretar ausência de fallback isoladamente como aprovação.

## Condições para fechar P292-FIP-01

- Rodar os casos da janela e das fixtures em processo com `usize::BITS == 32`; cross-compilation e Clippy armv7 não bastam.
- Preservar um controle em `usize::BITS == 64`, onde o counter antigo deve ser rejeitado.
- Confirmar que ciphertext/tag inválido não chama `accept` nos dois caminhos.
- Registrar SHA do candidato, alvo/runtime real, versão do compilador, resultado por caso e eventual correção upstream; repetir após a correção.
- Manter separado o teste unitário de `ReplayWindow` da fixture autenticada de `NoiseSession`/worker FMP.

P369 corrige apenas o número da janela em P296 e torna o plano de fixture mais reproduzível. Não fecha P292-FIP-01, não mede alcance por peer honesto, não demonstra exploração remota, não altera notas ou escolhe candidato. Gate A00 e bancada P35 continuam pendentes. Nenhum teste, build, emulação ou código candidato foi executado.

## Referências

- [P296 — caminho de produção e sequência original](A00-P296-FIPS-V053-ARM32-REPLAY-PRODUCTION-PATH-2026-12-14.md).
- [P292 — plano de validação comparativa](A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md).
- [ReplayWindow no pin](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/replay.rs#L31-L84) · [constante](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/mod.rs#L87-L93) · [sessão Noise](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/session.rs#L43-L160) · [wire header FMP](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/proto/fmp/wire.rs#L332-L393) · [worker e teste FMP](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/decrypt_worker.rs#L385-L461).
