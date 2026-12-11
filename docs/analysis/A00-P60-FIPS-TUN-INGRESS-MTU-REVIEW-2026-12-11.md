# A00 P60 — limite de MTU no ingresso ao TUN FIPS

Data: 11/12/2026.

## Objetivo, escopo e aceite

Objetivo: seguir `DataPacket` recebido até o writer TUN, verificar a conversão do comprimento IPv6 e comparar o tamanho entregue com o MTU local da interface.

Escopo: leitura estática do FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`, com foco no transporte TCP/Linux, no caminho comum de sessão e nos writers TUN. Foram conferidos os limites FMP/FSP e a configuração TUN. Aceite: determinar se o `as u16` pode truncar nesse caminho e se o programa limita pacotes recebidos ao `tun.mtu` antes da escrita. Não foram executados build, testes ou runtime.

Referências: [validação de tamanho do FMP](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/proto/fmp/wire.rs#L220-L265), [limite de framing TCP](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/framing.rs#L112-L148), [descriptografia e despacho da sessão](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/session.rs#L545-L740), [descompressor IPv6](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/upper/ipv6_shim.rs#L68-L100), [configuração de MTU do TUN](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/upper/config.rs#L10-L133), [criação e writer TUN](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/upper/tun.rs#L281-L600), [MTU TCP padrão](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/config/transport.rs#L356-L429), [MTU mínimo e teto IPv6 do Node](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/mod.rs#L1644-L1680), [overhead IPv6 do FIPS](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/upper/icmp.rs#L91-L138).

## Evidências

| Área | Evidência | Conclusão limitada |
|---|---|---|
| Autenticação | O caminho exige sessão estabelecida, passa por `fsp_trial_decrypt` e só então trata `DataPacket`; para a porta IPv6, descomprime e chama `tun_tx.send(packet)`. | O produtor dessa fronteira é um peer com sessão autenticada. A revisão não determina a política ACL/admissão escolhida pelo operador. |
| Campo de comprimento IPv6 | No caminho TCP, `read_fmp_packet` rejeita payload FMP acima de `mtu - 32`; o MTU do transporte é `u16`. O plaintext FSP autenticado contém cabeçalho interno, cabeçalho de porta e shim antes do payload IPv6 superior. | Para os frames aceitos pelo caminho TCP revisto, `upper_len` fica abaixo do limite do campo IPv6 de 16 bits. Não foi encontrada truncagem no cast `(upper_len as u16)` nesse caminho. A revisão não estende essa conclusão a chamadas isoladas do descompressor com slices arbitrários. |
| MTU da interface | `TunConfig::mtu()` usa 1280 por padrão e `TunDevice::create` aplica o valor ao TUN Linux/macOS/FreeBSD. O writer criado não guarda esse MTU. | O limite configurado da interface não acompanha o pacote até a fronteira de saída mesh→TUN. |
| Transporte maior que TUN | Com TCP como único transporte ativo, o MTU TCP padrão é 1400 e o overhead IPv6 documentado é 77 bytes, permitindo pacote interno de até 1323 bytes na conta global. `tun.mtu` permanece configurável separadamente e defaulta a 1280. Um peer com TUN configurado para 1323 bytes pode, portanto, enviar pacote autenticado maior que 1280 por TCP; o framing TCP aceita até o MTU de transporte. | Existe uma combinação concreta de configuração em que o pacote passa pela sessão/framing mas excede o MTU da interface local. A condição exige peer autenticado e MTUs assimétricos. |
| Escrita TUN | No Unix, `TunWriter` faz clamp de MSS TCP e então chama `writev` (macOS/FreeBSD) ou `write_all` (Linux), sem comparação com o MTU da interface. No writer Windows há verificação de conversão para `u16`, mas não comparação com `tun.mtu`. | O FIPS entrega a decisão à API/SO TUN; se a plataforma rejeitar o pacote por MTU, o código Unix registra o erro de escrita. A resposta efetiva do kernel não foi observada. |

## Resultado e classificação

**Lacuna condicional de validação de MTU no ingresso mesh→TUN.** O writer aplica MTU para calcular o MSS TCP, mas não verifica o tamanho total do pacote IPv6 recebido contra o MTU configurado na interface. Como a interface e os transports usam limites independentes, um peer autenticado em caminho TCP com MTU maior pode entregar pacote que ultrapassa o `tun.mtu` local. O programa tenta escrevê-lo no TUN; rejeição, descarte ou tratamento posterior depende do SO.

O efeito confirmado estaticamente é a ausência do limite no FIPS antes da escrita. Não foi reproduzido descarte, erro de kernel, perda de conectividade ou amplificação de logs; não há evidência de corrupção de memória nem de acesso por remetente não autenticado. Não foi atribuída severidade CVSS.

O cast IPv6 observado na mesma trilha não é classificado como achado: os limites do framing TCP e os cabeçalhos internos deixam `upper_len` abaixo de `u16::MAX` no caminho examinado.

Sugestão para upstream: manter o MTU local junto do writer e aplicar uma política explícita antes da escrita — por exemplo, rejeitar pacotes acima do MTU com métrica/controle de log, ou fornecer tratamento de MTU adequado ao protocolo. Revisar separadamente os limites de cada transporte/datagrama.

## Relação com o Ideal Mesh e próximos passos

O ADR-0004 exige fronteiras de rede verificáveis e tratamento explícito de limites entre transportes e SO. Na futura integração, o tamanho máximo aceito no ingresso deve ser coerente com o MTU da interface TUN local e com a política de resposta para pacote acima do limite.

## Limites e decisão

- Revisão estática do commit FIPS indicado; nenhuma alteração upstream.
- Sem build, testes, fuzzing, benchmark ou runtime; sem verificação do comportamento de kernel em Linux, macOS, FreeBSD ou Windows.
- O cast de comprimento foi analisado no caminho TCP descrito; outras implementações de transporte não foram provadas por esta ficha.
- Sem mudança de arquitetura: ADRs, snapshots e topologia mantidos.
