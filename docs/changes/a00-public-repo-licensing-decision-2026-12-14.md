# Registro de mudança — licença do repositório público (P289)

- **Data:** 14/12/2026.
- **Objetivo e aceite:** confirmar se o repositório público tem licença detectável e registrar opções e decisões de escopo sem escolher termos em nome do titular.
- **Escopo/interfaces:** árvore local, metadados públicos GitHub, `CONTRIBUTING.md`, `README.md` e `docs/SPEC-v0.9.md`; materiais de software, documentação e artefatos.
- **Risco:** um arquivo de licença pode abranger conteúdo cujo titular ou origem não foram confirmados; política de contribuições também precisa acompanhar a escolha.
- **Resultado:** ausência de `LICENSE`/`LICENCE`/`COPYING`/`NOTICE` na árvore; API GitHub informa repo público sem licença detectada. Comparativo preparado para MIT, Apache-2.0, MPL-2.0, AGPL-3.0 e escopo separado de documentos. Nenhuma licença foi escolhida ou adicionada.
- **Arquitetura:** sem mudança; matriz técnica, ADR e snapshot preservados.
- **Arquivos:** relatório P289; README.md; CHANGELOG.md; docs/analysis/BASELINE.md; docs/audit/ETAPA-00.md; este registro.
- **Verificação:** `git ls-files` e API GitHub read-only; leitura de `CONTRIBUTING.md` e `docs/SPEC-v0.9.md`; `git diff --check` após edição. Nenhum teste/build foi executado.
- **Limites:** análise informativa, não parecer jurídico. Escolha e confirmação de titularidade dependem do proprietário do projeto.
