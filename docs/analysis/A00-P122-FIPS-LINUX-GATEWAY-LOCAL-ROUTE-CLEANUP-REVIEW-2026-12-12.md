# A00 P122 — lifecycle da rota local do pool no gateway Linux do FIPS

Data: 12/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** seguir a posse e o cleanup da rota local IPv6 do pool do gateway Linux, inclusive após reinício do processo.

**Escopo:** FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; `src/gateway/net.rs`, inicialização e shutdown de `src/bin/fips-gateway.rs`, manager NAT e fontes de teste relacionadas. Leitura estática; nenhum comando `ip`/`nft`, tabela do kernel ou tráfego foi executado.

**Riscos do método:** não se observou falha real de Netlink, permanência da rota ou entrega de pacotes. O efeito depende de uma falha local na remoção e de a rota permanecer no kernel.

**Interfaces e impacto:** `ip -6 route add/del local`, flag em memória `route_added`, rota local do pool, tabela nftables NAT e reinício do serviço gateway. Sem mudança de protocolo, arquitetura ou fonte upstream.

**Aceite:** seguir o resultado de criação e remoção, identificar retries e estado no próximo start, e limitar qualquer consequência ao comportamento documentado da rota local.

## Evidências

| Fronteira | Evidência estática | Conclusão limitada |
|---|---|---|
| Criação e ownership | `add_pool_route` executa `ip -6 route add local <pool> dev lo`. Define `route_added = true` somente após status zero. Se stderr contém “File exists”, retorna `Ok(())` sem confirmar os atributos da rota e sem registrar ownership. | O processo só agenda cleanup quando esta chamada reporta sucesso de criação. Uma rota preexistente não é assumida, o que evita apagar estado externo sem estabelecer ownership. |
| Falha no cleanup | `cleanup` executa `ip -6 route del local <pool> dev lo` quando a flag está ativa. Em status não zero ou erro ao iniciar `ip`, registra warning; depois, em ambos os casos, define `route_added = false`. Não mantém retry ou estado de falha no manager. | Se a deleção falhar e a rota continuar no kernel, esta instância perde o único indicador que condiciona nova tentativa. |
| Próxima inicialização | Com o mesmo CIDR, nova instância repete `route add`. A resposta “File exists” é aceita como sucesso, mas a flag continua falsa; o cleanup subsequente pula a rota. | Uma rota residual de uma remoção malsucedida pode ficar sem tracking através de reinícios sucessivos. Não foi observado um ciclo real de falha/restart. |
| Ordem do gateway | O NAT manager/tabela e regras de port-forward são inicializados antes da adição da rota. No shutdown, `net_setup.cleanup()` tenta remover a rota antes de `nat_driver.shutdown()` remover a tabela nftables. | Se a rota permanecer e a remoção da tabela NAT concluir, a rota pode continuar ativa sem as regras do gateway. A remoção efetiva da tabela e o resultado no kernel não foram observados. |
| Semântica da rota | A man page Linux `ip-route(8)` define a rota `local` como destino atribuído ao host, com pacotes em loopback e entrega local. O próprio comentário do código diz que destinos sem mapping são rejeitados pela cadeia `input` do NAT. | Sem essa tabela, tráfego destinado ao pool pode chegar à pilha local do host. Acessibilidade de qualquer serviço ainda depende do firewall restante, dos sockets em escuta e de outras políticas; não foi demonstrada. |
| Testes-fonte | O módulo de `net.rs` testa o latch `NdpLog`, não a execução de `ip`, a retenção da flag ou falha de cleanup da rota. A busca textual por `add_pool_route`, `route_added` e comandos locais de adição/remoção não encontrou cobertura específica em `testing/`. | O ciclo de falha/reinício não tem teste-fonte específico localizado. Nenhum teste foi executado. |

## Resultado e classificação

**Rota local residual sem tracking após falha de cleanup.** Uma instância que criou a rota pode falhar ao removê-la durante o shutdown; apesar do erro, zera `route_added`. Na próxima execução com o mesmo pool, `EEXIST` (“File exists”) vira sucesso sem marcar a rota para cleanup. Se isso ocorrer, reinícios não corrigem necessariamente o estado residual. Caso a tabela NAT seja removida, uma rota `local` que permaneça pode direcionar tráfego do prefixo do pool à pilha local do host.

O efeito encontrado é persistência condicional de estado local de rede e mudança potencial de entrega de pacotes. Não foi demonstrada exposição de serviço, bypass de firewall externo, exploração remota, nem rota residual em runtime. A condição requer falha local de remoção que preserve a rota; os controles do host estão fora do recorte.

Para correção, conservar estado de cleanup até confirmação de remoção ou ausência; não tratar a flag como concluída após erro. No start, verificar que uma rota já existente tem o tipo, prefixo, tabela e dispositivo esperados e definir política explícita de ownership/reconciliação, sem apagar automaticamente rota de terceiros. Introduzir executor substituível para testar remoção falha, restart com EEXIST, limpeza e preservação de rota externa.

## Limites e próximos passos

- Restrito à rota local do pool Linux do SHA indicado; configurações reais, firewalls do host e estado das tabelas não foram verificados.
- Sem build, testes, execução de `ip`/`nft`, inspeção de rotas ou tráfego.
- Revisar ownership/reconciliação da rota, estado após erro e cobertura automatizada de cleanup/restart.
- Matriz N/D, revisão humana, fallback e decisão de seleção continuam pendentes; gate A00 PENDENTE.
- Sem mudança de arquitetura; ADRs e snapshots mantidos.

## Fontes fixadas

- [Criação da rota e tratamento de “File exists”](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/net.rs#L62-L93)
- [Cleanup da rota e reset da flag após qualquer resultado](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/net.rs#L173-L193)
- [Criação do NAT, adição da rota e cleanup de falha de start](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/bin/fips-gateway.rs#L534-L563)
- [Ordem de cleanup no shutdown](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/bin/fips-gateway.rs#L838-L842)
- [Cleanup da tabela nftables](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/nat.rs#L444-L453)
- [Teste-fonte de `NdpLog`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/net.rs#L198-L289)
- [Linux man-pages: semântica de rota `local`](https://man7.org/linux/man-pages/man8/ip-route.8.html)
- [P121 — cleanup proxy NDP](A00-P121-FIPS-LINUX-GATEWAY-PROXY-NDP-CLEANUP-REVIEW-2026-12-12.md)
