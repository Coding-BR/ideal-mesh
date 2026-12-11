# A00 P22 — limites de rotação e revogação de chave PKARR

Data: 11/12/2026

Estado: leitura estática de publicação, identidade e expiração no release `v9.0.0`; sem nota, adoção ou mudança arquitetural. Gate A00 pendente.

## Escopo e versão

Esta rodada complementa P17, P19 e P20 para distinguir atualização de registro, expiração de cache, persistência DHT e troca da chave que define a identidade PKARR. Fonte Rust fixada em `345230027f17b94a322df385d8ce7b3dac294de3`.

Fontes: [formato e publicação](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/design/base.md#L3-L77), [SignedPacket](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/pkarr/src/types/signed_packet.rs#L231-L277), [timestamp e TTL](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/pkarr/src/types/signed_packet.rs#L346-L483), [cliente de publicação/resolução](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/pkarr/src/client/client_impl.rs#L65-L190), [resolução de endpoints](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/design/endpoints.md#L9-L19), [relay](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/design/relays.md#L31-L42) e [BEP 44](https://www.bittorrent.org/beps/bep_0044.html#expiration).

## Evidência

### Identidade e atualização

- O TLD PKARR é a codificação z-base32 dos 32 bytes da chave pública. O `SignedPacket` contém essa chave, assinatura, timestamp e pacote DNS. O pacote é assinado com o `Keypair`; os nomes DNS são normalizados sob o TLD dessa chave. Na DHT, o item mutável é endereçado pela chave pública (PKARR usa `sha1(public_key)` sem salt). Uma chave nova, portanto, identifica outro TLD e outro item mutável.
- A atualização normal conserva a chave e publica conteúdo com timestamp/sequence maior. BEP 44 exige sequência monotônica e nós de armazenamento não devem regredir para sequência menor. O relay PKARR responde conflito `409` para timestamp antigo. O cliente também rejeita publicar um pacote mais antigo que o cache local e documenta que não serializa publicações concorrentes da mesma chave; coordenação cabe ao aplicativo.
- Os métodos públicos de cliente examinados cobrem publicação e resolução. Nos formatos e caminhos consultados não aparece uma operação de revogar ou apagar uma identidade, nem uma mensagem de tombstone com semântica interoperável.

### TTL não é revogação

PKARR calcula expiração de registros usando o menor TTL DNS, limitado pelos valores mínimo/máximo do cliente, e o `last_seen` local. O timestamp do publicador ordena versões; o próprio tipo orienta a não usá-lo como idade de cache. Quando uma resposta de rede é validada, `last_seen` recebe o horário local de recepção. Isso é uma política de frescor do resolver, não prova de que o proprietário retirou uma chave ou registro.

BEP 44 informa que itens DHT podem expirar após cerca de duas horas sem novo anúncio e permite que qualquer nó interessado reanuncie um item mutável repetindo a assinatura existente, sem possuir a chave privada. Assim, a expiração de TTL observada pelo resolver não apaga, por si só, o item da DHT; retenção e atualização da cópia dependem da rede. O alcance temporal de dados antigos exige validação operacional específica.

### Troca de endpoint versus troca de identidade

A especificação de endpoints permite que um registro HTTPS publicado sob uma chave aponte para outra chave PKARR, e o cliente repete a resolução nessa chave. Enquanto controla a chave antiga, um proprietário pode usar esse mecanismo para apontar clientes para um endpoint sob uma chave nova. Isso não faz a nova chave herdar o TLD antigo nem define uma prova geral de continuidade, aviso de comprometimento ou revogação. Se a chave antiga for perdida, comprometida ou inacessível, a chave nova não pode assinar uma atualização daquele item antigo; a recuperação exige uma âncora de confiança ou mecanismo externo previamente definido pelo aplicativo.

## Relação com o Ideal Mesh

| Requisito | Evidência PKARR | Decisão/limite para Ideal Mesh |
|---|---|---|
| Atualizar registros da mesma identidade | Pacotes ordenados por sequence/timestamp sob a mesma chave | Aplicativo precisa coordenar escritores e proteger contra regressão |
| Rotacionar identidade | Outra chave cria outro TLD/item; endpoint pode encadear para outra chave | Definir identidade estável, prova de continuidade e política de migração fora do PKARR básico |
| Revogar chave comprometida | Sem fluxo de revogação/tombstone identificado; dados antigos podem persistir na DHT | Exigir canal de revogação confiável, cache policy e comportamento offline explícitos |
| Expiração | TTL local é avaliado sobre `last_seen`; DHT tem sua própria retenção/republish | TTL não serve como garantia de revogação ou limpeza |
| Concorrência | Cliente não serializa duas publicações da mesma chave | Integrador precisa de coordenação e regra para conflitos |

PKARR continua sendo evidência útil para nomes auto-certificáveis e atualizações assinadas. Os caminhos examinados não demonstram o ciclo de vida de identidade exigido pelo Ideal Mesh. Sem nota, adoção ou mudança de arquitetura; matriz permanece N/D.

## Limites de execução

Leitura de especificação, código e documentação BEP. Não houve build, teste, benchmark, execução de binário nem acesso a DHT/relay. Esta rodada não mede propagação de atualizações, tempo real de expiração, comportamento sob comprometimento ou disponibilidade de relays; não é auditoria criptográfica nem parecer de segurança.
