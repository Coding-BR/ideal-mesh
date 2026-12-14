# Análise inicial e prontidão do repositório

Data: 11/12/2026
Esta linha de base descreve o bootstrap; veja a rodada G0/A00 para os resultados posteriores.
Estado: preparação documental concluída; runtime de rede inexistente; gate A00 pendente.

## Rechecagem P289 — licença do repositório público (14/12/2026)

A árvore local e a API pública `Coding-BR/ideal-mesh` não mostram `LICENSE`, `LICENCE`, `COPYING`, `NOTICE` ou licença detectada. A raiz tem processo de contribuição, mas não declara termos de licença para PRs. Publicidade no GitHub não equivale a autorização geral de reutilização. P289 compara opções e delimita as decisões sobre titular, escopo e reciprocidade; nenhuma licença foi escolhida/adicionada. [Relatório](A00-P289-PUBLIC-REPO-LICENSING-DECISION-2026-12-14.md). A revisão jurídica e a decisão do titular continuam pendentes.

## Objetivo, escopo e aceite

**Objetivo:** registrar uma leitura de entrada do pacote v0.9 e estabelecer o fluxo de contribuição antes de iniciar implementação.

**Escopo:** organização documental, inventário do estado real, riscos de início e preparação do repositório GitHub. Nenhuma arquitetura de produção, dependência ou código externo foi escolhido ou integrado.

**Interfaces afetadas:** README, instruções de agentes, especificação v0.9, ADRs, snapshots JSON, ferramenta Cargo de governança, workflow de arquitetura e repositório remoto.

**Critérios de aceite desta preparação:**
- repositório local e remoto públicos criados;
- estado inicial e fluxo de contribuição documentados;
- nenhuma capacidade de rede apresentada como implementada;
- nenhum teste ou build declarado sem execução;
- próxima etapa indicada sem ultrapassar os gates normativos.

## Mapa do projeto

1. **Normativo:** docs/SPEC-v0.9.md, docs/adr/0004-native-rust.md, docs/adr/0005-audit-before-core.md, AGENTS.md e SECURITY.md.
2. **Auditoria A00:** docs/audit/ contém processo, inventário atualizado para 22 candidatos por P145, matriz, fichas parciais, ficha-modelo e critérios de saída.
3. **Histórico de arquitetura:** nove snapshots de design, de v0.1 a v0.9, com 8 a 21 nós; todos os nós estão marcados planned. Os snapshots são histórico de projeto, não histórico Git nem evidência de runtime.
4. **Ferramenta de governança:** o único membro do workspace Cargo é tools/mesh-architecture, com validação/diff de snapshots, geração do atlas, recibo local e seis testes unitários inline.
5. **Produto de rede:** daemon, identidade, transporte, SDK, módulos, aplicativos e adaptadores continuam planejados. Nenhum núcleo de rede foi implementado.

## Constatações verificáveis

- O gate A00 está explicitamente **PENDENTE**. As notas da matriz são N/D; não há seleção técnica autorizada nem importação de código upstream.
- O pacote informa que a ferramenta Rust ainda não foi validada. Neste ambiente, rustc e cargo estão instalados na versão 1.100.1, mas build e testes não foram executados nesta preparação.
- Não existe Cargo.lock nem arquivo rust-toolchain.toml. Os manifests declaram faixas semver (serde_json = "1" e sha2 = "0.10"), portanto a resolução não está congelada.
- Histórico da coleta inicial (11/12/2026): o envio do workflow de arquitetura foi rejeitado pela falta do escopo workflow; o primeiro branch público ficou sem esse arquivo, e a cópia local foi preservada. A rechecagem P338 confirma a publicação posterior.
- A varredura heurística de nomes e conteúdo não encontrou padrões comuns de chaves ou tokens. Isso não equivale a uma auditoria completa de segredos.
- Não foi encontrado arquivo de licença. O remoto está sendo criado como público a pedido do proprietário. Não foi encontrado arquivo de licença; visibilidade pública não concede licença de uso. Revisar a licença antes de aceitar contribuições ou publicar releases.
- O documento PDF v0.9 tem 63 páginas: o adendo A00 abre o arquivo e o restante preserva o histórico v0.8. O Markdown v0.9 continua sendo a referência normativa para esta análise.

## Riscos e limites

- **Precisão de status:** mapas e snapshots descrevem intenção. Não devem ser citados como prova de funcionalidades implementadas.
- **Dependências e builds:** falta lockfile e toolchain fixada; dependências, licenças, segurança e reprodutibilidade ainda não foram auditadas.
- **CI:** o workflow pode gerar resultados automaticamente no GitHub; a configuração atual não fixa versões de ação/toolchain nem usa lockfile.
- **Segurança do produto:** identidade, criptografia, atualização, isolamento, transporte e operações com dinheiro ou máquinas não foram implementados nem avaliados.
- **Escopo desta leitura:** revisão documental e leitura estática do crate candidato; sem teste, build, benchmark, auditoria de upstream ou verificação funcional.

## Sequência recomendada

1. **G0 — governança local:** revisar o workflow e os comandos; executar validação/build/testes em ambiente apropriado; corrigir problemas encontrados; fixar toolchain e dependências e versionar Cargo.lock.
2. **A00 — seleção por evidências:** verificar projetos oficiais, mantenedores, SHAs, licenças e código; preencher fichas e matriz; documentar lacunas, benchmark/testes e reversão.
3. **Revisão humana:** aprovar a decisão técnica em ADR. N/D permanece desconhecido; reputação ou documentação promocional não substitui evidência.
4. **G1 — laboratório:** só após aprovação do A00, iniciar protótipo de identidade e transporte autenticados, desativado por padrão e com dados sintéticos.

Não iniciar a etapa 4 por inferência deste baseline. A aprovação humana do gate permanece necessária.

## Rechecagem P338 — workflow de arquitetura no remoto (14/12/2026)

A nota acima descreve a rejeição do envio inicial por falta de escopo, mas o workflow foi publicado depois. Em origin/main, .github/workflows/architecture.yml existe e o blob SHA-1 local/remoto coincide em 7a35b6ce511a2ff6e6f0aa55e1f73c83c4afd227. O arquivo foi publicado em 48c8238 e atualizado em 3268d28. P338 confirma a presença e identidade no remoto, sem consultar execuções atuais do Actions. [Relatório](G0-P338-GITHUB-ARCHITECTURE-WORKFLOW-PUBLICATION-RECHECK-2026-12-14.md).
