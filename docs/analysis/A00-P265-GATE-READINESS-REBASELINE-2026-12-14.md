# A00 P265 — rebaseline da prontidão após P253–P264

Data: 14/12/2026. Gate A00 continua PENDENTE; notas N/D e nenhum candidato aprovado.

## Objetivo, escopo e critérios

Atualizar a fotografia P252 usando as evidências P253–P264 e verificar novamente os ponteiros públicos dos três comparadores prioritários. Escopo: leitura dos relatórios/fichas locais, `git ls-remote` read-only para branches e pins de release, e consulta à página oficial de releases do rust-libp2p. Riscos: tratar análise estática como validação de runtime, ou deixar pendências antigas sem refletir evidência posterior. Interfaces afetadas: documentação A00. Critérios de aceite: cada estado aponta a evidência e seu limite; pins de release ficam separados de branches móveis; matriz N/D, snapshots e arquitetura permanecem inalterados.

## Ponteiros consultados

Em 14/12/2026, os branches continuam nos mesmos commits registrados em P252/P213: [FIPS `master`](https://github.com/jmcorgan/fips/commit/10c95bf451af0ee4115f55a8a126242eec0b91aa) em `10c95bf451af0ee4115f55a8a126242eec0b91aa`; [Freenet `main`](https://github.com/freenet/freenet-core/commit/50ebd687ca3ef9cf9075032af3328b58d05c49bf) em `50ebd687ca3ef9cf9075032af3328b58d05c49bf`; [rust-libp2p `master`](https://github.com/libp2p/rust-libp2p/commit/7105dc9163976f9e748880f6b31a1c8e0bd3fa95) em `7105dc9163976f9e748880f6b31a1c8e0bd3fa95`.

As referências estáveis continuam separadas: FIPS `v0.5.3` aponta ao commit [`f4a5b4a8e61e340e6be7551608109a5c399f8353`](https://github.com/jmcorgan/fips/commit/f4a5b4a8e61e340e6be7551608109a5c399f8353), Freenet `v0.2.177` ao commit [`725d894a545d5c80abed12f53253413d800f336f`](https://github.com/freenet/freenet-core/commit/725d894a545d5c80abed12f53253413d800f336f), e rust-libp2p `v0.57.1` ao commit [`2fed78f074af91e0c7440eedd08b8f898ad4a3fe`](https://github.com/libp2p/rust-libp2p/commit/2fed78f074af91e0c7440eedd08b8f898ad4a3fe). A página oficial ainda identifica `v0.57.1` como `Latest` ([releases](https://github.com/libp2p/rust-libp2p/releases)). Branches são móveis; esta consulta registra apenas o estado nesta data.

## Estado atualizado das entregas

| Entrega | Estado em P265 | Evidência e limite restante |
|---|---|---|
| Governança local G0 | Concluída no escopo declarado | P23 e a validação G0 registram ferramentas locais de governança. Isso não valida candidatos de rede nem conclui A00. |
| Fontes e perfis dos comparadores | Parcial | Há três perfis Linux selecionados e pins estáveis separados das branches. Fichas, perfis adicionais, alvos e revisão integral ainda faltam. |
| SBOM e checksums | Inventário parcial reproduzido | P217/P218 cobrem três perfis; P219 registra hashes dos archives. Isso não abrange todos os candidatos, alvos ou builds finais. |
| Licenças e notices | Reconciliação documental ampliada; revisão pendente | P220–P224/P230 relacionam caminhos e fontes de licença. Não são parecer jurídico nem aprovação de distribuição; quatro archives selecionados do perfil rust-libp2p não mostraram marcador convencional nos arquivos triados. Revisão humana ainda necessária. |
| Pins e conteúdo de archives | Comparações corrigidas em subconjuntos; proveniência parcial | P255–P259 comparam source/membership nos caminhos corretos para grupos de archives; P248 recupera `rand_core@0.9.5`. Ainda não se reproduziu publicação nem autenticou publicador. P260 mantém sem confirmação independente os extras de `ring`/`tracing`; P261 não recupera o objeto de `directories@6.0.0`, e P254 compara apenas ao `main` migrado. |
| Atlas de dependências | Parcial para três perfis | P225–P230 produzem inventário e grafos dos SBOMs selecionados. Dependências/features listadas não provam ativação ou uso em runtime; cobertura global falta. |
| Segurança e fronteiras de confiança | Revisão estática parcial | FIPS: P249–P251 deixam replay/counter ARM32 condicional, sem vetor executado em alvo 32-bit. Freenet: P263/P264 revalidam limites condicionais de configuração local e opt-out das probes. rust-libp2p: P213/P214 seguem no SHA atual; no release `v0.57.1`, ambos os limites por peer do relay permitem N+1; em `master`, circuitos tem guarda `>=` e teste de fronteira cujo job do crate passou, enquanto reservas preserva `>` sem teste localizado. Contratos `unsafe`/FFI, operação, deployment e revisão independente continuam incompletos. |
| Build, testes negativos e interoperabilidade comparativa | Pendentes | Nenhuma execução local de candidato foi feita nesta rebase. CI upstream de um SHA ou pacote não equivale a testes controlados comparativos, negativos ou de interoperabilidade para o Ideal Mesh. |
| Benchmarks, ARM64 e hardware alvo | Pendentes | Não há comparação reproduzível ou validação do hardware de destino registrada; a lacuna específica ARM32 de P251 continua sem execução. |
| Matriz e notas | N/D | Os relatórios não bastam para pontuar critérios eliminatórios nem justificar pesos. |
| Seleção, integração e fallback | Pendentes | ADR-0005 permanece processo; não existe seleção A00 nem plano de fallback aprovado. Nenhum código/dependência de candidato foi integrado. |
| Revisão humana independente e aceite | Pendentes | Não há decisão independente de segurança/licença nem registro de aprovação do gate. |

## Resultado e próximos passos

P265 atualiza P252 sem reduzir o escopo de A00. Comparações P255–P259 esclareceram várias diferenças de caminho e conteúdo de archives, mas não estabelecem uma cadeia de publicação reproduzível; `directories@6.0.0` permanece sem pin recuperado. Os três ponteiros de branch consultados não mudaram desde as rechecagens registradas, e o release estável rust-libp2p segue em `v0.57.1`; portanto, as conclusões P213/P214 sobre relay continuam associadas aos mesmos fontes.

Próximos trabalhos recomendados: (1) manter separados os casos de proveniência não resolvidos e aguardar evidência independente para `directories`, `ring` e `tracing`; (2) completar as fichas e a análise de licença para uma forma de distribuição definida; (3) antes de executar candidatos, revisar scripts e preparar laboratório descartável; então definir testes negativos, interop, benchmarks e a regressão FIPS ARM32 `diff = 2^32 + 1`; (4) consolidar critérios/notas, ADR de seleção/fallback e revisão humana independente.

Sem mudança de código, dependências, requisitos, notas, ADRs, snapshots ou arquitetura. Esta atualização é documental e read-only frente aos candidatos. Não executei testes, builds, scripts ou tráfego de rede nesta rodada. A00 permanece PENDENTE.
