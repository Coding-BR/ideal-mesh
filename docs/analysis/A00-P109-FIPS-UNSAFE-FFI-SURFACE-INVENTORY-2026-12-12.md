# A00 P109 — inventário `unsafe`/FFI do FIPS

Data: 12/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** delimitar a superfície própria `unsafe`/FFI do FIPS e transformar a lacuna geral apontada em P55 numa sequência de revisões por fronteira.

**Escopo:** FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`, pacote `fips-mesh`, perfil de dependências Linux x86_64 com defaults e alvo `x86_64-unknown-linux-gnu` de P25. Revisão lexical somente dos arquivos Rust versionados; foco de priorização nas fontes próprias de transporte, gateway, TUN/DNS e IPC. Nenhuma fonte upstream foi alterada. Não houve build, teste, benchmark, Miri, sanitizer ou execução.

**Riscos do método:** a busca lexical não resolve `cfg`, features nem macros; conta trechos de teste e plataformas inativas e pode encontrar comentários. Também não encontra, por si só, operações inseguras escondidas em dependências ou wrappers seguros.

**Interfaces cobertas pelo mapa:** chamadas ao SO, buffers e estruturas C, descritores, transporte UDP/Ethernet, TUN/DNS, gateway, IPC local e wrappers criptográficos. O relatório não altera a arquitetura nem os contratos do Ideal Mesh.

**Aceite:** fixar SHA e perfil; registrar dimensões e limites da busca; apontar os módulos prioritários e conectar os exames profundos já feitos sem declarar a revisão completa.

## Método e inventário

O checkout temporário foi fixado no SHA auditado. A busca `git grep -n -E 'unsafe|extern "(C|system|cdecl|fastcall)' <sha> -- '*.rs'` encontrou:

| Recorte | Resultado da busca lexical |
|---|---:|
| Arquivos `src/**/*.rs` | 273 linhas correspondentes em 37 arquivos |
| Fora de `src/` | 10 linhas: 9 em `benches/routing_next_hop.rs` e 1 em `examples/native-surface.rs` |
| Declarações explícitas de ABI em `src/` | Uma `unsafe extern "C"`, em `src/transport/udp/io/macos.rs`, para `recvmsg_x` |
| `unsafe impl` em `src/` | Nenhuma correspondência |

As 273 linhas não são 273 blocos ativos nem 273 falhas. O inventário inclui testes em `src/**/tests`, módulos inline `cfg(test)` e fontes específicas de macOS/Windows/FreeBSD, embora o perfil de dependências escolhido para P25 seja Linux x86_64. `Cargo.toml` declara `default = []`; a contagem não prova quais módulos ficam alcançáveis após expansão de `cfg` nem quais símbolos entram em cada binário. A busca também não substitui análise de aliasing, validade, alinhamento, limites, ownership, concorrência ou ABI.

### Fronteiras a revisar por módulo

| Grupo | Fontes próprias mapeadas | Contratos que a próxima leitura deve seguir |
|---|---|---|
| Datagramas e batches | `src/transport/udp/io/linux.rs`; `src/transport/udp/io/connected/drain.rs`, `fd.rs`, `socket.rs`; `src/node/encrypt_worker.rs` | validade e duração de `iovec`/`msghdr`, retorno de syscalls, limites de lote e buffers de controle |
| Ethernet e gateway | `src/transport/ethernet/io_linux.rs`; `src/gateway/nat.rs`, `state.rs` | criação/posse de sockets e FDs, layouts/casts Netlink, comprimentos e alinhamento |
| Interface TUN e DNS | `src/upper/tun.rs`, `src/upper/dns.rs` | buffers de leitura/escrita, `writev`, mensagens auxiliares e conversão de estruturas do SO |
| IPC local | `src/native/seqpacket.rs`, `fdpass.rs`, `client/mod.rs`, `dgram_probe.rs` | `SCM_RIGHTS`, propriedade única de FDs, limites de control buffer, ponteiros/comprimentos e janelas de `CLOEXEC` |
| Configuração e permissões | `src/config/mod.rs`; `src/utils/sockbind.rs`, `sockperm.rs` | chamadas de identidade/grupo, validade de ponteiros retornados e efeitos globais de permissões |

Essa tabela é uma fila de revisão, não afirma que os contratos estejam errados ou seguros. O alvo Linux continua prioritário porque P25 e P35 o definem como primeiro perfil; a presença de fonte de outra plataforma na busca não a torna parte desse alvo.

## Relação com revisões existentes

- [P55 — FFI Darwin](A00-P55-FIPS-UNSAFE-FFI-DARWIN-REVIEW-2026-12-11.md) aprofundou `recvmsg_x`: syscall privada do XNU, ponteiro declarado `const` apesar de o kernel escrever saída e ausência de validação de `count` no wrapper antes da indexação. São discrepâncias de contrato/robustez, sem reprodução.
- [P56 — wrappers criptográficos](A00-P56-FIPS-CRYPTO-FFI-DISPATCH-REVIEW-2026-12-11.md) confirmou que o callback ECDH escreve 64 bytes no buffer de 64 bytes oferecido; a menção a AVX-512 diverge do dispatch Ring 0.17.14 consultado.
- [P57 — `rustables`/Netlink](A00-P57-FIPS-RUSTABLES-NETLINK-ALIGNMENT-REVIEW-2026-12-11.md) encontrou casts `unsafe` de buffers de bytes para referências C sem validação da base; UB permanece condicional e não reproduzido no perfil.
- [P58 — `FD_SETSIZE`](A00-P58-FIPS-TUN-FD-SETSIZE-REVIEW-2026-12-11.md) cobre o reader TUN macOS/FreeBSD e o risco condicional de panic para FDs acima de 1023.

P109 não reabre esses exames nem confirma uma vulnerabilidade nova. O material detalhado cobre recortes, não todos os blocos próprios listados ou todos os bindings, assembly e códigos nativos das dependências.

## Resultado, limites e próximos passos

**Resultado:** inventário lexical por commit e mapa de fronteiras. A lacuna mudou de “superfície ainda sem inventário” para “superfície indexada, com revisão integral de contratos ainda pendente”. Nenhuma classe de risco é considerada encerrada e nenhuma adoção é recomendada.

Próxima revisão estática recomendada: começar pelos caminhos Linux de gateway/Netlink e buffers de DNS/transportes, registrando cada invariável por chamada e vinculando-a ao chamador. Depois, fechar IPC/FD passing e seguir os símbolos nativos efetivamente alcançados em `libc`, `rustables`, `secp256k1-sys` e `ring`. Separar sempre código próprio, dependência, plataforma e perfil.

- Fonte fixada e limpa no checkout temporário; nenhuma instrução upstream foi executada.
- Não houve build, teste, Miri, sanitizer, benchmark ou reprodução em qualquer alvo.
- O inventário não cobre integralmente dependências transitivas, assembly, símbolos linkados nem todos os perfis/targets.
- Matriz continua N/D, revisão humana e decisão com fallback pendentes; gate A00 permanece PENDENTE.
- Sem mudança arquitetural: snapshots e ADRs mantidos.

## Fontes fixadas

- [Manifest do pacote no commit auditado](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/Cargo.toml)
- [UDP Linux](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/udp/io/linux.rs)
- [Passagem de descritores](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/native/fdpass.rs)
- [Gateway e Netlink](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/nat.rs)
