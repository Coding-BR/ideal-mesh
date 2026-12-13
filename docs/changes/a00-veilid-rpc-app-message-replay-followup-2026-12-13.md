# A00 P209 — efeito RPC do replay Veilid em AppMessage

- **Objetivo e escopo:** seguir o envelope admitido após o filtro de P208 até o dispatcher RPC e o callback `AppMessage` no Veilid `v0.5.8`, comparando os arquivos relevantes com o `main` observado.
- **Mudança:** criado o relatório [A00-P209](../analysis/A00-P209-VEILID-RPC-APP-MESSAGE-REPLAY-FOLLOWUP-2026-12-13.md). Na trilha examinada, statements não passam por uma consulta de waiter por `op_id`; `AppMessage` chega ao handler e emite `VeilidUpdate::AppMessage` sem encaminhar o `op_id`. Uma cópia que supere novamente o filtro de envelope pode, portanto, gerar outra notificação ao app.
- **Limites:** efeito de negócio duplicado não foi demonstrado; o consumidor downstream pode implementar idempotência. Conclusão restrita ao handler `AppMessage`, condicionada à reaceitação do envelope e às validações RPC. Sem reprodução, build, testes, tráfego ou mudança de nota/adoção.
- **Arquivos/índices:** relatório P209, este registro, `CHANGELOG.md`, `docs/audit/CANDIDATOS.md`, `docs/audit/ETAPA-00.md`, `docs/audit/MATRIZ.md`, `docs/audit/FICHA-VEILID.md` e `docs/analysis/A00-P13-IDENTITY-AUTH-REQUIREMENTS-MAP-2026-12-11.md`.
