# A00 P297 — counter FMP e rekey no FIPS v0.5.3

Data: 14/12/2026. **Leitura estática do pin f4a5b4a8e61e340e6be7551608109a5c399f8353; nenhum código upstream foi executado nem alterado.** Esta análise verifica limites no source e caminho de envio, não mede disponibilidade nem frequência em deployment.

## Objetivo e recorte

Completar a evidência estática do P292-FIP-03 para o contador FMP do release e distinguir gatilho de rekey de limite efetivo do counter. P83 analisou especificamente o epoch FSP no mesmo release; P268/P250/P251 analisaram a máquina e o envio FMP no master. Aqui o rastreamento fica no pin v0.5.3 e foca o snapshot de rekey FMP, envio normal, abandono de tentativas e incremento do nonce.

## O que dispara rekey

O snapshot FMP obtém o contador atual de envio da sessão Noise local. O core inicia rekey quando a idade com jitter vence ou quando esse contador local alcança after_messages, desde que não haja rekey em andamento, período de dampening ou sessão pendente. O default é rekey habilitado, 120 segundos e 65.536 mensagens. Esse predicado inicia uma negociação; não limita counters enviados nem testa o maior counter recebido. [Snapshot FMP](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/rekey.rs#L2786-L2836) · [Predicado do core](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/proto/fmp/core.rs#L3380-L3484) · [Defaults](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/config/node.rs#L1073-L1110).

## Envio na sessão atual

O caminho padrão de mensagens do link obtém o peer e sua sessão Noise atual e prossegue à reserva do counter e cifra. No trecho examinado, não há gate por rekey_in_progress; os métodos que reservam/cifram o counter não trocam de sessão por causa de uma tentativa pendente. O fast path Unix/UDP reserva com take_send_counter; o inline lê o counter corrente e encrypt_with_aad incrementa o nonce. [Envio FMP do Node](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/mod.rs#L3628-L3700) · [Reserva e envio ao worker](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/mod.rs#L3710-L3775) · [Caminho inline](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/mod.rs#L3779-L3831) · [Reserva do counter](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/session.rs#L167-L181).

O nonce de envio só recusa quando já vale u64::MAX. Logo, a implementação de cifra não introduz teto próximo de 2^32; há counters válidos acima desse valor enquanto a mesma sessão continua ativa. A guarda máxima é um limite criptográfico muito posterior, não proteção para a distância usada pela replay window ARM32. [Incremento e overflow do nonce](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/mod.rs#L1898-L1914).

## Tentativas sem cutover

No default, a política de msg1 permite cinco retransmissões, com intervalo inicial de 1 s e fator de backoff 2, conforme P279. Ao esgotar essa contagem, o core emite AbandonRekey; o handler chama abandon_rekey. Esse método limpa handshake, índices e estado pendente e desmarca rekey_in_progress; não substitui nem zera a NoiseSession atual. Se ela continua saudável, sem pending e fora do dampening, o próximo poll pode disparar outra negociação porque elapsed/counter continuam acima do gatilho. [Retry e max_resends](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/proto/fmp/core.rs#L3487-L3563) · [Abandono no handler](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/rekey.rs#L3012-L3110) · [Estado removido no ActivePeer](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/peer/active.rs#L1392-L1415) · [Parâmetros do retry](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/config/node.rs#L129-L138) · [P279 — tempos e diferenças do release](A00-P279-FIPS-V053-MSG-TRIGGER-BUCKET-APPLICABILITY-2026-12-14.md).

Isso define uma condição estática, não um relato de que retries falham por semanas em uso real: enquanto há cutover bem-sucedido, a sessão nova começa com nonce novo e o counter não chega à sequência de replay dentro do mesmo epoch. Se negociações forem continuamente abandonadas, porém, o caminho examinado não cria hard stop em 2^32 e permite que o envio atual prossiga. Um modelo de 1.000 frames/s levaria cerca de 49,7 dias para emitir 2^32 frames numa sessão sem cutover; é só divisão aritmética e não uma medição, probabilidade ou previsão de deployment.

O gatilho FMP só observa o contador local de envio. Portanto, não funciona como limite para um counter alto recebido. Um peer remoto autenticado e uma sessão ainda válida continuam sujeitos ao resultado da replay window descrito em P296; alcançar a sequência com um peer honesto em condições normais não foi demonstrado.

## Estado de P292-FIP-03

P297 fecha apenas a lacuna documental estática sobre defaults, incremento e ausência de um hard stop próximo a 2^32 no FMP v0.5.3. Para concluir P292-FIP-03 ainda é necessário teste/fixture no pin e em runtime ARM32 que acompanhe envio, frames recebidos, tentativas sem cutover, efeitos do contador high e transição/teardown. Um teste de core isolado ou apenas em 64 bits não prova alcance de produção nem corrige o alias. Nenhum teste, build, simulação ou tráfego foi executado nesta rodada.

Notas permanecem N/D, não há seleção de candidato e Gate A00 segue PENDENTE. [P292 — caso P292-FIP-03](A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md) · [P296 — caminho de replay ARM32](A00-P296-FIPS-V053-ARM32-REPLAY-PRODUCTION-PATH-2026-12-14.md) · [P83 — rekey FSP no mesmo release](A00-P83-FIPS-REPLAY-WINDOW-REKEY-REACHABILITY-REVIEW-2026-12-11.md) · [P268 — rekey FMP no master, sem extrapolação para este pin](A00-P268-FIPS-REKEY-RETRY-COUNTER-REACHABILITY-2026-12-14.md).
