# Registro de mudança — cadeia de assinatura híbrida Freenet (P283)

- **Data:** 14/12/2026.
- **Objetivo e aceite:** fechar a trilha da assinatura híbrida no release v0.2.177: preflight de chaves, geração/auto-verificação do sigset, readback do draft e compatibilidade com binários já publicados.
- **Escopo/interfaces:** fontes públicos fixados ao commit 725d894a545d5c80abed12f53253413d800f336f; workflow e logs públicos do run 49001803660; assets do release e CLI verify-release. Nenhum código do Ideal Mesh alterado.
- **Resultado:** keysets não placeholder passaram; o signer escreveu e verificou o sigset; o binário novo, v0.2.176 e v0.2.172 validaram o manifesto; o canário v0.2.176 -> v0.2.177 concluiu. P149 continua aberto porque os instaladores não usam .sigset. Custódia offline e ensaio de recuperação não foram demonstrados.
- **Arquivos:** relatório P283; README.md; CHANGELOG.md; docs/audit/ETAPA-00.md; docs/audit/CANDIDATOS.md; docs/audit/MATRIZ.md; docs/audit/FICHA-FREENET.md; este registro.
- **Verificação:** leitura estática das fontes e leitura dos logs públicos do Actions; git diff --check passou. Nenhum teste, script ou build foi executado localmente.
- **Limites:** resultado de um release específico, não reprodução independente nem auditoria de custódia/recovery. Sem mudança de nota, seleção, ADR, snapshot ou arquitetura; Gate A00 PENDENTE.
