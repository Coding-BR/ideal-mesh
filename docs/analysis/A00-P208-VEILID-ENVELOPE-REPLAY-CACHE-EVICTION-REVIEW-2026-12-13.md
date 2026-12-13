# A00 P208 — replay de envelope após eviction do cache Veilid

Data: 13/12/2026.

## Objetivo, escopo e método

Verificar como o filtro de anti-replay do Veilid conserva timestamps por peer, o que acontece quando o limite de memória é atingido e se uma cópia assinada pode atravessar novamente o filtro. O release `v0.5.8` foi lido no commit `759da70be95497cfaa2e0bb8c122b16c8cac449e`; o `main` observado em `0ec4c66b74c44a53eb7365f0ec3140184c45e1e3` foi comparado: os blobs de `address_filter.rs`, `types/envelope_info.rs`, `network_manager/mod.rs`, `veilid_config.rs` e `test_envelope_timestamps.rs` são idênticos nos dois SHAs. Revisão estática e somente leitura; não alterei upstream, não executei testes, build ou rede.

Fontes correspondentes no [main — `address_filter.rs`](https://gitlab.com/veilid/veilid/-/blob/0ec4c66b74c44a53eb7365f0ec3140184c45e1e3/veilid-core/src/network_manager/address_filter.rs#L594), [`envelope_info.rs`](https://gitlab.com/veilid/veilid/-/blob/0ec4c66b74c44a53eb7365f0ec3140184c45e1e3/veilid-core/src/network_manager/types/envelope_info.rs#L147) e [`veilid_config.rs`](https://gitlab.com/veilid/veilid/-/blob/0ec4c66b74c44a53eb7365f0ec3140184c45e1e3/veilid-core/src/veilid_config.rs#L928) apontam para o mesmo conteúdo por comparação do Git blob ID.

## Evidências

| Etapa | Evidência no código fixado | Limite |
|---|---|---|
| Autenticidade do envelope | A recepção chama `Envelope::try_from_signed_data` antes de verificar timestamp; a rotina valida a assinatura do envelope. [Parser/assinatura](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/crypto/envelope/mod.rs#L208-L323) · [Chamada de recepção](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/network_manager/mod.rs#L1317-L1338) | Um replay exato preserva a assinatura válida; não é falsificação nem bypass da verificação criptográfica. |
| Chave de deduplicação | `AddressFilter` mantém `EnvelopeInfo` por `NodeId`. O log dentro dele é indexado por `remote_timestamp`; a checagem devolve `Duplicate` somente se aquele timestamp ainda está presente. [Filtro](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/network_manager/address_filter.rs#L594-L675) · [Estrutura do log](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/network_manager/types/envelope_info.rs#L61-L79) | O cache de duplicatas consultado aqui não indexa o nonce do envelope. Não concluo que a aplicação não possua outras checagens. |
| Capacidade por peer | `ENVELOPE_TIMESTAMP_LOG_LENGTH` é 1024. `add_timestamp` remove o primeiro item enquanto `len > 1024` **ou** enquanto o timestamp local de recebimento da entrada mais antiga preceder o limite temporal. [Capacidade e trimming](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/network_manager/types/envelope_info.rs#L7-L10) · [Inserção e eviction](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/network_manager/types/envelope_info.rs#L147-L183) | O limite de contagem pode remover timestamps ainda dentro da janela de frescor. |
| Janela temporal | O default é `max_timestamp_behind_ms = 10000` e `max_timestamp_ahead_ms = 10000`. O código rejeita idade somente quando a diferença ajustada é **maior que** o limite. [Defaults](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/veilid_config.rs#L928-L943) · [Comparação do intervalo](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/network_manager/address_filter.rs#L679-L724) | Pressupõe relógio/offset estável no cenário descrito; o efeito depende da configuração local. |
| Cache de peers | O mapa é um `LruCache` com capacidade 16.384. Se não houver `EnvelopeInfo` para o remetente, o caminho cria uma entrada usando o timestamp recebido e retorna `Ok(())` antes de chamar `check_timestamp_range`. [Capacidade](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/network_manager/address_filter.rs#L5-L10) · [Estado inicial e retorno](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/network_manager/address_filter.rs#L618-L650) | Se a entrada de um peer for removida pelo LRU, o primeiro envelope após a remoção não recebe a checagem temporal usual. Não foi medido o custo nem provocado o eviction. |
| Destino após o filtro | Para envelope local, a recepção descriptografa o corpo e o enfileira no RPC. [Decrypt e enqueue](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/network_manager/mod.rs#L1480-L1533) | Deduplicação por ID de requisição, semântica idempotente e efeitos da aplicação downstream não foram rastreados. |
| Testes-fonte | Há cenários que rejeitam timestamp duplicado enquanto registrado e rejeitam mensagens velhas/futuras. [Testes de timestamp](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/network_manager/tests_network_manager/test_envelope_timestamps.rs#L45-L114) | O arquivo não contém caso que exceda 1024 timestamps no prazo de frescor nem eviction da entrada global; testes não foram executados. |

## Cenário estático de eviction por volume

1. O receptor aceita um envelope assinado `E0` do peer `P` e guarda seu timestamp `T0`.
2. `P` envia 1024 envelopes distintos e válidos em menos de 10 segundos, com relógio/offset estável. Ao adicionar o 1024º timestamp posterior a `E0`, o log ultrapassa 1024 e remove `E0` pelo limite de quantidade, ainda que a idade de `T0` não tenha ultrapassado a janela de frescor.
3. Uma pessoa que capturou o envelope original retransmite exatamente `E0` enquanto `T0`, após ajuste de offset, ainda está dentro da janela padrão de 10 segundos.
4. A procura de duplicata não encontra `T0`; a checagem temporal também aceita essa idade. O filtro retorna sucesso. Como a assinatura original permanece válida, o pacote pode seguir para decrypt e enqueue no RPC.

Isso requer 1024 envelopes novos do mesmo peer antes de `E0` envelhecer. No default de 10 s, o limiar equivale a pouco mais de 102 mensagens por segundo. Não estabeleci que essa taxa ocorre num deployment, nem medi limite de envio/ingresso. O ponto demonstrado é que o limite de contagem, sozinho, permite perder a memória de duplicata antes do limite temporal.

Há também um caminho por eviction global: após a entrada de `P` sair do LRU de 16.384 peers, um envelope assinado de `P` é tratado como primeiro contato. Esse ramo aceita e semeia o estado sem verificar idade. Isso requer churn suficiente de IDs de peer válidos; não foi reproduzido ou quantificado.

## Resultado e alcance

No `v0.5.8`, e nos cinco arquivos relevantes idênticos no `main` consultado, a proteção no ingresso de envelope é limitada pela retenção de timestamps. Portanto, o filtro pode aceitar novamente uma cópia previamente recebida depois de eviction por volume ou perda do estado do peer. O remetente precisa ter produzido o envelope válido; a pessoa que o retransmite não precisa da chave privada.

Isto é um bypass condicional do filtro de replay no nível do envelope, não prova repetição de uma operação RPC com efeito. A camada de RPC/aplicação pode ter IDs, deduplicação ou idempotência adicionais, fora do escopo desta rodada. Também não é vulnerabilidade do runtime Ideal Mesh: o produto ainda não possui rede implementada. O risco e sua aplicabilidade à adoção do Veilid precisam de decisão e follow-up humano; nenhuma nota foi atribuída.

Para a revisão do protocolo, não remover estado ativo de replay silenciosamente ao atingir o teto: vincular a retenção ao prazo de aceitação e impor uma política explícita de rate/capacity que falhe fechada ou descarte mensagens novas antes de reabrir duplicatas. Cobrir também state eviction global e verificar frescor na reinicialização de estado sem transformar o timestamp do pacote em sua própria âncora confiável.

## Limites e decisão

Leitura estática das fontes fixadas, sem teste de regressão, tráfego, build ou análise do processamento RPC. Os testes existentes foram somente inspecionados. O alcance depende de taxa do peer, janela configurada, estado/relógio e comportamento downstream. Veilid continua candidato sem aprovação; matriz N/D e Gate A00 pendente. Critérios gerais propostos para G1 estão no [P207](A00-P207-ANTIREPLAY-NORMATIVE-REQUIREMENTS-CROSSWALK-2026-12-13.md).
