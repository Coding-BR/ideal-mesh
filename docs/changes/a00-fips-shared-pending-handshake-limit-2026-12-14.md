# Registro de mudança — teto compartilhado de handshakes pendentes FIPS (P272)

- **Data:** 14/12/2026.
- **Objetivo e aceite:** verificar se o teto de handshakes pendentes isola rekeys estabelecidos do tráfego de estranhos e esclarecer quando uma vaga é liberada.
- **Escopo/interfaces:** revisão estática de FIPS `master`, SHA `10c95bf451af0ee4115f55a8a126242eec0b91aa`; admissão de `msg1`, configuração e guard de concorrência. Sem alteração no candidato Ideal Mesh.
- **Resultado:** dois buckets de taxa usam um contador/teto pendente compartilhado; o check do teto ocorre antes da aquisição de token. Uma vaga ocupada por handshake admitido — inclusive stranger — pode levar a `PendingLimit` para rekey estabelecido. O default é 1.000. O guard libera a vaga quando o handler retorna; heartbeat não usa o limiter de `msg1`.
- **Arquivos:** relatório P272; ajuste de escopo no relatório P271; `README.md`; `CHANGELOG.md`; `docs/audit/ETAPA-00.md`; `docs/audit/CANDIDATOS.md`; `docs/audit/FICHA-FIPS.md`; `docs/audit/MATRIZ.md`; este registro.
- **Verificação:** fonte, configuração, documentação e testes-fonte consultados; pin upstream revalidado. Nenhum teste, build, benchmark ou tráfego foi executado. `git diff --check` passou para higiene documental.
- **Limites:** não foi medido o tempo de ocupação de vagas nem demonstrado que o teto seja alcançável em deployment. Sem mudança de arquitetura, ADR, snapshot ou seleção; Gate A00 segue PENDENTE.
