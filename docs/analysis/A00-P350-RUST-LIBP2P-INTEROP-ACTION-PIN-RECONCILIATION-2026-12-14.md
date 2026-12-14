# A00 P350 — pin da ação de interop rust-libp2p e matriz esperada

Data: 14/12/2026. **Revisão read-only do run público #15447 e das fontes fixadas; nenhum workflow, teste, build, imagem ou script foi executado nesta análise.**

## Objetivo e escopo

Resolver qual commit de libp2p/test-plans foi preparado pelo run histórico do rust-libp2p v0.57.1 e verificar se os jobs produziram resultados de interop para o perfil Noise+QUIC. O escopo é o commit candidato 2fed78f074af91e0c7440eedd08b8f898ad4a3fe, o run Actions 38812671667, os dois jobs de transporte e o source do test plan baixado por eles.

## O que os logs comprovam

Embora o workflow do candidato referencie run-transport-interop-test@master, os logs de ambos os jobs registram que a ação foi baixada do commit f5a4177001670e956befacc63c3fc97ab8d0a44e. O action.yml desse commit tem blob SHA 2e1bf25a233f1328c1bf1d5de7b15a56fc5bea56. Portanto, a fonte usada para preparar esta execução histórica é recuperável; a referência móvel no workflow continua sem pin para execuções futuras.

| Job | Preparação da imagem | Passo de teste | Resultado observado |
| --- | --- | --- | --- |
| Chromium, job 116689512311 | Falha em cargo chef prepare: o parser informa variante de edição 2024 desconhecida; aceita 2015, 2018 e 2021 | Run chromium tests: skipped | Nenhum teste de transporte executado |
| Native, job 116689512614 | Falha em cargo chef prepare ao analisar core/Cargo.toml; Cargo 1.84.0 informa que edition2024 ainda exige feature instável | Run native tests: skipped | Nenhum teste de transporte executado |

O job separado de hole-punch é outra suite e não substitui estes dois passos. A conclusão de P300 de que os testes Noise+QUIC não chegaram a iniciar permanece correta.

## Matriz que a fonte pinada selecionaria

A ação pinada executa npm ci e, depois, npm run test com um filtro de nome e um arquivo JSON extra. O gerador em transport-interop/src/generator.ts constrói nomes a partir dos recursos compartilhados por pares e aplica o filtro como substring. Para o sabor native, o arquivo extra do commit candidato define o ID native-rust-libp2p-head; o arquivo versionsInput.json do commit f5a4177 contém 24 versões base.

A matriz abaixo foi reconstruída estaticamente a partir do algoritmo e dos dois arquivos JSON. O gerador, Node, npm, Docker e os testes não foram executados. A contagem descreve os casos que a fonte tentaria selecionar se o passo fosse alcançado; não é resultado do run.

| Transporte e combinação que o gerador compara | Casos filtrados esperados |
| --- | ---: |
| TCP + Noise + mplex | 23 |
| TCP + Noise + yamux | 31 |
| TCP + TLS + mplex | 13 |
| TCP + TLS + yamux | 19 |
| WebSocket + Noise + mplex | 23 |
| WebSocket + Noise + yamux | 29 |
| WebSocket + TLS + mplex | 13 |
| WebSocket + TLS + yamux | 19 |
| QUIC v1, transporte standalone | 23 |
| WebRTC direct, transporte standalone | 23 |
| **Total estático** | **216** |

Dos 216 specs esperados, 10 são pares do candidato consigo mesmo e 206 envolvem outro ID de implementação. O gerador classifica quic-v1 e webrtc-direct como transportes standalone: não combina esses casos com as listas de secure channel e muxer. Assim, os 23 casos QUIC não demonstram Noise sobre QUIC. TCP e WebSocket vêm do arquivo de capacidades do harness, que é mais amplo que o perfil P25 com apenas Noise+QUIC; esses casos também não validam automaticamente o perfil mínimo escolhido.

## Consequência para P292 e P35

O SHA f5a4177 fecha a proveniência do código externo usado para preparar o run de 15/10/2026, mas os dois jobs de transporte produziram zero casos executados. A matriz de 216 é uma reconstrução da seleção potencial, não uma execução nem evidência de interoperabilidade. P292-LIB-03 permanece aberto.

Para um recibo futuro, fixar o commit do test plan, registrar a versão efetiva de Node (o action.yml usa lts/*), o lock npm, os inputs JSON e a lista de pares gerada. Atualizar a imagem de interop para um toolchain Cargo que aceite os manifests edition 2024 e repetir os jobs; guardar resultado por par e distinguir QUIC v1 de Noise sobre TCP/WebSocket. Continuam obrigatórios peers independentes e uma bancada aprovada em P35, sem inferir egress bloqueado a partir deste CI hospedado.

Nenhum teste, imagem ou script de candidato foi executado localmente. Não houve escolha de transporte, nota, alteração de arquitetura, código ou dependência. P35 e Gate A00 permanecem pendentes.

O diagnóstico específico dos dois erros de imagem (parser do `cargo-chef` Chromium e Cargo 1.84.0 native) foi detalhado no [P351](A00-P351-RUST-LIBP2P-INTEROP-EDITION-2024-IMAGE-FAILURE-ROOT-CAUSE-2026-12-14.md).

## Fontes

- [Workflow do candidato no pin](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/.github/workflows/interop-test.yml)
- [Log do job Chromium 116689512311](https://github.com/libp2p/rust-libp2p/actions/runs/38812671667/job/116689512311) · [Log do job native 116689512614](https://github.com/libp2p/rust-libp2p/actions/runs/38812671667/job/116689512614)
- [Ação de transporte no commit f5a4177](https://github.com/libp2p/test-plans/blob/f5a4177001670e956befacc63c3fc97ab8d0a44e/.github/actions/run-transport-interop-test/action.yml)
- [Gerador de matriz no commit f5a4177](https://github.com/libp2p/test-plans/blob/f5a4177001670e956befacc63c3fc97ab8d0a44e/transport-interop/src/generator.ts) · [inputs base](https://github.com/libp2p/test-plans/blob/f5a4177001670e956befacc63c3fc97ab8d0a44e/transport-interop/versionsInput.json)
- [Capacidades native do candidato](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/interop-tests/native-ping-version.json)
- [P300 — análise original de cobertura](A00-P300-RUST-LIBP2P-NOISE-QUIC-INTEROP-COVERAGE-2026-12-14.md) · [P292 — plano comparativo](A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md) · [matriz P35](A00-P35-LAB-HOST-TARGET-MATRIX-2026-12-11.md)
