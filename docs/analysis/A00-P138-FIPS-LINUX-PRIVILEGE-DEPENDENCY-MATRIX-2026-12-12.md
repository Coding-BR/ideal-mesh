# A00 P138 — matriz de privilégios por serviço no Linux FIPS

Data: 12/12/2026.

## Objetivo e escopo

Revisar os requisitos de privilégio declarados por serviço/transporte Linux no FIPS v0.5.3, commit f4a5b4a8e61e340e6be7551608109a5c399f8353. Leitura estática de TUN, Ethernet, BLE, NAT/conntrack, rotas, sockets Unix, identidade persistente e logs. Nenhum daemon, usuário, capability, build, teste ou comando de rede foi executado.

## Matriz de dependências

| Serviço/recurso | Evidência no código/pacote | Requisito observado | Limite |
|---|---|---|---|
| fips — TUN | TunDevice::create usa tun::create e documenta CAP_NET_ADMIN. | O código documenta CAP_NET_ADMIN para criar/configurar TUN. | Alternativa por dispositivo delegado não foi confirmada na revisão do crate tun. |
| fips — Ethernet Linux | PacketSocket::open cria AF_PACKET/SOCK_DGRAM e informa quando CAP_NET_RAW falta. | Perfil que habilita Ethernet requer CAP_NET_RAW. | Condicional à configuração do transporte. |
| fips — BLE | O guia admite usuário no grupo bluetooth ou CAP_NET_ADMIN + CAP_NET_RAW. | O perfil BLE muda grupos/capabilities relevantes. | Guia não prova serviço não-root nem inventário completo do backend. |
| fips — identidade | A chave fica junto ao YAML em /etc/fips/fips.key; write_key_file aplica modo 0600. | Processo precisa ler e pode precisar criar/atualizar a chave. | ACL/propriedade com outra conta não foi validada. |
| fips — control socket | O código aplica 0770 ao socket, tenta o grupo fips e ajusta o pai gerenciado para 0750. O instalador prepara /run/fips como root:fips 0750. | A conta precisa bindar o socket e administrar seu diretório; grupo fips não tem escrita nesse modo. | A propriedade do RuntimeDirectory e o limite de confiança do grupo precisam ser revistos. |
| fips — logs | fips.service declara LogsDirectory=fips para capturas do profiler em /var/log/fips. | Processo grava ali quando a captura está habilitada. | Escrita por outra identidade não foi validada. |
| fips-gateway — NAT/conntrack | NAT usa Netlink; conntrack documenta CAP_NET_ADMIN e a inicialização do gateway sugere a mesma capability. | CAP_NET_ADMIN é requisito confirmado para as operações revisadas. | Lista completa de privilégios não foi estabelecida. |
| fips-gateway — rota/proxy NDP | gateway/net.rs invoca ip para adicionar/remover rota local e vizinho proxy. | Modificação da rede do host exige autoridade de rede no namespace. | Não se testou subprocesso ip sob usuário não-root. |
| fips-gateway — control socket | Socket fixo em /run/fips/gateway.sock; código descreve o gateway como root para NAT/conntrack. | O desenho usa a área runtime compartilhada e protegida pelo daemon. | Membros fips não podem escrever no diretório root:fips 0750; trocar identidade pode quebrar o bind ou ampliar acesso. |

Linux documenta CAP_NET_ADMIN para administração de interfaces, firewall/masquerading e rotas, e CAP_NET_RAW para sockets RAW/PACKET. Isso corrobora as mensagens do código, mas não prova que sejam as únicas capabilities de cada binário.

## Resultado e próximos passos

Os requisitos variam por perfil: TUN aponta para CAP_NET_ADMIN, Ethernet AF_PACKET para CAP_NET_RAW, BLE tem alternativa por grupo ou capabilities, e o gateway depende de CAP_NET_ADMIN para NAT/conntrack/rota. Esses dados ainda não formam uma lista mínima completa.

O caminho não depende apenas de capabilities: a chave persistente usa 0600 em /etc/fips; os sockets são agrupados em /run/fips; o gateway usa caminho fixo nessa área; e o pacote mantém o diretório root:fips 0750. O helper de bind também altera permissões do pai gerenciado. Uma simples troca de User= não basta: é preciso coordenar propriedade/acesso da chave existente e do diretório/socket runtime, preservando o limite do grupo fips. O código de configuração também descreve NAT/conntrack como exigindo root, enquanto o comentário da unidade nomeia CAP_NET_ADMIN; o mínimo efetivo não foi demonstrado.

Próximo passo: definir perfis separados por serviço e transporte, incluindo identidade/propriedade de arquivos e sockets, e validar no laboratório por combinação: TUN, Ethernet, BLE, persistência de chave, control socket, gateway, shutdown e restart. Não fixar uma lista mínima de capabilities antes dessa validação.

## Limites

- Nenhum serviço, usuário, grupo, capability ou filesystem foi criado/alterado; sem build, teste, Netlink, nftables, ip ou tráfego.
- Propriedade efetiva e ordem tmpfiles/systemd não foram reproduzidas; nenhum perfil não-root foi validado.
- P137 identifica unidades root sem bounding set; P138 mapeia dependências que tornam a redução de privilégios uma mudança coordenada.
- Matriz comparativa, revisão humana e gate A00 seguem pendentes.
- Sem mudança de arquitetura; ADRs e snapshots mantidos.

## Fontes fixadas

- [TUN e CAP_NET_ADMIN](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/upper/tun.rs#L280-L328)
- [Ethernet AF_PACKET e CAP_NET_RAW](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/ethernet/io_linux.rs#L16-L38)
- [BLE: grupo ou capabilities](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/packaging/systemd/README.install.md#L82-L100)
- [Caminho da chave](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/config/mod.rs#L59-L105) e [modo 0600](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551609a5c399f8353/src/config/mod.rs#L677-L693)
- [Política de socket](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551609a5c399f8353/src/utils/sockbind.rs#L32-L60) e [permissões do pai](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551609a5c399f8353/src/utils/sockbind.rs#L105-L128)
- [RuntimeDirectory](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551609a5c399f8353/packaging/systemd/fips.service#L19-L27) e [tmpfiles root:fips](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551609a5c399f8353/packaging/systemd/install.sh#L152-L160)
- [Control socket do gateway](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551609a5c399f8353/src/gateway/control.rs#L17-L26)
- [Conntrack](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551609a5c399f8353/src/gateway/conntrack.rs#L44-L55) e [rota/proxy NDP](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551609a5c399f8353/src/gateway/net.rs#L72-L124)
- [Linux capabilities](https://man7.org/linux/man-pages/man7/capabilities.7.html), [chmod](https://www.man7.org/linux/man-pages/man2/chmod.2.html) e [chown](https://man7.org/linux/man-pages/man2/fchown.2.html)
- [Configuração do cliente descreve root para NAT/conntrack](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/config/mod.rs#L519-L527) e [o unit nomeia CAP_NET_ADMIN](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/packaging/systemd/fips-gateway.service#L33-L37)
- [P137 — hardening systemd](A00-P137-FIPS-SYSTEMD-DAEMON-PRIVILEGE-REVIEW-2026-12-12.md)
