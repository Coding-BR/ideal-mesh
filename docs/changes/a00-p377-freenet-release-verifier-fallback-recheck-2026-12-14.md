# Registro de mudança — rechecagem do fallback de verificador Freenet (P377)

- **Data:** 14/12/2026.
- **Objetivo:** revalidar a política do `install.sh` atual sem verificador e o conjunto de assets da release `v0.2.177` para P149-C2/C4/C5.
- **Escopo:** relatório P377, README, CHANGELOG e resumos A00 em `ETAPA-00`, `CANDIDATOS`, `MATRIZ` e `FICHA-FREENET`.
- **Resultado:** `core/main` em `8b10914` mantém aviso e retorno de sucesso quando não há OpenSSL 3+ nem `ssh-keygen -Y verify`; o teste-fonte exige esse comportamento. A release lista `.sig` e `.sigset`, sem `.sshsig`. C2 e C4 seguem não atendidos; C5 parcial.
- **Verificação:** leitura da branch/arquivos atuais via GitHub, GET somente leitura da API pública de release e `git diff --check`; nenhum teste, instalador, build ou script executado.
- **Arquitetura:** sem mudança; snapshots, ADRs, notas, dependências, interfaces do Ideal Mesh e seleção permanecem inalterados.
- **Limites:** a leitura de testes-fonte não demonstra execução nem efeitos do fluxo completo. P149 e Gate A00 continuam pendentes.
