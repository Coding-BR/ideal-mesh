# A00 P38 — revisão estática de unsafe/FFI do rust-libp2p

Data: 11/12/2026.

## Objetivo, escopo e critério de aceite

Objetivo: verificar o uso explícito de unsafe/FFI no código próprio do rust-libp2p para o perfil primário P25, sem extrapolar para as dependências transitivas.

Escopo: repositório rust-libp2p v0.57.1 no commit fixado P25 2fed78f074af91e0c7440eedd08b8f898ad4a3fe; pacote facade libp2p, perfil sem defaults com noise,quic e alvo x86_64-unknown-linux-gnu. O commit do checkout de leitura foi conferido com git rev-parse. A análise foi lexical sobre os arquivos .rs versionados; nenhum build, teste ou código candidato foi executado.

Critério de aceite: localizar os marcadores explícitos, cruzar os caminhos cfg/features observados com o alvo P25, separar código de produção dos diretórios de benchmark e listar o que segue fora do escopo.

## Achados

- A busca em todos os arquivos Rust do checkout não encontrou bloco/função unsafe no código de runtime do perfil Linux noise,quic.
- Os blocos extern C encontrados estão em bindings de webtransport-websys e websocket-websys. O manifest facade os declara como dependências opcionais sob cfg(target_arch = wasm32); esse alvo não é o Linux x86_64 P25. A presença no repositório não demonstra compilação ou seleção para o perfil avaliado.
- Há uma ocorrência unsafe em swarm/benches/connection_handler.rs, em código de benchmark. P25 deriva uma árvore de dependências sem arestas dev, então esse arquivo não integra o perfil de runtime considerado.
- O transporte TCP consulta libc::EINPROGRESS por meio de raw_os_error; essas referências visíveis usam a API Rust segura. Não localizei declaração extern C no código de runtime TCP/QUIC/Noise do perfil.
- O SBOM P25 contém aws-lc-sys, ring e libc, além de quinn. Esta leitura não inspeciona os blocos unsafe, bindings gerados ou chamadas FFI internos dessas dependências. P29 cobre parte da superfície de build de AWS-LC, não a segurança dos bindings/runtime; ring e os demais componentes também requerem leituras próprias.

## Limites e efeito na ficha

O resultado reduz o escopo de risco observado no repositório principal: os bindings WebSys ficam no eixo WASM, e a ocorrência de benchmark não é runtime do perfil Linux auditado. Não é prova de segurança nem completa a avaliação FFI. A busca não expande macros ou cfgs em compilação e não lê o corpo das dependências da árvore P25; esses são limites explícitos, não resultados negativos.

Atualizar a ficha rust-libp2p com este recorte. Manter como pendente a inspeção das dependências nativas/transitivas ativas, bindings gerados, fluxos de entrada e revisão humana. Sem nota, aprovação ou adoção; gate A00 continua PENDENTE. Não houve mudança arquitetural ou de interface; nenhum snapshot novo é aplicável.
