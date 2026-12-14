# A00 P268 — retries de rekey e avanço do counter FMP

Data: 14/12/2026.

## Objetivo e escopo

Verificar se o prazo de uma tentativa de rekey ou o backoff após falhas consecutivas limita o counter de envio antes da faixa ARM32 de replay analisada em P205/P249–P251. O recorte é a máquina compartilhada de rekey do FIPS no perfil de link FMP. Critério: seguir defaults, expiração, agendamento da próxima tentativa, envio durante `Init`, efeito de frames autenticados recebidos e testes de fonte pertinentes. Nenhum código do candidato foi executado.

## Revisão fixada

Em 14/12/2026, `git ls-remote https://github.com/jmcorgan/fips.git refs/heads/master` retornou `10c95bf451af0ee4115f55a8a126242eec0b91aa`, o mesmo SHA registrado em P250/P251. Li `params.rs`, `machine.rs` e o teste-fonte FMP nesse commit, além dos P250/P251 locais. Não houve checkout de execução, build, teste, benchmark ou tráfego.

## Caminho estático

1. O default FMP usa `messages = 65.536`, `handshake = 30s`, `check = 1s`, `hold = 120s`, `jitter = 15s`, `soft = 2^62` e `hard = u64::MAX - 2^20 + 1`. O `budget` de uma tentativa é o menor valor entre o timeout de handshake e a última retransmissão mais uma checagem; com esses defaults é 30s. ([defaults](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips-core/src/proto/rekey/params.rs#L112-L142), [budget](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips-core/src/proto/rekey/params.rs#L250-L265), [início da tentativa](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips-core/src/proto/rekey/machine.rs#L1393-L1466).)

2. Ao expirar uma tentativa `Init`, `expire` troca o ciclo para `Idle`, abandona a tentativa, incrementa o contador de abandonos e agenda backoff. A máquina só emite `OpeningFailed` quando não há epoch atual nem candidatos; com um link FMP estabelecido, o epoch atual permanece e `expire` retorna sem teardown. O backoff dobra a partir do intervalo de checagem e é limitado pelo `hold` de 120s, ao qual se soma o termo aleatório configurado. Não há limite total de tentativas. ([expiração](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips-core/src/proto/rekey/machine.rs#L2674-L2703), [backoff](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips-core/src/proto/rekey/params.rs#L355-L365).)

3. Com o epoch atual ainda presente e alcançável, `start_kind` volta a permitir uma tentativa quando o counter já satisfaz `messages`, assim que o backoff aplicável termina. O valor `cur.session.sent()` não é zerado por uma tentativa abandonada; ele só muda com novos envios. O limite `soft`, que força a tentativa além de dampening/backoff, fica em `2^62`, muito acima de `2^32`. ([condições de start e backoff](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips-core/src/proto/rekey/machine.rs#L2731-L2799).)

4. Enquanto o ciclo está `Init`, `seal` continua usando o epoch atual. A recusa ocorre quando o contador chega a `hard`; o poll então encerra a máquina por `CounterExhausted`. Esse limite não protege a faixa `diff = 2^32 + 1` em ARM32. Em frames atuais autenticados, a máquina também atualiza `last_rx`/`rx_cur`; isso é compatível com uma sessão que continua recebendo tráfego, mas não prova por si só o comportamento de lifecycle de um deployment. ([seal e `hard`](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips-core/src/proto/rekey/machine.rs#L2839-L2864), [recepção atual](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips-core/src/proto/rekey/machine.rs#L2033-L2050).)

5. Os testes-fonte FMP incluem uma tentativa sem resposta seguida de novo start após backoff e uma segunda tentativa sem resposta. Outro teste reduz deliberadamente `messages`, `soft` e `hard` para 40/50/60, cobrindo start, bypass de backoff no `soft` e teardown no `hard`. Eles documentam esses ramos locais, mas não testam a sequência combinada de tráfego contínuo, tentativas repetidas até `2^32 + 1` e execução em `usize` de 32 bits. Nada foi executado nesta revisão. ([retry FMP](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips-core/src/proto/rekey/tests/fmp.rs#L771-L839), [limites FMP](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips-core/src/proto/rekey/tests/fmp.rs#L1151-L1259), [lacuna do vetor 32-bit](A00-P211-FIPS-REPLAY-WINDOW-32BIT-TEST-COVERAGE-REVIEW-2026-12-13.md).)

## Conclusão e limites

O timeout de 30s limita cada tentativa, não a vida total do epoch. Após expiração, a máquina mantém o epoch estabelecido e pode repetir o rekey após um backoff que cresce até um teto; o counter continua avançando se o envio FMP prossegue. Portanto, o código-fonte não estabelece um teto de counter próximo a `2^32` quando o cutover falha repetidamente. O término de produção examinado no core só aparece perto do limite `hard`, embora perda de reachability, encerramento pelo shell ou um cutover possam encerrar a condição antes.

Isso fecha a lacuna estática sobre retries repetíveis, mas não mede vazão, duração em hardware, interação entre dois peers reais, comportamento do shell em deployment nem viabilidade/exploração de replay. O próximo critério de validação, após autorização humana do Gate A00, é um teste controlado com clock sintético e semântica de 32 bits que combine frames autenticados contínuos, rekeys sem resposta, espera até o backoff máximo e o vetor exato da janela. P205/P211 e P249–P251 continuam pertinentes. Sem mudança de nota, seleção, dependência, ADR, snapshot ou arquitetura; Gate A00 permanece PENDENTE.
