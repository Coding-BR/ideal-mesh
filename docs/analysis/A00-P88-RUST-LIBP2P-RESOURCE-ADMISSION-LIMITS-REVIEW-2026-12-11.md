# A00 P88 — limites de recursos do rust-libp2p

Data: 11/12/2026.

## Objetivo e escopo

Verificar os limites de conexão e o comportamento do limitador opcional por memória no rust-libp2p v0.57.1, commit `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`. A análise cobre apenas o admission control das duas behaviours; não mede consumo real nem substitui uma política de recursos do aplicativo. Sem build, testes ou runtime.

Referências: [reexportação das behaviours e feature gate](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/libp2p/src/lib.rs#L43-L77), [feature opcional de memória](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/libp2p/Cargo.toml#L13-L76), [connection-limits exige composição no comportamento da aplicação](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/misc/connection-limits/src/lib.rs#L20-L48), [campos default `None` e `check_limit` converte ausência em `u32::MAX`](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/misc/connection-limits/src/lib.rs#L119-L123) e [tipos/configuradores de limite](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/misc/connection-limits/src/lib.rs#L209-L267), [memory-connection-limits exige composição explícita](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/misc/memory-connection-limits/src/lib.rs#L20-L60), [inicialização, amostragem e falha de refresh](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/misc/memory-connection-limits/src/lib.rs#L78-L143), [hooks de admissão](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/misc/memory-connection-limits/src/lib.rs#L146-L178), [perfil P25 Noise+QUIC sem defaults](A00-P25-CARGO-SBOM-SNAPSHOTS-2026-12-11.md).

## Evidências

- `libp2p::connection_limits` é reexportado, mas sua `Behaviour` só aplica limites quando a aplicação a compõe no `NetworkBehaviour`. `ConnectionLimits` deriva `Default` com todos os campos `Option<u32>` em `None`; `check_limit` transforma `None` em `u32::MAX`. Sem valores explícitos e a composição dessa behaviour, essa camada não impõe cotas de conexões por peer, direção, total ou pendências.
- `memory-connection-limits` é uma feature opcional da facade. A documentação do crate também exige adicioná-la ao comportamento da aplicação; no perfil P25 `--no-default-features --features noise,quic`, ela não foi habilitada.
- O limitador de memória lê `memory_stats::memory_stats().physical_mem` na construção e atualiza a leitura quando ela passa de 100 ms. Se a leitura inicial for `None`, `unwrap_or_default()` inicia o contador em zero. Se um refresh falhar, o código emite warning e mantém o último valor, sem falhar fechado nem atualizar `last_refreshed`.
- A checagem ocorre em `handle_pending_inbound_connection` e `handle_pending_outbound_connection`. Ela nega novas tentativas quando a amostra observada excede `max_allowed_bytes`; não reserva orçamento por tentativa, não limita a memória de cada conexão e não remove conexões já estabelecidas quando o processo ultrapassa o threshold.
- O código permite que múltiplas admissões usem a mesma amostra válida durante a janela de 100 ms. Se o uso crescer entre amostras ou a leitura continuar indisponível, a proteção pode admitir conexões acima do valor configurado. Essa consequência é condicional; não foi reproduzida.

## Resultado e alcance

**Os limites de conexão e de memória são capacidades opcionais de composição, não limites globais automáticos do Swarm.** O plugin de memória é um admission guard baseado em amostras do processo. A falha inicial pode deixar o valor cacheado em zero; falhas posteriores preservam a última leitura. Mesmo no caminho normal, a janela de amostragem e a ausência de reserva/evicção impedem tratá-lo como teto rígido de memória.

O resultado não indica bypass de autenticação ou vulnerabilidade no perfil P25: a feature de memória não faz parte desse perfil, e o comportamento documentado exige que a aplicação o componha. O ponto é uma lacuna de integração para perfis que precisem de limites verificáveis, especialmente dispositivos com orçamento pequeno. Não foram executados build, testes, benchmark ou runtime.

## Recomendação para eventual integração

Compor `connection_limits::Behaviour` com valores explícitos para pending inbound por origem, pending outbound e conexões estabelecidas por direção, total e peer. Usar `memory_connection_limits::Behaviour` como sinal de admissão best-effort; se o produto depender do threshold para segurança ou estabilidade, definir comportamento explícito para estatística indisponível e aplicar limites do SO/processo para o teto rígido. Nenhuma dependência ou código upstream foi alterado.