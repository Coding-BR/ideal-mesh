# Registro de mudança — cobertura de testes do limiter/rekey FIPS (P277)

- **Data:** 14/12/2026.
- **Objetivo e aceite:** conferir se os testes-fonte do pin FIPS compõem o retry FMP de link, a admissão do bucket EstablishedLink e a recuperação após recusas por taxa.
- **Escopo/interfaces:** revisão estática dirigida de `rate_limit.rs`, `rekey_attempt_ceiling.rs`, `discovery_msg1_cap.rs`, `handshake_lines.rs` e do índice de testes do nó no FIPS `master`, SHA `10c95bf451af0ee4115f55a8a126242eec0b91aa`.
- **Resultado:** os testes revisados cobrem separadamente o limiter e a escada de retries; não encontrei nessas fixtures um teste multi-peer que integre a onda de retries, as recusas `RateLimit` do bucket estabelecido e a retomada posterior. A conclusão é de cobertura limitada às fontes examinadas, não de defeito ou exploração.
- **Arquivos:** relatório P277; `README.md`; `CHANGELOG.md`; `docs/audit/ETAPA-00.md`; `docs/audit/CANDIDATOS.md`; `docs/audit/FICHA-FIPS.md`; `docs/audit/MATRIZ.md`; este registro.
- **Verificação:** `git ls-remote` confirmou que o ponteiro upstream ainda coincide com o pin. Revisão estática; nenhum teste, build, benchmark ou tráfego executado. `git diff --check` passou como higiene documental.
- **Limites:** inspeção dirigida, não varredura exaustiva de todas as fixtures; sem medida de comportamento em deployment. Sem alteração de arquitetura, ADR, snapshot, dependências ou seleção; Gate A00 PENDENTE.
