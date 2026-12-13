# Registro de alteração — A00 P188

- **Data:** 12/12/2026 (America/Sao_Paulo).
- **Objetivo:** reavaliar P149 diante do PR Freenet #6829, que torna explícito o aviso do instalador quando a assinatura do manifest não pode ser verificada.
- **Escopo:** leitura estática do diff agregado da PR na cabeça `cb16e61`, testes-fonte alterados, estado dos checks pela API e política de assinatura.
- **Resultado:** o aviso passa a explicar que o checksum não autentica o manifest, mas o instalador ainda continua sem assinatura/verificador válido. A ausência ou falha de download de `.sig` deixa de ser fatal e tenta `.sshsig`; quando nenhum caminho autentica, a instalação permanece permissiva. P149 continua aberto.
- **Verificação:** fotografia consultada às 21:47 BRT: PR aberta; 8 checks concluídos com sucesso, 3 pulados, 7 em andamento, zero falhas. Uma atualização posterior foi limitada pela API. Nenhum script, teste, shellcheck, build, download ou instalação executado localmente.
- **Decisão:** registrar mitigação de transparência, sem alteração da avaliação de adoção. Matriz N/D e Gate A00 PENDENTE.
- **Arquitetura e snapshots:** sem mudança no Ideal Mesh; ADRs e snapshots inalterados.
- **Relatório:** [A00-P188-FREENET-LOUD-UNVERIFIED-INSTALL-WARNING-REVIEW-2026-12-12.md](../analysis/A00-P188-FREENET-LOUD-UNVERIFIED-INSTALL-WARNING-REVIEW-2026-12-12.md).
