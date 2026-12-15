# A00 P487 — vida útil do resultado FMP entre worker e RX

## Fluxo observado no pin

No FIPS v0.5.3, o [worker](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/decrypt_worker.rs) verifica replay, autentica o FMP, atualiza sua janela e envia um resultado ao RX. O resultado contém o endereço do peer, transporte e índice numérico. Não contém um identificador de geração da sessão.

O [consumidor](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/dataplane/encrypted.rs#L515-L566) procura o peer pelo endereço e compara o índice recebido aos índices atual e anterior. O caminho aceito passa o resultado ao processamento que atualiza o peer e pode alterar seu endereço de transporte. O [RX](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/dataplane/rx_loop.rs) consome o canal de resultados separadamente.

O [alocador](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/utils/index.rs#L903-L950) impede colisão entre índices em uso e devolve o índice liberado ao conjunto disponível. A [remoção do peer](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/dataplane/dispatch.rs#L187-L220) libera índices. P391 já registrou a possibilidade de reutilização numérica.

## Hipótese a verificar

O [adendo P488](A00-P488-FIPS-RX-WORKER-INTERLEAVING-2026-12-15.md) delimita a ordem do RX e do worker. A seleção prioriza resultados já disponíveis e o handler de um pacote pode permanecer em andamento enquanto o worker conclui um job anterior.

1. O worker autentica um frame da sessão antiga e o resultado aguarda no canal.
2. O RX remove a sessão. O mesmo peer estabelece outra sessão e recebe o mesmo índice numérico no mesmo transporte.
3. O RX consome o resultado antigo. A comparação por endereço e índice pode coincidir com a nova sessão.

Essa sequência pode alcançar atualização de estado do peer antes do dispatch do conteúdo interno. A análise não demonstra entrega de payload FSP, bypass de autenticação ou exploração pela rede. A ordem efetiva, a reutilização e o efeito precisam de ensaio autorizado. O caso de sessão anterior ainda em drain exige tratamento próprio.

## Ensaio proposto

O [driver](../../tools/mesh-lab-observe/tests/fixtures/fmp_worker_epoch.rs) define os eventos e observações esperados. O adaptador futuro deve controlar a entrega do resultado após autenticação real e forçar a reutilização do índice em uma fixture isolada. A identidade sintética do peer permanece a mesma no caso de reutilização.

| Caso | Resultado esperado |
| --- | --- |
| Índice reutilizado após desconexão | Descartar o resultado antigo sem tocar o peer, alterar rota ou despachar. Aceitar o novo resultado válido. |
| Rekey com sessão anterior em drain | Aceitar o resultado anterior enquanto a sessão ainda pertence ao peer. Após expiração, descartá-lo. |
| Peer ou transporte diferente | Descartar o resultado que não pertence à sessão indicada. |

Os testes locais usam modelos sintéticos e controles que simulam comparação apenas por índice ou descarte de tudo. Não executam FIPS. Uma correção, se a hipótese se confirmar, precisa preservar a identidade da sessão ao longo da fila ou fornecer garantia equivalente de vida útil.

## Limites

P35 e a execução dos candidatos seguem pendentes. O ensaio de estado complementa as verificações autenticadas de P292-FIP-01 e P292-FIP-03. Não atribui nota, severidade ou seleção ao candidato.
