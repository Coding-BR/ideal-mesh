# A00 P304 — fronteira entre o kit de análise e o runtime Ideal Mesh

Data: 14/12/2026. **Inventário estático do repositório no commit `469ba64dffdb68bd284fb5c28c9c5ed4c74176e0`. Nenhum teste ou build foi executado.**

## Objetivo e evidência

P292-FRE-03 pede comportamento observável do Ideal Mesh em PUT/UPDATE, churn, cifra de aplicação e telemetria. Este levantamento verifica se há runtime próprio onde esses casos possam ser executados hoje.

O workspace Cargo raiz declara apenas `tools/mesh-architecture`. O crate contém cinco arquivos Rust na ferramenta de governança e declara somente `serde_json` e `sha2`; não há dependência Freenet, contrato de aplicação, cliente de rede, camada de cifra ou daemon. O P295 identificou seis testes nesse crate, todos de snapshots/estrutura, sem suíte de aplicação. [Workspace](../../Cargo.toml) · [Manifesto da ferramenta](../../tools/mesh-architecture/Cargo.toml) · [P295 — cobertura da CLI](A00-P295-CLI-ANALYSIS-TEST-COVERAGE-2026-12-14.md).

O README descreve o repositório como kit de especificação, histórico e ferramentas, e declara que não é uma rede funcional. O snapshot v0.9 contém 21 nós, todos `planned`, inclusive core, identidade, transporte, storage, segurança e A00. SPEC-v0.9 e ADR-0005 deixam a escolha da fundação pendente e proíbem importar código ou dependências de produção antes da decisão A00. [README](../../README.md) · [Snapshot v0.9](../../architecture/snapshots/v0.9.json) · [SPEC-v0.9](../../docs/SPEC-v0.9.md) · [ADR-0005](../../docs/adr/0005-audit-before-core.md).

## Conclusão para P292-FRE-03

Não existe hoje um runtime Ideal Mesh no qual os cenários P292-FRE-03 possam passar ou falhar. Isso não é uma falha de cobertura de um app existente: é uma etapa de produto ainda não iniciada por decisão de arquitetura. Os testes P301–P303 observam código upstream do Freenet fixado; não demonstram integração, privacidade ou egress de um produto Ideal Mesh.

Os critérios de PUT/UPDATE durante partição, readback após rejoin, marcador privado e egress continuam válidos como critérios futuros de aceitação. Sua execução deve começar somente após: (1) concluir Gate A00, selecionar a fundação por ADR e revisão humana; (2) definir interfaces, política de conteúdo privado e default de telemetria conforme SPEC/SECURITY; (3) implementar o menor runtime/adaptador Rust permitido por essa decisão. Nenhuma dependência ou candidato é selecionado por P304.

Depois desses gates, a evidência mínima continua sendo cenário multi-peer integrado, recuperação exata do estado por contrato, ausência do marcador em claro nos dados/logs/exportações, decifração apenas pelo destinatário com chave, opt-out observável e controle verificável de egress. Até lá, a matriz permanece N/D, os nós do snapshot permanecem planejados e Gate A00 segue PENDENTE.
