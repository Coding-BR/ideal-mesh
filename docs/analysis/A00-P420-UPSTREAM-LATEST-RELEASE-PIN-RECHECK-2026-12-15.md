# A00 P420 — rechecagem dos releases upstream contra os pins A00

Data: 15/12/2026. **Revisão de referências públicas; não é reauditoria nem seleção de candidato.**

## Objetivo e escopo

Resolver a ressalva de P409 sobre não declarar os pins auditados como releases atuais. Consultei as páginas oficiais de releases dos três upstreams prioritários e comparei os commits das tags com os pins do plano P292. A consulta confirma somente a posição dos **releases publicados** na data da verificação; não compara branches móveis.

## Resultado

| Perfil | Pin de release em P292 | Release mais recente exibido pelo upstream | Commit da tag comparado | Resultado |
|---|---|---|---|---|
| FIPS | v0.5.3, f4a5b4a8e61e340e6be7551608109a5c399f8353 | v0.5.3 — indicado como Latest. | Tag anotada v0.5.3 aponta para f4a5b4a8e61e340e6be7551608109a5c399f8353. | Pin coincide com o release mais recente. |
| Freenet core | v0.2.177, 725d894a545d5c80abed12f53253413d800f336f | v0.2.177 — indicado como Latest. | Tag anotada v0.2.177 aponta para 725d894a545d5c80abed12f53253413d800f336f. | Pin coincide com o release mais recente. |
| rust-libp2p | v0.57.1, 2fed78f074af91e0c7440eedd08b8f898ad4a3fe | libp2p-v0.57.1 — indicado como Latest. | A tag v0.57.1 resolve para 2fed78f074af91e0c7440eedd08b8f898ad4a3fe. | Pin coincide com o release mais recente. |

As páginas de releases foram consultadas em [FIPS](https://github.com/jmcorgan/fips/releases), [Freenet core](https://github.com/freenet/freenet-core/releases) e [rust-libp2p](https://github.com/libp2p/rust-libp2p/releases). Comparei as refs das tags com git ls-remote somente para leitura; nas tags anotadas, usei o commit de destino.

## Consequência para o Gate A00

A ressalva de versão em P409 fica resolvida para os **releases** consultados: em 15/12/2026, os três pins P292 ainda correspondem aos releases mais recentes exibidos pelos respectivos upstreams. Não é necessário reabrir a comparação apenas por existir release posterior.

Isso não fecha os gates restantes. Continuam pendentes a decisão de escopo G1 D1–D8 (P419), a aprovação dos critérios/pesos P408, a aceitação da bancada P35, a execução comparativa exigida por P292, a revisão de licença/proveniência e a revisão humana independente. Nenhum candidato foi escolhido.

## Limites da verificação

Usei apenas as páginas oficiais de releases e git ls-remote para as três tags exatas. Não consultei nem comparei main/master, não baixei nem executei source de candidato, e não rodei build, teste, benchmark ou tráfego. A página de release é evidência de posição entre releases, não de integridade de todo o artefato, comportamento em runtime ou estado atual de branches móveis.

## Fontes locais

[P292 — plano e pins comparativos](A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md) · [P409 — rebaseline dos gates](A00-P409-PRIORITY-CANDIDATES-GATE-READINESS-REBASELINE-2026-12-15.md) · [P419 — revisão do titular D1–D8](A00-P419-G1-D1-D8-OWNER-REVIEW-PACKET-2026-12-15.md).
