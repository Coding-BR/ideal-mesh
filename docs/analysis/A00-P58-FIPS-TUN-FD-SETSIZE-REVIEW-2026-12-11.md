# A00 P58 — limite de `FD_SETSIZE` no reader TUN do FIPS

Data: 11/12/2026.

## Objetivo, escopo e aceite

Objetivo: verificar os limites de descritores usados pelo reader TUN macOS/FreeBSD ao preparar `fd_set` e chamar `select`, seguindo a falha até o tratamento do thread.

Escopo: FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; `Cargo.lock` fixa `libc 0.2.189`, checksum `3eaf3ede3fee6db1a4c2ee091bf8a8b4dccdc6d17f656fb07896ee72867612f2`. Leitura estática de `src/upper/tun.rs`, `src/node/lifecycle/mod.rs`, `src/node/lifecycle/supervisor.rs` e do código `libc` 0.2.189 para BSD/Apple. Referências: [reader TUN](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/upper/tun.rs#L675-L740), [`fd_set` e `FD_SET` no libc fixado](https://github.com/rust-lang/libc/blob/0.2.189/src/unix/bsd/mod.rs#L67-L80), [implementação `FD_SET`](https://github.com/rust-lang/libc/blob/0.2.189/src/unix/bsd/mod.rs#L493-L500), [`FD_SETSIZE` Apple](https://github.com/rust-lang/libc/blob/0.2.189/src/unix/bsd/apple/mod.rs#L3186), [`FD_SETSIZE` FreeBSD](https://github.com/rust-lang/libc/blob/0.2.189/src/unix/bsd/freebsdlike/mod.rs#L1176), [wrapper do thread](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/lifecycle/mod.rs#L79-L91), [saída de child no supervisor](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/lifecycle/supervisor.rs#L600-L660). Não foram executados build, testes, link ou runtime Apple/FreeBSD.

Aceite: determinar o limite real do conjunto, se o call site valida os descritores e qual efeito a falha tem, sem confundir panic por indexação com escrita fora dos limites.

## Evidências

| Área | Evidência | Conclusão limitada |
|---|---|---|
| Alvo e dependência | O reader com `select` é compilado para macOS e FreeBSD. O FIPS fixa `libc 0.2.189`; no código dessa versão, Apple e FreeBSD definem `FD_SETSIZE = 1024`, e `fd_set` armazena exatamente os bits desse intervalo. | Os descritores válidos para esse `fd_set` são 0 a 1023, embora o tipo do descritor seja um inteiro e o processo possa ter outros limites definidos pelo ambiente. |
| Preparação de `select` | `run_tun_reader` calcula `nfds = max(tun_fd, shutdown_fd) + 1`, zera um `fd_set` local e chama `FD_SET` para os dois descritores sem compará-los a `FD_SETSIZE`. | O valor correto de `nfds` para `select` não aumenta o tamanho do `fd_set` local. |
| Comportamento de `FD_SET` | Na versão fixada, o helper converte `fd` para `usize` e indexa `fds_bits[fd / bits]`, sem guarda explícita. O array representa 1024 bits: no Apple, 32 elementos `i32`; em FreeBSD 64-bit, 16 elementos `i64`. A indexação normal de array em Rust verifica o limite e entra em panic se o índice não existir. [Semântica de indexação](https://doc.rust-lang.org/reference/expressions/array-expr.html) | Se qualquer descritor for `>= 1024`, o efeito esperado pelo código consultado é panic no helper, não acesso válido ao conjunto. Não foi demonstrada escrita fora dos limites. |
| Propagação | O reader é executado dentro de `report_thread`, que captura panic sob unwind e envia `Child::Tun`. O supervisor trata a saída em runtime como child encerrado, publica estado degradado para child opcional e não tem ação de reinício. | A condição pode deixar o reader TUN parado e degradar a função de túnel. O resultado depende do modo de panic e do estado do supervisor quando o evento é processado; nenhum runtime foi medido. |
| Condição ambiental | O FIPS não verifica no call site os descritores retornados para o TUN e o pipe. A ocorrência depende de o SO permitir descritores acima de 1023 e de os descritores livres de menor número já estarem ocupados. | É uma condição de disponibilidade dependente de limites e ocupação de FDs; não há evidência de que ela ocorra em instalações comuns, nem de gatilho remoto por pacote. |

## Resultado e classificação

**Lacuna de robustez/disponibilidade no caminho macOS/FreeBSD; sem corrupção de memória demonstrada.** Com um `tun_fd` ou `shutdown_fd` válido acima de 1023, o reader chama `libc::FD_SET` fora da faixa representada pelo `fd_set`. O helper `libc 0.2.189` indexa um array Rust fixo e pode entrar em panic. O reader é então reportado como `Child::Tun`; o supervisor não reinicia esse child em runtime. Não foi estabelecido se tal FD pode ser obtido em cada configuração de sistema ou se a ocorrência pode ser provocada remotamente.

Uma verificação explícita antes de `FD_SET` permitiria recusar a inicialização com erro claro. `poll` ou `kqueue` evitariam a limitação fixa de `select`; a escolha e a compatibilidade por SO exigem validação upstream.

## Relação com o Ideal Mesh e próximos passos

O ADR-0004 exige fronteiras de SO isoladas e justificadas. Para eventual adaptação, registrar os limites por plataforma, validar ambos os descritores antes da chamada ou usar uma interface de espera que aceite FDs altos; depois, provar comportamento com um descritor acima do limite em bancada Apple/FreeBSD. Este relatório não altera o FIPS upstream.

## Limites e decisão

- Análise estática do FIPS e da fonte exata da dependência travada; clone upstream permaneceu limpo.
- Sem build, testes, Miri, fuzzing ou execução macOS/FreeBSD.
- Sem CVSS, exploração remota confirmada, nota ou decisão de adoção. Revisão humana e Gate A00 continuam pendentes.
- Sem mudança de arquitetura: ADRs, snapshots e topologia mantidos.
