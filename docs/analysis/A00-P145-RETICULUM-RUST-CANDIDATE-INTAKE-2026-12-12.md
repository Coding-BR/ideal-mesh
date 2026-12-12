# A00 P145 — triagem de implementações Reticulum em Rust

Data da consulta: 12/12/2026.

## Objetivo e escopo

Atualizar o inventário de alternativas Rust para Reticulum a partir das fontes públicas e dos manifests/README/licenças nos commits indicados. É intake documental, não auditoria de código, equivalência de protocolo, licença ou segurança. Nenhum binário, script, build ou teste foi executado.

## Fontes fixadas

| Projeto | Tag / SHA consultado | Metadados observados | Estado declarado na fonte |
|---|---|---|---|
| [Rusticulum — jrl290/Reticulum-rust](https://github.com/jrl290/Reticulum-rust/tree/d38cbbfb34320837d0136e4af8bf451a49c13133) | HEAD `d38cbbfb34320837d0136e4af8bf451a49c13133` | pacote `reticulum_rust 0.1.0`, edition 2021; LICENSE “Reticulum License”; não achei `Cargo.lock`, `rust-toolchain.toml` nem workflow CI nesse checkout | README diz WIP, API instável, refatoração ativa e que o projeto não é oferecido como alternativa ao Reticulum; recomenda a implementação de referência |
| [rsReticulum — ratspeak/rsReticulum](https://github.com/ratspeak/rsReticulum/tree/e4179f5f0b54bc6456ce0a6f827b7a91cfe4b0e0) | tag `v1.5.4` aponta para HEAD `e4179f5f0b54bc6456ce0a6f827b7a91cfe4b0e0` | workspace com 11 crates; edition 2024, MSRV declarado 1.89, `Cargo.lock`, `license-file = "LICENSE"`, CI | README o classifica como experimental e diz que acompanha o comportamento de fio da referência; declara Reticulum License |
| [Reticulum-rs — BeechatNetworkSystemsLtd/Reticulum-rs](https://github.com/BeechatNetworkSystemsLtd/Reticulum-rs/tree/bd885f42f34d9c8f4fc132fed91e9dca4e211fe4) | branch `main`, HEAD `bd885f42f34d9c8f4fc132fed91e9dca4e211fe4` | pacote `reticulum 0.1.0`, edition 2021; workspace inclui `reticulum-core` e daemon edition 2024; `Cargo.lock`, CI; manifest/arquivo declaram MIT | README anuncia TCP, serial e Kaonic, e conversão de configuração Python para TOML; claims e compatibilidade não foram verificados |
| [rns-rs — lelloman/rns-rs](https://github.com/lelloman/rns-rs/tree/61d35c4da50a95753eef6a5a1cfb9cb51bd42813) | branch `master`, HEAD `61d35c4da50a95753eef6a5a1cfb9cb51bd42813` | workspace `0.4.1`, edition 2021, `license-file = "LICENSE"`, `Cargo.lock`, toolchain 1.96.0, CI | README declara baseline Reticulum 1.6.2, vetores de conformidade e interop Python/Rust; afirma que `rns-core`/transporte compila sem `std` e cita ARMv7, Android e ESP32. São declarações do projeto, não validação independente |

Os SHAs foram consultados por `git ls-remote` e os checkouts temporários estavam limpos. Para `rsReticulum`, o objeto da tag anotada `v1.5.4` e o HEAD resolvem ao mesmo commit. Não tratei contagem de estrelas, commits ou declarações de maturidade como evidência de segurança ou interoperabilidade.

## Efeito no inventário e na decisão

O inventário passa de 19 para 22 projetos: entram `rsReticulum`, `Reticulum-rs` e `rns-rs`; o registro de jrl290 permanece como referência exploratória, mas passa de P0 candidato para P2/ref porque o próprio README diz que não é oferecido para adoção externa. Isso não encerra a cobertura de Reticulum nem escolhe um port. Os três novos projetos continuam candidatos sem pontuação.

Há uma questão de licença/proveniência que exige revisão especializada: três ports declaram a Reticulum License, com condições específicas; `Reticulum-rs` declara MIT apesar de apresentar-se como implementação do Reticulum. O intake não conclui incompatibilidade, violação ou permissão de relicenciamento. Confirmar origem de cada arquivo, titularidade, obrigações e compatibilidade com os módulos pretendidos do Ideal Mesh antes de qualquer adoção.

`rsReticulum` e `rns-rs` têm mais evidência de processo na fonte — release/versionamento, lockfile e documentação de baseline/interop — mas isso apenas justifica priorizar a leitura comparativa de protocolo e cadeia de build. `rns-rs` fixa toolchain 1.96.0 no arquivo consultado; `rsReticulum` declara MSRV 1.89, edição 2024 e estado experimental. O pin dessas fontes não altera a prioridade normativa FIPS/Freenet do A00.

Nenhuma alternativa foi compilada, testada, conectada à implementação Python, avaliada em hardware, analisada em `unsafe`/FFI ou pontuada. O workspace Ideal Mesh continua sem dependência ou núcleo Reticulum; não houve integração, alteração de arquitetura, ADR ou snapshot. A matriz permanece N/D e o gate A00 pendente.

## Próximas verificações

- Comparar wire behavior com a referência Python, incluindo vetores, identidade, announce/path, links, recursos, persistência e interfaces; conferir a baseline upstream declarada contra um SHA oficial.
- Ler por completo manifests, scripts/CI, features, grafo de dependências, licença por arquivo, atualização, daemon/control plane, bootstrap, segurança de chaves, `unsafe` e FFI em um candidato priorizado.
- Revisar a compatibilidade e os deveres de licença com responsável humano; executar interop/build/testes e benchmarks somente no laboratório A00, após a revisão dos scripts e com aprovação adequada.
