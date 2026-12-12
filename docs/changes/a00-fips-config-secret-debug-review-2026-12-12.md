# A00 P162 — representação Debug da configuração FIPS

- **Data:** 12/12/2026
- **Objetivo e escopo:** verificar se os tipos públicos de configuração FIPS `v0.5.3` redigem a identidade secreta quando formatados para diagnóstico; cruzar com o requisito Ideal Mesh de não registrar segredos.
- **Mudanças:** criado relatório P162; ficha FIPS aponta que `IdentityConfig`, `NodeConfig` e `Config` derivam `Debug` incluindo `nsec`, com comparação ao `Debug` redigido do tipo `Identity`.
- **Efeito e limites:** exposição condicional confirmada se consumidor formatar ou registrar configuração que contenha `nsec`. Nenhum log automático correspondente foi localizado no trecho de inicialização examinado; nenhum valor de segredo foi usado e consumidores externos não foram auditados.
- **Verificação:** leitura estática do checkout no SHA `f4a5b4a8e61e340e6be7551608109a5c399f8353`. Nenhum teste, build ou daemon executado.
- **Decisão:** FIPS permanece ficha parcial, notas N/D, sem adoção; gate A00 pendente.
- **Arquitetura e snapshots:** sem mudança.
