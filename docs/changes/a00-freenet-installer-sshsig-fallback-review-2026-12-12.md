# Registro de alteração — A00 P183

- **Data:** 12/12/2026.
- **Objetivo:** revisar a mitigação proposta no Freenet PR #6826 para o downgrade de assinatura do bootstrap registrado em P149/P151.
- **Escopo:** comparação estática do head `fd2eeca7b80ebc3a4c7196f77e1dafb485d88f1d` com main `997f6ee73db9f4f6cea026e386fed5121edfb69e`; instalador shell, signer, workflow, testes-fonte e estado da release `v0.2.177`.
- **Resultado:** SSHSIG com a mesma chave Ed25519 permite verificar o manifest via `ssh-keygen` sem OpenSSL 3 quando o asset existe. OpenSSL continua autoritativo quando disponível. Ausência/download falho do `.sshsig` ou ausência de qualquer verificador ainda avisa e continua; os testes-fonte afirmam esses resultados.
- **Estado upstream:** PR aberto e não integrado; main e `v0.2.177` não contêm o novo instalador/asset. `install.ps1` e mirror do site não mudam no PR.
- **Verificação:** nenhuma execução de script/teste/build/instalação/release. API mostrava um check-run ainda em andamento no momento consultado.
- **Decisão:** mitigação parcial; manter P149 aberto até o fallback ser fail-closed ou explicitamente aprovado. Sem nota, adoção ou mudança arquitetural; matriz N/D e Gate A00 PENDENTE.
- **Arquitetura e snapshots:** sem mudança no Ideal Mesh; ADRs e snapshots inalterados.
- **Relatório:** [A00-P183-FREENET-INSTALL-SSHSIG-FALLBACK-REVIEW-2026-12-12.md](../analysis/A00-P183-FREENET-INSTALL-SSHSIG-FALLBACK-REVIEW-2026-12-12.md).
