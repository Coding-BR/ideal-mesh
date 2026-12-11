# A00 P39 — mapa de FFI transitiva no rust-libp2p

Data: 11/12/2026.

## Objetivo, escopo e aceite

Objetivo: converter a lacuna P38 em uma lista de caminhos FFI realmente incluídos no perfil P25 rust-libp2p, sem confundir presença no SBOM com auditoria de segurança.

Escopo: commits e grafo P25 fixados para rust-libp2p v0.57.1, sem defaults, features noise,quic, Linux x86_64 GNU. Foram cruzados arestas CycloneDX P25 com manifests fixados do rust-libp2p e crates registry nas versões do SBOM. A revisão de código foi amostral nas camadas de ponte; nenhum candidato, build, teste ou binário foi executado.

Aceite: traçar de Noise/QUIC até os crates FFI, registrar os pontos de fronteira de memória/concorrência que precisam de revisão e preservar o estado parcial.

## Caminhos confirmados

| Rota do perfil | Features/manifests | FFI transitiva incluída |
|---|---|---|
| Noise | libp2p-noise seleciona snow 0.10.0 com ring-resolver no alvo não WASM. | ring 0.17.14 está na rota do Noise e contém chamadas unsafe extern C em módulos AES/assembly. |
| QUIC | libp2p-quic seleciona quinn com rustls-aws-lc-rs e quinn-proto com ring. libp2p-tls seleciona rustls com aws-lc-rs, prefer-post-quantum e std. | A árvore P25 inclui ring e aws-lc-rs 1.18.1; aws-lc-rs puxa aws-lc-sys 0.45.0. Isso confirma que os dois sistemas criptográficos fazem parte do perfil selecionado, não que todos os algoritmos ou funções sejam invocados por qualquer sessão. |
| Rede do SO | libc 0.2.190 aparece em quinn-udp e em outras dependências do perfil. | O crate libc expõe bindings ao ABI do SO. O código P25 consulta raw_os_error/EINPROGRESS no TCP; esta rodada não revisou todas as chamadas libc transitivas. |

## Fronteiras observadas no código-fonte

- aws-lc-rs mantém objetos opacos de AWS-LC atrás de wrappers Rust e chama funções por ponteiros C. A leitura encontrou implementações unsafe Send/Sync em tipos como AeadCtx e tipos de chave; a justificativa completa de thread-safety, aliasing, lifetime e concorrência de cada tipo não foi auditada.
- aws-lc-sys seleciona bindings por alvo e inclui bindings gerados. A superfície raw gerada é extensa; esta rodada confirmou a camada e as versões, sem revisar símbolo por símbolo, contratos C, configuração de geração ou compatibilidade ABI.
- ring tem FFI explícita em ring/src/aead/aes/ffi.rs e blocos unsafe em código criptográfico. A amostra localiza a ponte; não demonstra correção de cada precondição, buffer ou rotina de assembly.
- A presença de libc e de wrappers seguros no caminho alto nível não elimina unsafe nas dependências. O sistema operacional, versão do compilador C, flags, assembly escolhido e provedor efetivamente invocado também não foram observados em build.

## Limites e decisão

Este mapa confirma que o perfil P25 combina as rotas Ring e AWS-LC via configurações declaradas nos manifests. Portanto, a leitura P38 do código próprio não representa a superfície FFI do perfil completo. As ocorrências unsafe são pontos de revisão, não vulnerabilidades confirmadas.

Ficam pendentes: rastrear chamadas específicas usadas no handshake Noise e no TLS/QUIC, revisar contratos dos wrappers C e unsafe Send/Sync, selecionar os símbolos e fontes nativas ligados para Linux x86_64 e analisar as chamadas de SO ativas. Nenhuma nota, veto, adoção ou escolha de provedor decorre deste inventário. Gate A00 permanece PENDENTE; não houve mudança de arquitetura ou interfaces.
