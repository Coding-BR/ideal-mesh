# Registro de mudança — heartbeats FIPS durante retries FMP (P270)

- **Data:** 14/12/2026.
- **Objetivo:** determinar se heartbeats periódicos, sem tráfego de aplicação, podem renovar liveness durante retries de rekey.
- **Escopo:** leitura estática do FIPS `master`, SHA `10c95bf451af0ee4115f55a8a126242eec0b91aa`; configuração, envio/dispatch, planner MMP, RX tick e testes-fonte.
- **Resultado:** cada peer envia heartbeat autenticado a cada 10 s por padrão; o recebimento não gera eco, mas já atualiza `last_recv`. Em uma via bidirecional com ambos ativos, heartbeats normais podem manter liveness durante backoff e retries de rekey sem dados de aplicação. O teste-fonte de par cobre 40 s sem aplicação; a fixture de rekey silencioso para o peer remoto e não cobre a interação combinada.
- **Arquivos:** relatório P270; `README.md`; `CHANGELOG.md`; `docs/audit/ETAPA-00.md`; `docs/audit/MATRIZ.md`; `docs/audit/CANDIDATOS.md`; `docs/audit/FICHA-FIPS.md`; este registro.
- **Verificação:** SHA upstream revalidado; fontes e testes-fonte consultados. Nenhum teste, build, benchmark ou tráfego foi executado; `git diff --check` usado para higiene documental.
- **Limites:** não demonstra uma falha seletiva de rekey com heartbeats bidirecionais ativos, nem tempo até `2^32` ou comportamento de deployment. Sem alteração de código, nota, dependência, arquitetura, ADR ou snapshot; Gate A00 segue PENDENTE.
