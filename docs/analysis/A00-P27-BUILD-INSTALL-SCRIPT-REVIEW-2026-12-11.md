# A00 P27 — pré-revisão estática de build e instalação

Data: 11/12/2026

Estado: triagem preliminar; builds e instaladores não foram executados. A finalidade é localizar ações de build previsíveis e bloqueios de revisão, não declarar os perfis seguros para compilar/instalar.

## Contagem de scripts Cargo no perfil P25

A lista de pacotes selecionada por `cargo tree --target x86_64-unknown-linux-gnu --edges normal,build` foi cruzada com os alvos `custom-build` do catálogo `cargo metadata`. O arquivo-fonte de cada script listado existia no cache local consultado.

| Perfil | Pacotes do grafo | Alvos `custom-build` associados | Scripts que receberam leitura neste P27 |
|---|---:|---:|---|
| FIPS defaults | 304 | 44 | build script da raiz; triagem parcial do instalador systemd |
| Freenet defaults | 406 | 56 | build script da raiz e módulos; triagem parcial do instalador shell |
| rust-libp2p sem defaults + `noise,quic` | 205 | 28 | manifesto da facade; não há Cargo `build.rs` na raiz |

Essa contagem não é uma análise dos scripts. `custom-build` é um alvo registrado no pacote e a condição/plataforma específica de cada script não foi revalidada individualmente. Os scripts transitivos de registry continuam por revisar. Para libp2p, `libp2p/src/builder/phase/build.rs` é um módulo Rust da biblioteca, não script de build Cargo.

## FIPS

O `build.rs` da raiz chama `git rev-parse` e `git status --porcelain` para incorporar hash curto/estado sujo, lê `TARGET` e seletores de plataforma, e emite configurações/env para o compilador. No conteúdo lido não há download nem chamada de rede. O script depende do `git` disponível e lê estado da checkout; falha de git cai para valores vazios.

A triagem do instalador systemd mostra que ele exige root, cria o grupo `fips`, instala binários/configuração/unidades, pode parar serviços já ativos, recarrega/habilita serviços e prepara diretórios de configuração de firewall. O instalador não foi executado. Seu efeito é privilegiado e não pertence ao laboratório de build do código.

## Freenet

`crates/core/build.rs` e módulos locais registram proveniência/estado Git e validade do piso de compatibilidade de versão, configuram variáveis Cargo e preparam arquivos de recurso no Windows. A geração FlatBuffers descrita no arquivo não é automática. O caminho lido usa Git/local files e ferramentas nativas de recurso no alvo Windows; não foi localizado download nesse script. A compilação de dependências do perfil, inclusive Wasmtime/Cranelift e componentes nativos, continua sem revisão individual.

A triagem do `scripts/install.sh` encontrou download via HTTPS, verificação de SHA-256 e assinatura Ed25519 destacada. Porém, se não encontra OpenSSL 3 compatível, `verify_manifest_signature` emite avisos e retorna sucesso; o script segue apenas com o checksum do manifest baixado. Na instalação inicial, isso deixa o manifest sem autenticação criptográfica independente nesse ambiente. A URL de uso recomendada é `curl | sh`, então o próprio script é executado antes de qualquer verificação do artefato. O fluxo do updater Rust em P26 é diferente: exige a assinatura-set e falha fechado. Esta divergência é uma pendência concreta de supply chain/bootstrapping, não uma prova de exploração; falta decidir se o instalador deve abortar quando não pode verificar a assinatura.

A leitura do instalador shell foi parcial e não cobre todo o fluxo Linux/macOS/Windows, espelhos ou sincronização com o site. Não executar esse script como forma de instalar o comparador durante A00.

## rust-libp2p

O pacote facade consultado não declara script `build.rs` próprio. O perfil ainda seleciona 28 pacotes com alvo `custom-build`; o conteúdo desses scripts, incluindo bibliotecas criptográficas/nativas, não foi revisado. A fase de build do Swarm em `src/builder` não é execução de build-time. Instaladores e publicação de aplicações construídas com a biblioteca cabem ao consumidor e não foram analisados.

## Método, limites e continuação

A coleta usou apenas snapshots de `cargo metadata` e `cargo tree` já obtidos com `--offline --locked`, os três SHAs P0 e o alvo Linux x86-64. Foram lidos arquivos-fonte sem invocar cargo build, shell, Docker, comandos do sistema ou binários candidatos. Esta é uma triagem de raiz e de um instalador por candidato, não revisão de todos os 128 scripts transitivos nem de todos os pacotes de distribuição.

Antes de qualquer build upstream, ainda é necessário revisar scripts transitivos escolhidos por perfil, toolchains nativas, downloads/codegen e CI relevante, criar ambiente de laboratório descartável e registrar ferramentas/saídas. Instaladores privilegiados ficam fora dessa execução. A divergência do OpenSSL no bootstrap Freenet precisa de revisão humana e resposta do mantenedor antes de qualquer recomendação de uso do instalador.

Sem build, teste, instalação, benchmark ou mudança arquitetural. Nenhum código foi adotado; matriz N/D e gate A00 PENDENTE.

## Fontes upstream por SHA

- FIPS `f4a5b4a8e61e340e6be7551608109a5c399f8353`: [`build.rs`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/build.rs), [instalador systemd](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/packaging/systemd/install.sh).
- Freenet `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`: [`crates/core/build.rs`](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/build.rs), [bootstrap shell installer](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/scripts/install.sh#L391), [verificação do updater Rust](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/bin/commands/update.rs#L1333).
- rust-libp2p `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`: [manifest da facade](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/libp2p/Cargo.toml).
