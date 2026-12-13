# Registro de alteração — A00 P187

- **Data:** 12/12/2026 (America/Sao_Paulo).
- **Objetivo:** reavaliar o downgrade do instalador bootstrap Freenet após o merge da PR #6826.
- **Escopo:** commit core integrado, script de instalação no main, assets da release mais recente, source mirror `freenet/web` e resposta de `freenet.org/install.sh`.
- **Resultado:** a PR foi integrada ao main em `c5f6a27`. O core tenta SSHSIG sem OpenSSL 3, mas continua permissivo se não houver assinatura ou backend. `v0.2.177` não contém `.sshsig`. O endpoint público respondeu 200 e coincide com o source mirror atual após normalizar line endings; ambos continuam sem verificação SSHSIG. P149 permanece aberto.
- **Verificação:** leituras pela GitHub API e HTTP GET do instalador público; comparação textual/hash em memória. Nenhum script de instalação, teste, build ou tráfego de nó foi executado.
- **Decisão:** atualizar P149/P183 e manter o achado de bootstrap aberto. Nenhuma nota muda; matriz N/D e Gate A00 PENDENTE.
- **Arquitetura e snapshots:** sem mudança no Ideal Mesh; ADRs e snapshots inalterados.
- **Relatório:** [A00-P187-FREENET-SSHSIG-MERGE-LIVE-DEPLOYMENT-RECHECK-2026-12-12.md](../analysis/A00-P187-FREENET-SSHSIG-MERGE-LIVE-DEPLOYMENT-RECHECK-2026-12-12.md).
