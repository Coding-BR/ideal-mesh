# Registro de mudança — observabilidade do limiter de `msg1` FIPS (P273)

- **Data:** 14/12/2026.
- **Objetivo e aceite:** determinar se recusas por taxa ou pelo teto de handshakes pendentes são distinguíveis em logs e em `show_metrics` enquanto heartbeats mantêm liveness.
- **Escopo/interfaces:** revisão estática de FIPS `master`, SHA `10c95bf451af0ee4115f55a8a126242eec0b91aa`; handler inbound, `HandshakeStats`, snapshot e consulta `show_metrics`.
- **Resultado:** o handler grava o motivo `rate_limit`/`pending_limit` apenas num evento `debug!` e retorna sem atualizar `HandshakeStats`; `show_metrics.handshake` não oferece contador específico nem gauge de tokens/vagas. A liveness por heartbeat pode continuar sem um sinal direto de recusa no snapshot.
- **Arquivos:** relatório P273; `README.md`; `CHANGELOG.md`; `docs/audit/ETAPA-00.md`; `docs/audit/CANDIDATOS.md`; `docs/audit/FICHA-FIPS.md`; `docs/audit/MATRIZ.md`; este registro.
- **Verificação:** fonte, snapshot, renderização e testes-fonte consultados; pin revalidado. Nenhum teste, build, benchmark ou tráfego foi executado. `git diff --check` passou para higiene documental.
- **Limites:** filtros e retenção de logs do deployment não foram verificados; não se afirma invisibilidade de sinais indiretos nem falha operacional reproduzida. Sem mudança de arquitetura, ADR, snapshot ou seleção; Gate A00 PENDENTE.
