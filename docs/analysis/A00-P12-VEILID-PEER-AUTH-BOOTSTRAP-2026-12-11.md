# A00 P12 — autenticação de peers e confiança no bootstrap

Data: 11/12/2026
Estado: rastreamento estático do caminho de assinatura e recepção no Veilid v0.5.8; sem execução ou integração.

## Fonte

Repositório GitLab Veilid, commit `759da70be95497cfaa2e0bb8c122b16c8cac449e`, o mesmo fixado em [P10](A00-P10-IROH-VEILID-STATIC-INTAKE-2026-12-11.md). P11 registrou a persistência da identidade e o erro que imprime a chave secreta em uma falha de validação do par. P12 segue a assinatura de informações de peer, envelopes e bootstrap.

## Identidade e prova de controle de chave

No perfil padrão, VLD0 é o kind ativo e usa Ed25519. `NodeInfo` contém a chave pública do peer. O código deriva os IDs de nó dessas chaves. No VLD0, a chave pública e o ID têm 32 bytes; o ID corresponde aos bytes da chave pública.

Ao criar informações assinadas, `PeerInfo::try_new_from_node_info` codifica a mensagem `NodeInfo` em bytes Cap'n Proto canônicos, encontra as chaves secretas que correspondem às chaves públicas nela anunciadas e assina esses bytes. Ao receber a mensagem, `UnverifiedPeerInfo::try_new_from_wire` decodifica os bytes, obtém deles as chaves públicas e recalcula os IDs; não confia em IDs/timestamps externos para reconstruir a informação assinada. No caminho normal de admissão, a tabela barra grupos de assinatura vazios, e `verify_and_extract` valida os demais contra a chave pública correspondente, rejeitando assinatura inválida ou sem crypto kind compatível. A exceção temporária do bootstrap está descrita abaixo.

Isso prova controle da chave que corresponde ao ID e integridade dos campos cobertos pelo `NodeInfo` assinado. Não é uma lista de permissão: qualquer identidade criptográfica válida pode participar, sujeita ao protocolo e às políticas do aplicativo.

## Envelope e associação entre remetente e peer info

O envelope ENV0 inclui ID do remetente/destinatário, timestamp, nonce e o corpo cifrado. O parser forma a chave pública do remetente a partir do ID no envelope e verifica a assinatura sobre o envelope inteiro antes de passar o conteúdo ao RPC; a assinatura cobre o cabeçalho e os bytes cifrados. O corpo usa segredo Diffie–Hellman derivado da chave pública do remetente e da chave secreta local. A implementação chama o primitivo de cifra sem autenticação própria, enquanto a assinatura fornece a verificação de integridade do envelope. A rede também verifica timestamp e duplicidade antes de processar a mensagem.

Quando a operação RPC inclui `SenderPeerInfo`, `process_sender_peer_info` exige que o ID do remetente do envelope esteja entre os IDs derivados das chaves do `NodeInfo`. Depois disso, registra a informação com `allow_invalid = false`: informação nova precisa passar pela validação de assinatura; se a tabela já possui informação assinada com os mesmos IDs e timestamp, o código reaproveita esse estado conhecido. Verificações idênticas de bytes/assinaturas também podem usar cache. Os outros pontos de registro de peers recebidos por RPC/lista encontrados nesta leitura usam `false`. Portanto a evidência aponta para prova de posse da chave no envelope e consistência da identidade anunciada; não estabelece uma política de autorização da aplicação.

## Exceção delimitada: bootstrap

O controlador de bootstrap tem um caminho especial que registra temporariamente o candidato com `allow_invalid = true`. Isso existe porque entradas criadas a partir de um registro de bootstrap começam sem assinatura. O comentário no código diz que o candidato só é considerado válido depois que responde à consulta `FindNode` com seu próprio `PeerInfo` assinado; o controlador checa a assinatura recebida antes de concluir o bootstrap. O código que aceita peer info de RPC continua passando `false`.

A autenticidade do registro que aponta para o primeiro candidato depende da configuração:

- A configuração padrão lista chaves públicas de bootstrap da Veilid Foundation. Quando configuradas, registros v1 têm a assinatura conferida contra uma dessas chaves confiáveis.
- Se `bootstrap_keys` estiver vazio, o seletor permite a versão v0 e o bootstrap direto usa v0. O parser v1 também avisa que seguirá sem verificação e só valida a assinatura quando há chaves confiáveis configuradas. Assim, uma assinatura sintaticamente presente em um registro v1 não autentica o emissor nesse perfil sem chaves.
- Mesmo sem chave confiável de bootstrap, a resposta posterior do nó precisa ter identidade e `NodeInfo` coerentes e assinados pela chave anunciada. Isso demonstra posse da chave daquele nó, mas não autentica o operador do serviço de bootstrap nem a origem do endereço/chave recebidos.

Essa condição não é evidência de aceitação geral de mensagens RPC sem assinatura. É uma decisão de confiança inicial: sem `bootstrap_keys`, a confiança desloca-se para a fonte do registro/endereço e para a resolução de bootstrap. A configuração padrão examinada inclui chaves, mas cada aplicativo pode substituir a configuração.

## Avaliação e próximos passos

- O caminho normal de `PeerInfo` liga a chave pública ao conteúdo assinado, recalcula os node IDs e valida as mensagens RPC de peers antes de inseri-las como informação verificada.
- O bootstrap possui uma fase inicial explicitamente não verificada. Para o Ideal Mesh, qualquer dependência desse perfil deve documentar a origem de bootstrap, se as chaves confiáveis estão configuradas e quais contatos são apenas candidatos até prova assinada.
- Identidade autenticada não decide acesso. Uma política própria ainda precisará dizer quais peers, serviços e capacidades são permitidos.
- P12 não revisa completamente `network_key`, sincronização de relógio, composição de redes, conectividade do primeiro contato, resistência a eclipse/Sybil, autorização de operações, rotação/recuperação de chaves ou versões alternativas de envelope/kind.

## Fontes fixadas

- [`PeerInfo` cria e assina NodeInfo](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/routing_table/types/peer_info.rs#L43)
- [`NodeInfo` extrai chaves públicas](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/routing_table/types/node_info.rs#L127)
- [`PeerInfo` não verificado valida as assinaturas](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/routing_table/types/peer_info.rs#L243)
- [`RoutingTable` aplica a admissão de peers](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/routing_table/mod.rs#L1810)
- [`RPC` associa o ID do envelope ao peer info](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/rpc_processor/mod.rs#L387)
- [verificação e cifra do envelope ENV0](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/crypto/envelope/mod.rs#L208)
- [recepção e verificação de timestamp](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/network_manager/mod.rs#L1314)
- [chaves e versões de bootstrap](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/network_manager/bootstrap/mod.rs#L77)
- [assinatura opcional de registros v1 sem chaves configuradas](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/network_manager/bootstrap/bootstrap_record.rs#L434)
- [padrão de chaves confiáveis](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/veilid_config.rs#L448)
- [admissão provisória e exigência posterior de peer info assinado](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/routing_table/routing_domains/public_internet/controller/bootstrap.rs#L358)

Não rodei testes, builds, benchmarks, programas ou rede. A conclusão é limitada ao commit e aos caminhos estáticos listados; P12 não atribui nota nem aprova adoção. A matriz A00 permanece N/D.
