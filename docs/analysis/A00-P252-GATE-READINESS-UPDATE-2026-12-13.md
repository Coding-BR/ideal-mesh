# A00 P252 — atualização da prontidão do gate após P251

Data: 13/12/2026.

## Objetivo, escopo e critérios

Atualizar a fotografia de prontidão P212 à luz dos resultados P217–P251. O objetivo é corrigir estados documentais que ficaram desatualizados e deixar explícitas as evidências que ainda faltam; não é concluir A00, escolher uma fundação nem atribuir notas.

Escopo: leitura dos relatórios e registros locais, conferência read-only dos ponteiros públicos de FIPS e Freenet e da tag rust-libp2p já auditada, e atualização dos índices de relatório, etapa A00, matriz e inventário. Risco principal: confundir cobertura documental localizada com validação integral; cada conclusão abaixo fica limitada ao perfil, source e método citados. Interfaces afetadas: somente documentação de auditoria e seus índices. Critério de aceite: evidências e pendências estão separadas, links internos apontam aos relatórios, N/D é preservado e nenhum snapshot, ADR, dependência ou nota é alterado.

## Ponteiros consultados

Em 13/12/2026, `git ls-remote` retornou FIPS `master` em [`10c95bf451af0ee4115f55a8a126242eec0b91aa`](https://github.com/jmcorgan/fips/commit/10c95bf451af0ee4115f55a8a126242eec0b91aa) e Freenet `main` em [`50ebd687ca3ef9cf9075032af3328b58d05c49bf`](https://github.com/freenet/freenet-core/commit/50ebd687ca3ef9cf9075032af3328b58d05c49bf). A tag examinada para rust-libp2p continua `v0.57.1`, apontando para [`2fed78f074af91e0c7440eedd08b8f898ad4a3fe`](https://github.com/libp2p/rust-libp2p/commit/2fed78f074af91e0c7440eedd08b8f898ad4a3fe). Branches são ponteiros móveis; estes valores registram apenas a consulta desta data.

Os pins dos SBOMs são releases/perfis diferentes das rechecagens de branch: FIPS `v0.5.3` (`f4a5b4a8e61e340e6be7551608109a5c399f8353`), Freenet `v0.2.177` (`725d894a545d5c80abed12f53253413d800f336f`) e rust-libp2p `v0.57.1` no perfil Noise+QUIC. Não misturar os resultados dos branches com o grafo dos perfis de release.

## Estado das entregas A00

| Entrega | Estado em P252 | Evidência e limite restante |
|---|---|---|
| Governança local G0 | Concluída no escopo declarado | P23 e `G0-A00-START`/validação CI documentam validação dos artefatos de governança. Isso não valida candidatos de rede. |
| Fontes e perfis dos três comparadores | Parcial | P217/P218 fixam três perfis Linux e P252 registra os ponteiros consultados. Fichas, perfis adicionais, targets e revisões integrais permanecem incompletos; branch móvel não substitui pin de release. |
| SBOM e hashes de archives | Inventário reproduzível para os três perfis; cobertura global parcial | P217/P218 emitem CycloneDX nativo Linux; P219 confere 899 archives de registry contra os lockfiles. São fotografias de perfis selecionados, não de todos os candidatos, alvos ou builds finais. |
| Caminhos de licença e notices | Busca/reconciliação documental ampliada; revisão pendente | P220–P224 consultam as árvores pinadas dos 41 archives sem caminho convencional. P230 consolida 912 associações pacote/perfil. Isso não é parecer jurídico, decisão para distribuição nem aprovação humana. |
| Pins e equivalência dos archives | Parcial, com casos sem fechamento | P231–P248 verificam disponibilidade e comparam conteúdo em subconjuntos. `directories@6.0.0` continua sem recuperação no P248; P235 preserva diferenças de membros em oito crates, e os follow-ups não autenticam o processo de publicação nem fecham equivalência integral de todos os casos. |
| Atlas de dependências | Inventário existente para os três perfis; cobertura global parcial | P225 registra 663 nós e 2.365 arestas; P228–P230 acrescentam geração Rust, SVGs e reconciliação por perfil. As fontes continuam limitadas aos SBOMs escolhidos; aresta Cargo não comprova feature ativa ou uso em runtime. |
| Revisão de segurança e limites de confiança | Parcial | Existem inspeções estáticas por assunto, sem fechamento integral dos contratos `unsafe`/FFI, operação, atualização e configurações de deployment de cada perfil. P205/P211/P249–P251 mantêm uma questão específica de replay ARM32: counter, cutover e downstream são análise estática/condicional; o vetor ainda não foi executado em alvo de 32 bits. |
| Build, testes negativos e interoperabilidade | Pendentes como comparação controlada A00 | Esta rechecagem não executou candidato. Clippy/cross-compilation ou CI upstream de um SHA/job não demonstram runtime semântico, interoperabilidade comparativa nem cenários negativos do gate. |
| Benchmarks, ARM64 e hardware alvo | Pendentes | Não há benchmark reproduzível comparando os perfis nem validação no hardware de destino registrada no escopo consultado. |
| Matriz e notas | N/D | Relatórios e inventários novos não justificam pontuação por si só. Critérios e evidências eliminatórias ainda precisam de avaliação consolidada. |
| Seleção, integração e fallback | Pendentes | ADR-0005 define o processo; não há decisão A00, plano de fallback por componente ou autorização para importar candidato no núcleo. |
| Revisão humana independente e aceite do gate | Pendentes | Não há aprovação independente de segurança/licenças nem registro de aceite A00 encontrado nesta rechecagem. |

## Resultado

P212 deve ser lido como fotografia histórica: SBOMs e checksums, reconciliação das licenças e atlas dos três perfis avançaram depois dele. Essas entregas reduzem lacunas de inventário, mas não completam revisão legal, comparações de runtime, testes, benchmarks ou decisão de arquitetura. **Gate A00 permanece PENDENTE; notas continuam N/D e nenhum candidato está aprovado.** Os snapshots seguem como planejamento. Sem mudança de arquitetura.

## Próximo trabalho recomendado

1. Consolidar fichas dos perfis primários com pins de release separados das rechecagens de branch e fechar limites de confiança, operação e atualização.
2. Resolver ou registrar como bloqueadores os archives/pins sem equivalência demonstrada, incluindo `directories` e diferenças residuais P235; obter revisão humana de licenças para uma forma de distribuição definida.
3. Antes de executar código de candidato, revisar scripts e preparar ambiente descartável. Então definir e executar builds, testes negativos, interoperabilidade e benchmarks por perfil/target; incluir teste do vetor ARM32 `diff = 2^32 + 1` e runtime 32-bit.
4. Só depois consolidar notas com evidências, preparar ADR de seleção e fallback, obter revisões humanas independentes e registrar a decisão do gate.

Nenhum código, build ou teste de candidato foi executado por P252. Não foram alterados ADRs, requisitos, dependências, notas, arquitetura ou snapshots.
