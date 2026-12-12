# A00 P166 — limite de injeção local no parser Netlink do FIPS

- **Data:** 12/12/2026
- **Objetivo:** determinar se respostas analisadas pelo rustables no cleanup do FIPS podem vir de peer remoto ou de outro processo local.
- **Mudança:** rastreado NatManager::cleanup até Batch::send, recv_and_process e parse_nlmsg. O parser não obtém origem do remetente, não compara nlmsg_pid, avalia nlmsg_seq >= max_seq somente depois do parse e aceita NLMSG_DONE como retorno imediato; a janela de injeção coincide com o socket curto do cleanup. O caminho de cleanup alcança os casts de nlmsghdr e, conforme o tipo, nlmsgerr/nfgenmsg; callback None evita desserialização de atributos.
- **Limite de privilégio:** no código Linux padrão consultado, nfnetlink deixa cfg.flags em zero; a camada Netlink exige CAP_NET_ADMIN para userspace enviar unicast a um port ID não zero quando NONROOT_SEND não está habilitado. A entrega depende ainda do mesmo network namespace e do port ID do socket. Peer remoto FIPS não foi ligado a essa interface.
- **Pins/evidência:** FIPS v0.5.3 commit f4a5b4a8e61e340e6be7551608109a5c399f8353; rustables 0.8.8, checksum SHA-256 9dcec6ec717f4e94e85d1a576e9ed696d933f4a89aff3d33d8363703ac97bc7d, VCS 81e36090615defa5832847dcc54c63c008bc5c2e; código Linux master consultado como referência, pois o pin do kernel/deployment não está definido.
- **Efeito e limites:** restringe P57/P112 a soundness/alinhamento estáticos com possibilidade de entrada local privilegiada sob a configuração consultada; não demonstra exploração, UB, crash ou elevação de privilégio. P148 continua independente.
- **Verificação:** leitura estática dos call sites, parser e testes de serialização; nenhum build, teste, Miri, sanitizer, syscall, injeção Netlink ou firewall executado.
- **Decisão:** sem seleção, integração, mudança de dependência ou nota; matriz A00 permanece N/D.
- **Arquitetura e snapshots:** sem mudança; ADRs e snapshots mantidos.
