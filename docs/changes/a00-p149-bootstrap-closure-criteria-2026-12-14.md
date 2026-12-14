# Registro de mudança — critérios de fechamento do bootstrap P149 (P288)

- **Data:** 14/12/2026.
- **Objetivo e aceite:** transformar as lacunas dos relatórios P149 e P283–P287 em critérios falsificáveis, com estado atual e evidência necessária para fechar cada item.
- **Escopo/interfaces:** documentação A00 sobre `install.sh`, `install.ps1`, manifesto, assinaturas, workflows de release, compatibilidade, recuperação e endpoints. Nenhum código externo ou chave foi alterado.
- **Risco:** a tabela consolida observações datadas; não demonstra estado futuro dos endpoints nem substitui teste de instalação ou revisão independente.
- **Resultado:** oito critérios P149-C1–C8 registrados. Unix permanece sem fail-closed na ausência de autenticador e o endpoint não acompanha `core/main`; Windows possui Authenticode nos binários, mas não verifica `.sigset`; testes de instalação não foram executados. P149 e Gate A00 permanecem abertos/pendentes.
- **Arquitetura:** sem mudança. ADR, snapshot e matriz de pontuação preservados; nenhuma seleção de candidato.
- **Arquivos:** relatório P288; README.md; CHANGELOG.md; docs/audit/ETAPA-00.md; docs/audit/CANDIDATOS.md; docs/audit/FICHA-FREENET.md; este registro.
- **Verificação:** inspeção das evidências P149/P283–P287, `git diff --check` após edição. Nenhum teste, build ou instalador foi executado.
- **Limites:** o relatório define aceite futuro; não é aprovação da política de assinatura, da custódia de chaves, da implementação ou de uma release.
