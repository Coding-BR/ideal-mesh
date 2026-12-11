# A00 P34 — inventário de subprocessos de build

Data: 11/12/2026.

## Escopo e método

Triagem estática dos scripts `custom-build` nos três perfis Linux P25. Para limitar o catálogo amplo de `cargo metadata`, os pacotes foram cruzados por nome/versão com as árvores `cargo tree` fixadas em P25. A reconstrução encontrou 44 alvos FIPS, 56 Freenet e 28 rust-libp2p. Foram procurados marcadores de criação de processo (`Command::new`, `Command::cargo`, `std::process::Command` e helpers visíveis) e cada ocorrência relevante foi lida no contexto do script. Nenhum subprocesso, script de build ou comando de candidato foi executado.

Fontes raiz fixadas: FIPS `f4a5b4a8e61e340e6be7551608109a5c399f8353`, Freenet `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac` e rust-libp2p `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`.

## Chamadas observadas

| Perfil | Subprocessos ou famílias encontrados | Condições e leitura estática |
|---|---|---|
| FIPS — 44 alvos | O build raiz consulta `git rev-parse HEAD` e `git status --porcelain`. Dependências sondam `rustc`; `getrandom`, `libc` e `rustix` respeitam `RUSTC_WRAPPER` quando definido. `tun 0.8.14` tem `cargo metadata` no ramo Windows. | As chamadas Git leem proveniência/estado local. Os probes de `libc` para `freebsd-version` e `emcc` pertencem a alvos diferentes do Linux P25. `ring 0.17.14` contém comandos ligados à geração de assembly em fontes de checkout, mas o pacote registry do perfil usa assembly pré-gerado (P29). O ramo Windows de `tun` não é ativo no perfil Linux; a relação com o alvo nativo Windows do FIPS está delimitada em P33. |
| Freenet — 56 alvos | O build raiz consulta `git rev-parse` e `git status`; Cranelift e Wasmtime consultam `git rev-parse`. `tikv-jemalloc-sys` chama `sh configure` e `make`; `cat`/`tail` servem para diagnóstico de logs. `freenet-stdlib 0.12.2` pode chamar `flatc` e `cargo fmt`. Dependências sondam `rustc` e podem encaminhar a chamada por `RUSTC_WRAPPER`. | Consultas Git são locais. A geração FlatBuffers só ocorre quando `FREENET_REGEN_FLATBUFFERS` está definido; o caminho valida a versão de `flatc` antes de gerar os bindings e formatá-los. `configure`/`make` usam fonte incluída na rota padrão já descrita em P29; o scanner não prova comportamento de cada ferramenta. `ring` usa assembly pré-gerado no pacote registry. Os probes de `libc` para FreeBSD/Emscripten não pertencem ao alvo Linux P25. |
| rust-libp2p — 28 alvos | `aws-lc-sys` centraliza chamadas em helper que recebe o executável como argumento e inclui probes para NASM, `clang-cl` e Bindgen. Também há sondas `rustc`/`RUSTC_WRAPPER`; `ring` contém caminho condicional de assembly. | A invocação dinâmica de AWS-LC depende de alvo, feature e disponibilidade/configuração de toolchain. No perfil Linux Noise+QUIC, P29 registrou `prebuilt-nasm`, sem features `bindgen` ou `fips`; o ramo NASM Windows não corresponde ao alvo Linux. O build pode selecionar compilação C via `cc` ou CMake. O pacote registry de `ring` usa assembly pré-gerado. |

P32 já registrou o caminho opcional `flatc`/`cargo fmt` do `freenet-stdlib`; P34 o confirma na interseção exata do perfil de 56 alvos. P33 descreve o `cargo metadata` de `tun`, que não integra o caminho Linux observado.

## Rede, determinismo e limites

P32 varreu clientes de rede e download direto; P34 leu os subprocessos localizados. A leitura combinada não encontrou execução de `git fetch`/`clone`, `curl`/`wget` ou downloader. As chamadas Git examinadas consultam estado ou revisão locais. Isso não demonstra que subprocessos herdem uma política offline, nem limita o comportamento de `RUSTC_WRAPPER`, PATH, CMake, `configure`, `make`, `flatc` ou outras ferramentas ao que está visível no script chamador.

Os caminhos `cargo metadata` de `tun` e `cargo fmt` de Freenet não passam explicitamente `--locked` ou `--offline`; o primeiro ainda é específico ao ramo Windows e o segundo depende de variável opt-in. Não observamos se qualquer deles consulta índices/remotos. A busca é lexical: macros, wrappers indiretos, código gerado, ferramentas nativas e caminhos de outras plataformas podem ficar fora dela. Cobertura fora dos três perfis Linux não foi inferida.

Próximo passo: antes de qualquer execução em laboratório, especificar ambiente com ferramentas e wrappers permitidos, host/alvo e política Cargo para processos filhos; registrar proveniência das ferramentas nativas. Sem build, teste, nota, adoção ou mudança arquitetural; gate A00 permanece PENDENTE.
