# Registro de mudança — admissão de rekey FIPS e liveness (P271)

- **Data:** 14/12/2026.
- **Objetivo e aceite:** rastrear se um `msg1` inbound de rekey pode ser recusado enquanto heartbeats continuam renovando liveness; confirmar buckets, defaults/overrides e lacunas de cobertura.
- **Escopo/interfaces:** revisão estática do FIPS `master`, SHA `10c95bf451af0ee4115f55a8a126242eec0b91aa`; handshake `msg1`, configuração do limitador e dispatch MMP. Nenhuma interface própria foi implementada ou alterada.
- **Resultado:** a classificação de origem escolhe entre buckets distintos antes da criptografia. Estranhos não consomem o bucket estabelecido, mas todas as origens estabelecidas compartilham esse bucket no nó; sua exaustão retorna antes do core de rekey, enquanto heartbeat usa outro caminho. Os defaults derivados são burst 128 e 6,4/s; overrides válidos podem ser menores. Resultado possível é recusa temporária/atraso sob consumo concorrente, sem prova de falha permanente ou exploração.
- **Arquivos:** relatório P271; `README.md`; `CHANGELOG.md`; `docs/audit/ETAPA-00.md`; `docs/audit/CANDIDATOS.md`; `docs/audit/FICHA-FIPS.md`; `docs/audit/MATRIZ.md`; este registro.
- **Verificação:** SHA upstream revalidado; código, configuração e testes-fonte consultados. Nenhum teste, build, benchmark ou tráfego foi executado. `git diff --check` passou para higiene documental.
- **Limites/riscos:** bucket estabelecido comum a peers; tupla de origem é classificada antes da autenticação e a fonte ressalta spoofing UDP condicional. Não houve reprodução, carga ou combinação de rekey limitado e heartbeats ativos. Sem mudança de arquitetura, ADR, snapshot ou seleção; Gate A00 continua PENDENTE.
