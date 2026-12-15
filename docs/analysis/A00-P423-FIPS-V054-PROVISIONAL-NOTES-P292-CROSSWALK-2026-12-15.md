# A00 P423 — notas provisórias FIPS v0.5.4 cruzadas com P292

Data: 15/12/2026. **Leitura documental read-only; não é validação de implementação nem execução.**

## Objetivo, escopo e método

Verificar se as notas v0.5.4 publicadas na branch FIPS `master` alteram os critérios de validação P292 definidos para o pin FIPS v0.5.3. Consultei o head com `git ls-remote`, as refs de tags, a página oficial de releases e as notas no commit imutável `5bdff67513cf88362f11242eae9196562b9999ca`. O escopo é somente o texto das notas e seu estado de publicação; não revisei o código dessa versão.

## Estado do release e do pin

Em 15/12/2026, `master` aponta para `5bdff67513cf88362f11242eae9196562b9999ca`. A consulta de refs encontrou a tag `v0.5.3` e nenhuma `v0.5.4`; a página oficial ainda identifica v0.5.3 como Latest. Embora o arquivo de notas v0.5.4 traga a data 06/12/2026, ele próprio marca a publicação como **provisional** e diz que a data é definida no release. Portanto, P292 continua fixado em FIPS v0.5.3, commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`, conforme P420. Não tratei o conteúdo provisório como release publicado.

## Cruzamento com critérios FIP

| Critério P292 no pin v0.5.3 | O que as notas v0.5.4 descrevem | Efeito sobre P292 |
|---|---|---|
| **FIP-01 — ReplayWindow/Noise em ARM32:** sequência da janela com counters `0`, `2048`, `2^32 + 1`, rejeição do replay antigo e verificações autenticadas Noise/FMP, incluindo ciphertext inválido sem avanço de estado. | As notas descrevem replay de um `msg1` capturado de uma execução anterior durante silêncio curto, capaz de deslocar o endereço do peering ativo; mencionam uma mudança no tempo para novo peering após reinício real. | É um caso de replay do handshake de peering. As notas não dizem que exercitam a `ReplayWindow` de Noise em `usize` de 32 bits, os saltos/casts do P292 ou as fixtures autenticadas do critério. FIP-01 permanece aberto. |
| **FIP-02 — limiter FMP multi-peer:** burst e retries entre peers estabelecidos, perda seletiva, bucket compartilhado, refill/backoff e progresso/liveness observáveis. | Para um `msg2` forjado, as notas dizem que o nó que disca faz uma operação Diffie–Hellman em vez de duas; também declaram que o número de `msg2` forjados lidos durante um handshake continua sem limite. | Isso descreve custo de uma mensagem no handshake e um limite ainda ausente. Não demonstra saturação, concorrência ou refill do bucket de rekey FMP, nem substitui o traço hub-spoke de P292. FIP-02 permanece aberto. |
| **FIP-03 — counters, nonce e cutover no FMP do release:** limites TX/RX, retries, mudança de epoch e guards `u64::MAX` no SHA fixado. | O trecho de notas sobre handshake/replay não relata esses counters, limites de nonce ou cutover do FMP. | Sem evidência nova para esse critério. FIP-03 permanece aberto e deve continuar sendo validado no SHA v0.5.3 até haver decisão de atualizar o pin e revisão correspondente. |

## Efeito em A00 e limites

P423 não altera o pin P292, os critérios, notas, ranking ou seleção. Registra uma distinção de escopo: o replay de `msg1` mencionado nas notas não prova o comportamento da ReplayWindow Noise do FIP-01; a observação sobre custo e falta de limite de `msg2` não prova o limiter multi-peer de rekey FMP do FIP-02; e o texto consultado não cobre FIP-03. Isso é uma leitura do texto de release, não uma conclusão de que código v0.5.4 corrigiu ou deixou de corrigir qualquer implementação.

O relatório não lê o diff de implementação v0.5.4, não baixa ou executa candidato e não executa teste, build ou benchmark. Nenhuma alteração arquitetural: A00 continua pendente, P35 não foi aceito, o candidato não foi escolhido e a validação comparativa P292 continua por fazer.

## Fontes

- [Notas v0.5.4 no commit consultado](https://github.com/jmcorgan/fips/blob/5bdff67513cf88362f11242eae9196562b9999ca/docs/releases/release-notes-v0.5.4.md) — cabeçalho provisório e seções de links/handshakes/sessões.
- [Releases oficiais FIPS](https://github.com/jmcorgan/fips/releases) — v0.5.3 aparece como Latest na consulta.
- [P292 — plano comparativo](A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md) · [P420 — rechecagem de releases e pins](A00-P420-UPSTREAM-LATEST-RELEASE-PIN-RECHECK-2026-12-15.md) · [P421 — rechecagem de branches](A00-P421-UPSTREAM-BRANCH-HEAD-RECHECK-2026-12-15.md).
