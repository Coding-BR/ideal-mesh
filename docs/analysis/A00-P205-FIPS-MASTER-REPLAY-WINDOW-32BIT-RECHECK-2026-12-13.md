# A00 P205 — rechecagem da janela anti-replay 32-bit no FIPS `master`

Data: 13/12/2026.

## Objetivo, escopo e aceite

Objetivo: revalidar no branch atual o narrowing condicional descrito em P82–P84 e verificar se os caminhos/rekey atuais limitam counters recebidos antes da `ReplayWindow`.

Escopo: FIPS `master` no commit `f89d36765d0e2acf028aea2e5a82481036c13052`, incluindo `fips-core/src/noise/replay.rs`, os headers FMP/FSP, a máquina comum de rekey, os adaptadores de sessão e o decrypt worker FMP. Conferi também as declarações atuais de target Android armv7 e OpenWrt ARM. Leitura estática; nenhum arquivo upstream foi alterado.

Aceite: comparar aritmética de `u64` com `usize` em 32-bit, seguir counters recebidos até o check e a aceitação após AEAD, separar limites de envio e recepção, e limitar a conclusão ao efeito de replay demonstrado no código.

## Evidências

| Área | Evidência | Conclusão limitada |
|---|---|---|
| Aritmética da janela | O tamanho atual é 8192. `check` rejeita `u64::MAX`, mas calcula `diff` em `u64`, converte para `usize` e só então compara/indexa. `accept` repete a conversão de `shift` e `diff`. [Tamanho da janela](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips-core/src/noise/cipher.rs#L74-L80) · [Check e accept](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips-core/src/noise/replay.rs#L25-L84) | Em `usize` de 32 bits, diferenças maiores que `u32::MAX` podem truncar antes do teste de idade. A guarda especial para `u64::MAX` não cobre outros valores altos. |
| Counters recebidos | FMP e FSP decodificam o campo de oito bytes diretamente para `u64`, sem teto inferior ao domínio do tipo. [Header FMP](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips-core/src/proto/fmp/wire.rs#L306-L359) · [Header FSP](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips-core/src/proto/fsp/wire.rs#L159-L215) | O header preserva counters acima de `2^32`; não encontrei cap de receive no parser revisado. |
| Caminho comum FMP/FSP | Os dois perfis usam `NoiseKeys` sobre `NoiseSession`; `fresh(counter)` chama `check_replay`. `Epoch::trial` consulta `fresh` e abre o frame; a máquina marca o counter depois de receber prova de autenticação. [Keys e replay](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips-core/src/proto/rekey/keys.rs#L81-L105) · [Trial da época](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips-core/src/proto/rekey/epoch.rs#L177-L189) · [Mark após autenticação](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips-core/src/proto/rekey/machine.rs#L1955-L1967) · [Perfis FMP/FSP](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips-core/src/proto/fmp/rekey/ik.rs#L57-L59) · [FSP](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips-core/src/proto/fsp/rekey/xk.rs#L41-L44) | O mesmo `ReplayWindow` é usado nos dois tipos de sessão. O decrypt worker FMP também chama diretamente `check`, abre com nonce derivado dos oito bytes do counter e chama `accept` depois de AEAD bem-sucedida. [Worker FMP](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/node/decrypt_worker.rs#L485-L518) |
| Limite e rekey | A configuração padrão tem gatilho de mensagens `1 << 16`, `soft = 1 << 62` e `hard = u64::MAX - (1 << 20) + 1`. A máquina compara `session.sent()` a `hard` para teardown e `seal` verifica o counter local antes de enviar. [Defaults e sentido dos limites](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips-core/src/proto/rekey/params.rs#L92-L151) · [Teardown por envio](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips-core/src/proto/rekey/machine.rs#L2348-L2353) · [Guarda em `seal`](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips-core/src/proto/rekey/machine.rs#L2839-L2855) | O cap é do counter **enviado**. O trigger de mensagens inicia rekey, mas não limita o counter **recebido** nem impede um frame alto no epoch atual. |
| Targets 32-bit declarados | CI declara `armv7-linux-androideabi` e roda `cargo ndk ... clippy --lib`; o script OpenWrt aceita `arm` como Cortex-A7 e seleciona `arm-unknown-linux-musleabihf`. [CI Android armv7](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/.github/workflows/ci.yml#L386-L425) · [Target OpenWrt ARM](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/packaging/openwrt-ipk/build-ipk.sh#L8-L65) | ARM32 continua declarado no desenvolvimento. Esta revisão não consultou resultado de job, build ou pacote. |

## Cenário estático e resultado

**O narrowing de P82 permanece no `master` para FMP e FSP em targets 32-bit.** Com janela de 8192, uma sequência autenticada pode marcar o counter `0`, avançar a janela até `8192` (expirando `0`) e depois aceitar um counter `2^32 + 1`, que limpa a bitmap. Ao testar novamente o frame antigo de counter `0`, `diff = 2^32 + 1`; em 32-bit, `diff as usize == 1`. Como o bit 1 está livre, `check` pode aceitá-lo e `accept` marca essa posição. Em 64-bit, a comparação conserva a diferença completa e o frame é recusado como antigo.

Isso permite que a proteção anti-replay admita novamente um frame antigo que já passou por AEAD, uma vez naquela posição da bitmap. Requer um frame anterior válido e um peer que tenha a chave de envio da sessão para produzir um frame autenticado com counter alto; não demonstra falsificação por atacante sem chave. Efeito posterior no processamento da mensagem depende do payload e não foi verificado.

O rekey atual não fecha essa condição: seus limites `soft`/`hard` observam contadores enviados, enquanto `fresh` aplica apenas a janela ao counter recebido. A guarda de `u64::MAX` impede esse valor específico, mas não `2^32 + 1`. A aceitação é condicional à execução 32-bit e ao mesmo epoch; o CI e os scripts declaram esses targets, mas não confirmei um build ou resultado de CI. Os testes-fonte foram lidos, não executados; não rodei build, pacote, tráfego ou experimento.

Para a implementação, comparar `diff` e `shift` com `REPLAY_WINDOW_SIZE as u64` antes de qualquer cast e converter somente depois dessa prova. P82–P84 permanecem pertinentes para o release; P205 confirma o risco estático no branch de desenvolvimento. Nenhuma nota foi alterada e o Gate A00 continua pendente.

## Limites e decisão

- Revisão estática do SHA fixado; nenhuma alteração upstream.
- Sem build ARM32, teste, vetor, tráfego ou confirmação de job CI.
- O resultado é uma quebra condicional da deduplicação anti-replay para frames autenticados, não bypass de AEAD ou comprometimento de chave demonstrado.
- Sem mudança de arquitetura: snapshots e ADRs mantidos; critérios N/D e adoção pendente.
