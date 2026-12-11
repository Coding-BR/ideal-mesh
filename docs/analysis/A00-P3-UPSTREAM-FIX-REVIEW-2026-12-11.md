# A00 P3 — comparação estática dos patches upstream

Data: 11/12/2026
Estado: evidência de correção upstream mapeada; nenhuma correção aplicada; gate A00 pendente.

## Escopo

Esta etapa compara a descrição dos advisories e os patches publicados para os dois caminhos de maior interesse na P2. São os commits de candidatos e dependências já fixados na P0/P1; não atualizei Cargo.lock, não fiz checkout dos patches no projeto e não executei testes.

| Advisory | Versão no lockfile de rust-libp2p v0.57.1 | Versão corrigida indicada |
|---|---:|---:|
| RUSTSEC-2026-0349 — rustls | 0.23.45 | 0.23.46 ou posterior |
| RUSTSEC-2026-0626 — snow | 0.10.0 | 0.10.2 ou posterior |

## Rustls 0.23.45 → 0.23.46

O patch [rustls PR #3355](https://github.com/rustls/rustls/pull/3355) remove o armazenamento do grupo de key exchange escolhido no processamento do `ServerHello` e passa a salvá-lo em `ExpectFinished`, depois da confirmação do handshake. O patch foi incorporado ao ramo 0.23 e consta na versão 0.23.46. A correção evita que uma resposta não autenticada envenene a previsão de grupo associada ao nome usado nas conexões seguintes. [RUSTSEC-2026-0349](https://rustsec.org/advisories/RUSTSEC-2026-0349.html) · [PR — diff](https://github.com/rustls/rustls/pull/3355/files)

**Aplicação ao caminho do candidato:** rust-libp2p v0.57.1 fixa rustls 0.23.45 e seu QUIC mantém a configuração/cache do cliente e o nome comum `"l"`, conforme P2. Logo, o patch trata diretamente a operação que pode afetar essa composição. A exploração continua condicionada à política do peer genuíno: se ele exigir `HelloRetryRequest` para o grupo híbrido preferido, o advisory diz que a conexão não sofre o downgrade descrito. O Ideal Mesh ainda não usa esse candidato.

## Snow 0.10.0 → 0.10.2

O advisory descreve rollback de `HandshakeState` que restaurava estado simétrico sem restaurar a chave/estado do cipher após entrada inválida. O [commit corretivo `1727bba`](https://github.com/mcginty/snow/commit/1727bba89f9b576d17db102811ad50da51ef6af2) inclui chave e nonce no checkpoint/restauração e adiciona testes upstream que tentam novamente uma mensagem legítima depois de uma entrada adulterada. A versão corrigida indicada pelo advisory é 0.10.2. [RUSTSEC-2026-0626](https://rustsec.org/advisories/RUSTSEC-2026-0626.html) · [Diff e testes do commit](https://github.com/mcginty/snow/commit/1727bba89f9b576d17db102811ad50da51ef6af2)

**Aplicação ao caminho do candidato:** o `Codec<HandshakeState>` do libp2p chama `read_message` para o frame recebido; se a chamada falha, o decoder retorna erro, a sequência de upgrade propaga o erro com `?` e a operação termina. Não foi observado retry do mesmo estado nessa conexão. Isso reduz a condição de reuso do estado que o patch corrige: o uso de `snow 0.10.0` em entrada não autenticada está presente, mas o efeito específico do rollback incompleto não foi demonstrado neste adaptador. Um handshake rejeitado continua podendo consumir recursos até falhar, o que por si só não confirma este advisory. [Decoder Noise do commit fixado](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/transports/noise/src/io/framed.rs#L122-L143) · [Upgrade inbound do commit fixado](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/transports/noise/src/lib.rs#L187-L201)

## Conclusão desta comparação

- RUSTSEC-2026-0349 apresenta um caminho potencialmente alcançável no QUIC do candidato, e a correção localizada é o adiamento do cache de grupo até o handshake confirmado.
- Para RUSTSEC-2026-0626, a API afetada recebe bytes não autenticados, mas a integração examinada abandona o estado ao primeiro erro; a consequência que depende de reutilizá-lo não foi estabelecida.
- Esses patches esclarecem a causa e a correção upstream, mas não substituem compatibilidade, revisão do diff completo, inventário de licença e validação no perfil que o Ideal Mesh venha a escolher.

Nenhum patch ou atualização foi aplicado. Sem decisão, pontuação ou integração de candidato; A00 permanece pendente.
