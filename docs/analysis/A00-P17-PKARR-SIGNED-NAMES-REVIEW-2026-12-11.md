# A00 P17 — nomes assinados e descoberta de endpoints com PKARR

Data: 11/12/2026
Estado: leitura estática parcial; sem nota, adoção ou mudança arquitetural. Gate A00 pendente.

## Escopo e versão

Esta rodada examina a camada de nomes e registros de serviço do Pubky/PKARR, complemento da lacuna de identidade de serviço levantada em P14–P16. A referência foi fixada no release `v9.0.0`, commit `345230027f17b94a322df385d8ce7b3dac294de3`. Fontes: [release](https://github.com/Pubky/pkarr/releases/tag/v9.0.0), [especificação básica](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/design/base.md), [endpoints](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/design/endpoints.md), [relays](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/design/relays.md) e código Rust citado abaixo.

O escopo é restrito a identidade derivada de chave, assinatura, resolução, frescor e publicação. Não é auditoria criptográfica, operacional, de licença ou disponibilidade do projeto inteiro.

## Evidência

### Nome e registro

PKARR transforma a chave pública Ed25519 de 32 bytes em um rótulo DNS/URI usando z-base32. Assim, o identificador de topo é derivado da chave; não é um nome humano escolhido num registro global. O formato canônico do `SignedPacket` reúne chave pública, assinatura Ed25519, timestamp em microssegundos e pacote DNS. A especificação associa a assinatura ao timestamp e ao pacote DNS codificado; os registros são relativos ao TLD da própria chave. [Especificação base](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/design/base.md#L3-L40)

No caminho validado de decodificação, o código verifica comprimento, tamanho máximo, chave pública, assinatura e parsing DNS. A assinatura é verificada sobre o conteúdo codificado da mensagem. O timestamp assinado ordena versões publicadas; o próprio código recomenda não usá-lo como idade de cache. [Validação de `SignedPacket`](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/pkarr/src/types/signed_packet.rs#L487-L523), [semântica de timestamp](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/pkarr/src/types/signed_packet.rs#L351-L415)

### Descoberta de serviço

A especificação opcional de endpoints usa registros `A`/`AAAA` para endereços e `HTTPS`/SVCB para porta e parâmetros de conexão. O alvo pode ser o próprio registro, outra chave PKARR ou um domínio ICANN; neste último caso a resolução recorre ao DNS convencional. A assinatura autentica o registro publicado sob a chave PKARR, mas por si só não define autorização de operações da aplicação nem autentica o canal. P19 identificou uma feature TLS RPK opcional que pode vincular o endpoint do servidor à chave do registro; veja [A00-P19](A00-P19-PKARR-TLS-ENDPOINT-AUTH-REVIEW-2026-12-11.md). O fallback para ICANN também introduz uma dependência de resolução externa convencional. [Descoberta e algoritmo de resolução](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/design/endpoints.md#L2-L25)

### Frescor, atualização e rede

Os registros têm TTL; o cliente limita o TTL mínimo/máximo configurado e calcula idade a partir de `last_seen`, separado do timestamp assinado. A API expõe políticas de resolução que consideram cache e rede. Isso fornece expiração/frescor de registros, mas os trechos revistos não estabelecem um protocolo completo de revogação, recuperação de chave ou migração de identidade. [TTL e expiração](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/pkarr/src/types/signed_packet.rs#L439-L483), [timestamp do publicador vs. `last_seen`](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/pkarr/src/types/signed_packet.rs#L351-L397)

O cliente completo habilita DHT Mainline e relays HTTP por padrão; a configuração permite retirar um deles, usar apenas um ou definir relays próprios. Ambientes sem UDP, como navegadores, dependem de relay. Os URLs padrão são configurados no crate; sua governança, disponibilidade e diversidade operacional não foram avaliadas nesta leitura. [Configuração padrão](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/pkarr/src/client/builder.rs#L59-L87), [opções de rede](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/pkarr/src/client/builder.rs#L123-L214), [requisitos dos relays](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/design/relays.md#L0-L42)

O cliente não serializa publicações concorrentes com a mesma chave; a aplicação integradora precisa coordená-las. [Contrato de `publish`](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/pkarr/src/client/client_impl.rs#L65-L96)

Os testes-fonte incluem publicação e resolução em DHT, relay e configuração combinada, além de comportamento de cache/expiração. Foram lidos como evidência documental, não executados nesta rodada. [Teste `publish_resolve`](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/pkarr/src/client/tests.rs#L64-L96), [testes de expiração e cache](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/pkarr/src/client/tests.rs#L133-L210)

## Relação com os requisitos Ideal Mesh

| Aspecto | Evidência P17 | Limite para o Ideal Mesh |
|---|---|---|
| Nome auto-certificável | TLD DNS/URI derivado de chave Ed25519; registros DNS assinados | Nome longo baseado em chave não resolve sozinho descoberta por nome humano global |
| Integridade do registro | Assinatura verificada sobre timestamp e pacote DNS | Não define identidade de sessão/canal nem autorização por operação |
| Endpoint | Registros HTTPS/SVCB e A/AAAA; encadeamento para outra chave é descrito | Alvo ICANN recorre a DNS convencional; conexão ainda precisa de política própria de autenticação |
| Frescor | TTL limitado e idade local via `last_seen`; versões ordenadas pelo timestamp | Revogação, recuperação e rotação interoperável de chave não demonstradas no escopo lido |
| Disponibilidade | DHT, relays ou ambos; relays configuráveis | Dependência operacional de bootstrap/relays e sua resiliência precisa de ensaio próprio |
| Grants e mínimo privilégio | Não são o foco deste mecanismo | Grants de aplicação e autorização de método/ação continuam a cargo de outra camada |

PKARR é uma referência útil para nomes auto-certificáveis e metadados assinados de descoberta. Não é, por si só, um sistema completo de nomes amigáveis globais, grants por operação ou identidade autenticada ponta a ponta do serviço. A coexistência de PKARR com um nome humano exigiria regra separada de associação, unicidade, transferência e revogação, que esta rodada não propõe.

## Conclusão e próximo passo

P17 acrescenta evidência documental positiva sobre um subsistema especializado. Licença por arquivo, resiliência da rede, recuperação/rotação de chave, semântica de revogação, autenticação do endpoint e integração com os requisitos normativos continuam por avaliar. Nenhuma nota foi atribuída, nenhum candidato foi selecionado e nenhum código ou dependência foi integrado. A matriz continua N/D e o gate A00 permanece pendente.

Para eventual comparação, a próxima ficha deve especificar separadamente: identificador de serviço e alias legível; autoridade sobre associações e conflitos; autenticação do canal; grants revogáveis por operação; rotação/recuperação; comportamento offline e falha de relays; e fallback DNS permitido pelo usuário. A etapa de laboratório e testes só ocorre depois das revisões A00 aplicáveis.

Somente documentação e índices foram alterados. Não houve build, teste, benchmark, acesso à DHT/relay ou revisão humana. Reverter o registro e os índices remove apenas esta evidência documental.
