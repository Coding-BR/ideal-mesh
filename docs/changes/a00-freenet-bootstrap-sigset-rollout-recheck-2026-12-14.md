# Registro de mudança — rechecagem do `.sigset` no bootstrap Freenet (P281)

- **Data:** 14/12/2026.
- **Objetivo e aceite:** revalidar se a assinatura híbrida `.sigset` da release `v0.2.177` passou a proteger o bootstrap; diferenciar esse caminho da verificação do updater e conferir release, `main`, mirror, endpoint shell e instalador PowerShell.
- **Escopo/interfaces:** leitura estática dos scripts `install.sh`/`install.ps1`, do `release_keys.rs`, metadados de assets da release e GET somente leitura ao endpoint público. SHAs e limites estão registrados no relatório P281.
- **Resultado:** `.sigset` existe para o updater, mas os instaladores consultados não o consomem. Release e site usam `.sig`, com fallback warn-only no shell quando OpenSSL 3 falta; o `core/main` mais novo tenta `.sshsig`, ausente em `v0.2.177`, e também continua após avisar. O PowerShell mantém uma verificação Authenticode separada nos executáveis.
- **Arquivos:** relatório P281; `README.md`; `CHANGELOG.md`; `docs/audit/ETAPA-00.md`; `docs/audit/CANDIDATOS.md`; `docs/audit/FICHA-FREENET.md`; `docs/audit/MATRIZ.md`; este registro.
- **Verificação:** fontes fixados e metadados lidos; hash Git blob do GET comparado ao mirror; `git diff --check` passou. Nenhum teste/build foi executado.
- **Limites:** leitura estática e consulta pontual; sem validar binários, Authenticode real, fluxo de deploy, instalação ou execução de scripts. Sem mudança de nota, seleção, arquitetura, ADR ou snapshot; Gate A00 PENDENTE.
