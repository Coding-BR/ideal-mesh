# A00 P119 — duplicação do FD writer TUN Linux do FIPS

Data: 12/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** revisar a fronteira própria FFI de duplicação e posse do FD TUN Linux, seguindo o `dup` até o writer em produção, o teardown e possíveis processos filhos.

**Escopo:** FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; `src/upper/tun.rs`, chamada em `src/node/lifecycle/mod.rs` e subprocessos no gateway Linux. Leitura estática e leitura de testes-fonte; nenhuma fonte upstream foi alterada. A criação e os ioctl internos da crate `tun` não foram auditados neste recorte. Sem build, teste, Miri, sanitizer, subprocesso ou tráfego.

**Riscos do método:** nenhum FD ou filho foi observado em runtime. A janela real entre duplicação e um `exec` depende do lifecycle/configuração. Não foi medida a política de permissões ou capacidades dos serviços consumidores.

**Interfaces e impacto:** `dup(2)`, `RawFd`, `File::from_raw_fd`, `TunDevice`, `TunWriter`, worker thread e TUN/TAP Linux. Sem mudança de arquitetura, protocolo ou contrato do Ideal Mesh.

**Aceite:** confirmar a propriedade do FD original e duplicado; seguir a flag close-on-exec e o uso em produção; distinguir acesso herdado condicional de corrupção de memória; limitar conclusões à fronteira própria examinada.

## Evidências

| Fronteira | Evidência estática | Conclusão limitada |
|---|---|---|
| Duplicação e ownership | `TunDevice::create_writer` obtém o FD emprestado de `tun::Device`, chama `libc::dup`, trata retorno negativo e entrega o novo FD a `File::from_raw_fd`. O `File` é movido ao `TunWriter`; o FD original permanece na posse de `TunDevice`. O lifecycle usa esse método em Linux e inicia o writer em thread própria. | Não foi encontrada dupla posse, fechamento duplo ou uso após fechamento na transferência revisada. `File` fecha o duplicado ao sair de escopo. |
| Close-on-exec | Linux `dup(2)` cria o descritor duplicado com `FD_CLOEXEC` desligado, independentemente da flag do descritor de origem. O código não usa `F_DUPFD_CLOEXEC` nem define `FD_CLOEXEC` depois. | O writer TUN mantém um FD sem close-on-exec enquanto ativo. Qualquer subprocesso executado pelo mesmo processo durante essa janela pode herdar o FD. |
| Alcance do FD | A documentação do kernel descreve cada FD TUN como acesso de userspace à fila de pacotes: `read` recebe pacotes IP da interface e `write` envia pacotes à pilha de rede. O FIPS tem comandos `ip` em `src/gateway/net.rs`; o gateway e o TUN podem coexistir no mesmo processo conforme configuração. | Um filho que herde o FD pode acessar o canal de pacotes enquanto o descritor estiver aberto. A revisão não observou um filho herdando/usando o FD nem confirmou coativação no deployment. É uma fronteira local condicional. |
| I/O Linux | O writer Linux usa `File::write_all(&packet)`; o `writev` com `iovec` é compilado apenas para macOS/FreeBSD. O reader Linux chama o `Read` seguro de `tun::Device`. | Não há ponteiro próprio passado a `writev` neste alvo; os contratos internos da dependência `tun` ficam fora do escopo. |
| Testes-fonte | Os testes existentes do arquivo cobrem caminhos de parsing, MSS e roteamento de pacotes; não foi encontrado teste de `create_writer`, `FD_CLOEXEC` ou herança em exec. Foram somente lidos. | A propriedade e o tratamento de erro do `dup` não têm cobertura de integração no arquivo; nenhum teste foi executado. |

## Resultado e classificação

**Herança potencial do FD TUN duplicado.** `dup` limpa `FD_CLOEXEC` no novo descriptor. Como esse FD é mantido pelo writer de produção e representa leitura/escrita da fila TUN, um subprocesso lançado enquanto o writer estiver ativo pode receber acesso a pacotes do túnel e manter a referência aberta além do lifecycle esperado do processo pai. O FIPS também possui comandos de sistema no gateway; a ocorrência depende da configuração e do momento do `exec`. Não foi demonstrado acionamento remoto, uso do descritor pelo helper nem impacto em deployment específico. Recomenda-se `fcntl(fd, F_DUPFD_CLOEXEC, 0)` ou mecanismo equivalente atômico.

No recorte próprio, a conversão para `File::from_raw_fd` consome corretamente a nova posse e não mostrou defeito de lifetime ou limite de memória. A abertura e os ioctl feitos internamente pela crate `tun` precisam de revisão separada para fechar essa fronteira transitiva.

## Limites e próximos passos

- Resultado limitado ao FD writer próprio do TUN Linux; macOS/FreeBSD usam caminhos distintos, inclusive `writev`, e não foram reavaliados aqui.
- Sem build, testes, Miri, sanitizer, execução de subprocesso, inspeção de `/proc/<pid>/fd` ou tráfego.
- Duplicar com close-on-exec atômico; se a superfície de `tun` continuar prioritária, revisar separadamente criação, ioctl e flags do FD original na versão exata da dependência fixada.
- Matriz N/D, revisão humana, fallback e decisão de seleção continuam pendentes; gate A00 PENDENTE.
- Sem mudança de arquitetura; ADRs e snapshots mantidos.

## Fontes fixadas

- [Duplicação própria no SHA auditado](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/upper/tun.rs#L442-L465)
- [Criação do writer e thread no lifecycle](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/lifecycle/mod.rs#L2030-L2111)
- [Subprocessos `ip` do gateway](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/net.rs#L72-L175)
- [Linux man-pages: `dup` desliga FD_CLOEXEC no novo descritor](https://man7.org/linux/man-pages/man2/dup.2.html)
- [Documentação do kernel Linux: leitura/escrita de pacotes pelo FD TUN](https://docs.kernel.org/networking/tuntap.html)
- [Rust `FromRawFd`: contrato de posse](https://doc.rust-lang.org/stable/std/os/fd/trait.FromRawFd.html)
- [P109 — inventário da superfície unsafe/FFI](A00-P109-FIPS-UNSAFE-FFI-SURFACE-INVENTORY-2026-12-12.md)
- [P118 — socket Ethernet AF_PACKET Linux](A00-P118-FIPS-LINUX-ETHERNET-SOCKET-REVIEW-2026-12-12.md)
