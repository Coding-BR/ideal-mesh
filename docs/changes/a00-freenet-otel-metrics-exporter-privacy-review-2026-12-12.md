# A00 P102 — exporter OpenTelemetry de métricas Freenet

- **Objetivo:** separar evidência da pipeline OTel SDK da telemetria principal já analisada em P89–P101.
- **Escopo/interfaces:** leitura estática de `config.rs`, `node.rs` e `tracing/otel.rs` no Freenet `v0.2.176`, SHA `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`; sem alteração no upstream.
- **Achados/risco:** pipeline opt-in, endpoint não embutido, pubkey/fingerprint locais em cada lote e instrumentos agregados sem ID remoto no código próprio revisado. O cliente bloqueia credenciais em HTTP remoto, mas permite HTTP remoto sem credenciais; nesse modo a identidade e métricas continuam em claro. `localhost` é aceito sem validação de sua resolução. Auth/token e replay requerem configuração/verificação correspondente no collector.
- **Critérios de aceite:** distinguir as duas pipelines; confirmar defaults, endpoint e precedência; enumerar campos de identidade e instrumentos próprios; rastrear guard de credenciais, redirects/proxy e exceções; manter explícitos limites de deployment/collector e ausência de execução. Atendidos por leitura estática e referências fixadas no relatório.
- Atualizados README, CHANGELOG, ficha Freenet, inventário de candidatos, ETAPA-00 e prontidão P23. Sem mudança de nota, arquitetura, dependência ou snapshot.
- Sem build, teste, nó, tráfego ou acesso ao collector. Gate A00 e matriz N/D permanecem.
