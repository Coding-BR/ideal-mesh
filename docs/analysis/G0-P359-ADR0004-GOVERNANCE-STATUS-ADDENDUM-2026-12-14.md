# G0 P359 — adendo de status ao ADR-0004

Data: 14/12/2026. **Correção append-only de status documental; sem mudança da decisão de linguagem ou da arquitetura.**

## Divergência encontrada

O cabeçalho de [ADR-0004](../adr/0004-native-rust.md) ainda qualificava a ferramenta de governança como “ainda não compilada”. Essa frase descrevia o estado original do ADR, mas ficou desatualizada após o G0 já documentado em 11/12 e após os runs atuais consultados em P358.

## Correção registrada

Foi anexada ao ADR uma nota datada que preserva o texto original e registra evidência posterior: no run [49392064878](https://github.com/Coding-BR/ideal-mesh/actions/runs/49392064878), commit `be90184f1f34024fc4b1cb1cd44f2c676be7739d`, o workflow Linux compilou `mesh-architecture 0.9.0` e aprovou seis testes unitários. O run do commit de registro `09c5924bc9b5f4988f9ef683d7c4d04f2d419588` também concluiu `success` no job `validate`, run [49393555287](https://github.com/Coding-BR/ideal-mesh/actions/runs/49393555287).

O novo parágrafo esclarece que a mudança cobre somente a ferramenta de governança. Não afirma que o runtime Ideal Mesh existe, que candidatos foram compilados/testados, ou que A00/P35 foram aceitos. O texto do ADR foi preservado e o adendo foi acrescentado ao final, conforme a regra append-only.

## Impacto e verificação

- Arquivos afetados: ADR-0004, este relatório, registro de mudança, README e CHANGELOG.
- Sem alteração de dependências, código executável, interfaces de produto, snapshots ou arquitetura.
- O CI do commit P359 será consultado após o push; o CI P358 acima é a evidência do conteúdo que corrige o status.

## Referências

- [P358 — resultado G0 no Actions](G0-P358-GITHUB-ACTIONS-G0-CI-RESULT-2026-12-14.md).
- [G0 inicial e limites](G0-A00-START-2026-12-11.md).
