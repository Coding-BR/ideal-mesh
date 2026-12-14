# Registro de mudança — observabilidade do iniciador FMP (P274)

- **Data:** 14/12/2026.
- **Objetivo e aceite:** mapear o evento de rekey FMP não respondido no iniciador, os contadores em `show_metrics` e a diferença para rekey de sessão FSP.
- **Escopo/interfaces:** revisão estática do FIPS `master`, SHA `10c95bf451af0ee4115f55a8a126242eec0b91aa`; handler de rekey, snapshot de métricas e fixture temporal.
- **Resultado:** abandono por falta de confirmação em rekey de link FMP emite log DEBUG sem contador dedicado em `HandshakeStats`; `session.rekey_unanswered` conta apenas rekey FSP. O teste-fonte cobre retries e término até 31 s, não exportação de métrica.
- **Arquivos:** relatório P274; `README.md`; `CHANGELOG.md`; `docs/audit/ETAPA-00.md`; `docs/audit/CANDIDATOS.md`; `docs/audit/FICHA-FIPS.md`; `docs/audit/MATRIZ.md`; este registro.
- **Verificação:** fontes, métricas e teste-fonte consultados; SHA upstream revalidado. Nenhum teste, build, benchmark ou tráfego foi executado. `git diff --check` passou para higiene documental.
- **Limites:** não verifiquei filtros/retention do deployment nem todos os sinais indiretos de outros subsistemas. Sem mudança de arquitetura, ADR, snapshot ou seleção; Gate A00 continua PENDENTE.
