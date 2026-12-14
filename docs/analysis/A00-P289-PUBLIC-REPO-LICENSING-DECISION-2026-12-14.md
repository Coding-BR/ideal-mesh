# A00 P289 — licença do repositório público e escopo de contribuições

Data: 14/12/2026. **Decisão de licença pendente.**

## Objetivo, escopo e aceite

**Objetivo:** verificar a situação de licença do `Coding-BR/ideal-mesh` e preparar as decisões necessárias antes de aceitar contribuições externas ou anunciar o projeto como software de código aberto.

**Escopo:** árvore local e metadados/listagem públicos do repositório; arquivos de governança, código próprio, especificação, documentação e artefatos. Não escolhe uma licença, não atribui titularidade e não substitui revisão jurídica.

**Risco e interfaces:** uma licença no diretório raiz pode abranger mais do que o código Rust: a árvore também contém especificação, análises, PDF, SVG/HTML e dados gerados. Parte dos documentos analisa software de terceiros. Aplicar um texto sem confirmar titularidade e escopo pode conceder direitos que o proprietário não pretendia ou deixar contribuições sem termos claros.

**Aceite desta análise:** confirmar o estado atual da árvore e do GitHub; separar consequências observáveis de escolha legal; entregar opções comparáveis e perguntas concretas ao titular. Nenhum arquivo `LICENSE` foi adicionado.

## Estado observado

- `git ls-files` não encontra `LICENSE`, `LICENCE`, `COPYING` ou `NOTICE` em nenhum caminho versionado.
- A API pública do GitHub identificou `Coding-BR/ideal-mesh` como público, sem licença detectada (`license: null`), e a listagem da raiz não contém arquivo de licença.
- `CONTRIBUTING.md` define gates e fluxo de PR, mas não atribui uma licença às contribuições nem define CLA, DCO ou declaração equivalente do autor.
- `docs/SPEC-v0.9.md` descreve código próprio Rust, ferramentas, especificação e módulos futuros, mas não define a licença, o titular, o modo de distribuição ou a política para mudanças feitas por operadores de rede.

> Publicar um repositório no GitHub permite que outros usuários o vejam e façam fork conforme os termos da plataforma; sem licença, o direito autoral padrão continua valendo e não há permissão geral para reproduzir, redistribuir ou criar obras derivadas. Isso não torna o repositório “open source” por si só. [GitHub Docs — Licensing a repository](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/licensing-a-repository).

## Escopo de conteúdo que precisa de decisão

1. **Código próprio:** `tools/mesh-architecture` e qualquer código futuro do produto.
2. **Especificação e documentos autorais:** `docs/SPEC-v0.9.md`, ADRs, fichas, históricos e relatórios.
3. **Artefatos:** PDF, atlas HTML, SVGs, snapshots e CSV/JSON produzidos pela auditoria.
4. **Conteúdo de terceiros:** trechos ou material que não seja de autoria do titular devem conservar sua origem e licença; não devem ser presumidos como relicenciáveis por uma licença geral do repositório.

O nome da conta GitHub, isoladamente, não demonstra quem detém os direitos autorais ou quem está autorizado a concedê-los. O titular ou titulares e a autorização para relicenciar precisam ser confirmados antes de preencher o campo de copyright de uma licença.

## Opções a considerar

