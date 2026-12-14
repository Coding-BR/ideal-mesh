# Registro de mudança — recuperação manual Freenet (P284)

- **Data:** 14/12/2026.
- **Objetivo e aceite:** revisar a recuperação offline documentada, o uso do artefato pós-falha, os gates manuais e a rotação do keyset sem confundir procedimento escrito com execução comprovada.
- **Escopo/interfaces:** source freenet-core/main em fc82e81; release v0.2.177 e workflow público; recovery-keyset.bin, manifesto/sigset, CLI verify-release e runbooks. Nenhuma chave ou código alterado.
- **Resultado:** a recuperação é manual e o próprio docs/RELEASING declara que seus gates não são automatizados. O procedimento prescreve checksums, assinatura recovery offline, verificação com três versões e preflight antes da publicação. O run v0.2.177 usou a chave release e pulou o artefato de recuperação. O runbook não documenta como obter/autenticar freenet-release-sign antes de expor o seed; a ferramenta é compilada no fluxo normal, mas não está no artefato manual. Custódia efetiva e rotação não foram ensaiadas; o critério de adoção para elevar PQ_SIGNING_FIRST_VERSION é indefinido no documento.
- **Arquivos:** relatório P284; README.md; CHANGELOG.md; docs/audit/ETAPA-00.md; docs/audit/CANDIDATOS.md; docs/audit/MATRIZ.md; docs/audit/FICHA-FREENET.md; este registro.
- **Verificação:** leitura estática de source, runbooks, workflows e testes-fonte; consulta read-only de run/logs públicos. Nenhum script, teste ou build foi executado localmente.
- **Limites:** segredo/custódia em notas privadas e configuração de GitHub Actions não acessíveis nesta consulta. Sem nota, seleção, ADR, snapshot ou mudança de arquitetura; Gate A00 PENDENTE.
