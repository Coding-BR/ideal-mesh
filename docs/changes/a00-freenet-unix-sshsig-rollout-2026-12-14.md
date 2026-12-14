# Registro de mudança — rollout SSHSIG no bootstrap Unix (P286)

- **Data:** 14/12/2026.
- **Objetivo e aceite:** revalidar o fallback SSHSIG do instalador Unix, os gates de publicação da branch e o mirror/endpoint atual.
- **Escopo/interfaces:** `install.sh`, testes-fonte, `cross-compile.yml`, release `v0.2.177`, mirror `freenet/web` e endpoint público. Nenhuma chave ou código alterado.
- **Resultado:** `core/main` prepara e exige `.sshsig`, mas a release consultada ainda não a publica; o endpoint serve o mesmo blob antigo de `v0.2.177`, sem tentativa de SSHSIG. `main` avisa e prossegue quando nenhum verificador está disponível. P149 permanece aberto.
- **Arquivos:** relatório P286; README.md; CHANGELOG.md; docs/audit/ETAPA-00.md; docs/audit/CANDIDATOS.md; docs/audit/MATRIZ.md; docs/audit/FICHA-FREENET.md; este registro.
- **Verificação:** leitura estática de source/workflow/testes-fonte; consulta read-only à API da release e GET do endpoint. Nenhum script, teste ou build foi executado localmente.
- **Limites:** HTTP 200 e igualdade de blob são um retrato pontual do endpoint; não demonstram estado futuro do deploy nem execução de instalação. Gate A00 continua PENDENTE.