| Opção | Efeito prático indicado pelo texto oficial | Questão que resolve |
|---|---|---|
| Manter sem licença por enquanto | Mantém o estado de direitos autorais padrão. Usuários do GitHub ainda podem ver/fazer fork nos limites dos termos da plataforma, mas não recebem permissão geral de reutilização. | Adequado apenas se a publicação for para leitura e o titular não quiser autorizar reutilização ainda. |
| MIT para o código | Permite ampla utilização, alteração e redistribuição, exigindo conservar avisos de copyright e licença; o texto padrão não tem uma seção separada de concessão de patentes. | Se a prioridade for reutilização simples, inclusive em forks fechados. [Texto MIT da OSI](https://opensource.org/license/mit). |
| Apache-2.0 para o código | Permissiva, com concessões expressas de copyright e patentes; exige conservar avisos e cumprir condições de NOTICE/alterações quando aplicáveis; não concede marca registrada. | Se reutilização ampla com termos explícitos de patente e avisos for desejada. [Texto oficial ASF](https://www.apache.org/licenses/LICENSE-2.0.html). |
| MPL-2.0 para o código | Reciprocidade por arquivo coberto: alterações nesses arquivos distribuídas devem permanecer disponíveis sob MPL, permitindo combinar o programa maior com arquivos sob outros termos. O texto também contém concessão de patente. | Se a intenção for compartilhar alterações nos arquivos licenciados sem exigir a abertura de todo programa combinado. [FAQ oficial Mozilla](https://www.mozilla.org/en-US/MPL/2.0/FAQ/). |
| AGPL-3.0 para o código | Inclui condição específica para interação remota por rede no §13, além das condições de copyleft do texto. A aplicação ao daemon/serviços e às fronteiras entre módulos exigiria revisão jurídica da arquitetura. | Se o titular quiser tratar operação modificada como serviço de rede de modo diferente de uma licença sem cláusula de rede. [Texto oficial GNU](https://www.gnu.org/licenses/agpl-3.0.en.html). |
| Separar código e documentação | Permite escolher termos próprios para software e para materiais autorais, desde que cada caminho tenha escopo e avisos claros. Documentação não deve receber automaticamente uma licença de código. | Se especificação, relatórios e artefatos devem ter direitos de reutilização diferentes dos binários/fontes. |

Os resumos acima são triagem, não recomendação jurídica. Nenhuma destas opções foi selecionada. A escolha depende de objetivos ainda não declarados: permitir forks proprietários, exigir que modificações retornem, tratar operadores remotos, incluir patentes, cobrir documentos e aceitar contribuições de terceiros.

## Decisões necessárias antes de adicionar licença

- Confirmar quem é titular dos direitos e quem tem autoridade para licenciar o material atual.
- Definir se o escopo inclui todo o repositório ou se código, especificação/documentação e artefatos terão licenças diferentes.
- Definir o grau de reciprocidade desejado para redistribuição e para uso do daemon por rede.
- Definir como contribuições entram sob os termos escolhidos (declaração no processo de PR, DCO ou CLA, conforme a política do titular).
- Revisar conteúdo de terceiros e ajustar avisos/arquivos NOTICE quando aplicável.
- Depois da decisão, adicionar os textos oficiais, declarar escopo e autoria, atualizar README/CONTRIBUTING e confirmar que o GitHub detecta a licença correta.

## Resultado e limite

O repositório está público, mas sem licença detectada; portanto não deve ser apresentado a terceiros como já licenciado para reutilização. O próximo passo que depende do titular é escolher escopo, direitos de reutilização e titularidade. Não adicionei licença ou alterei termos de contribuição. Esta lacuna não autoriza escolher um núcleo técnico e não muda a matriz de candidatos; ela afeta a publicação e a aceitação de contribuições para o próprio repositório.

Não é parecer jurídico. Não houve build, teste ou alteração de código. A situação pública foi consultada por API read-only e a árvore local foi verificada com `git ls-files` em 14/12/2026.

## Fontes

- [Metadados públicos de `Coding-BR/ideal-mesh`](https://api.github.com/repos/Coding-BR/ideal-mesh) e [listagem da raiz na branch `main`](https://api.github.com/repos/Coding-BR/ideal-mesh/contents?ref=main).
- [GitHub Docs — licenciar um repositório](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/licensing-a-repository).
- [MIT — Open Source Initiative](https://opensource.org/license/mit).
- [Apache-2.0 — Apache Software Foundation](https://www.apache.org/licenses/LICENSE-2.0.html).
- [MPL-2.0 — FAQ oficial Mozilla](https://www.mozilla.org/en-US/MPL/2.0/FAQ/) e [texto da licença](https://www.mozilla.org/en-US/MPL/2.0/).
- [AGPL-3.0 — GNU](https://www.gnu.org/licenses/agpl-3.0.en.html).
