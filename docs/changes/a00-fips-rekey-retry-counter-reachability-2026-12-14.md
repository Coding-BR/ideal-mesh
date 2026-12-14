# Registro de mudança — retries de rekey FMP e alcance do counter (P268)

- **Data:** 14/12/2026.
- **Objetivo:** determinar se tentativas repetidas de rekey com falha recebem um limite agregado antes da faixa ARM32 `2^32 + 1`.
- **Escopo:** leitura estática da máquina FMP no FIPS `master` SHA `10c95bf451af0ee4115f55a8a126242eec0b91aa`, dos defaults e dos testes-fonte FMP.
- **Resultado:** cada tentativa expira em 30s, mas um link com epoch atual não é encerrado por essa expiração; o ciclo retorna a `Idle`, conserva o counter e permite retry após backoff limitado por `hold = 120s`. `seal` continua usando o epoch atual durante `Init` e só recusa no `hard`, muito acima de `2^32`. Os testes cobrem poucas tentativas e counters artificiais reduzidos, sem executar o cenário combinado em 32 bits.
- **Arquivos:** relatório P268; `README.md`; `CHANGELOG.md`; `docs/audit/ETAPA-00.md`; `docs/audit/MATRIZ.md`; `docs/audit/CANDIDATOS.md`; `docs/audit/FICHA-FIPS.md`; este registro.
- **Verificação:** `git ls-remote` confirmou que o `master` consultado ainda aponta ao SHA fixado. Revisão estática de fontes e testes upstream; depois, `git diff --check`. Nenhum teste, build, benchmark, tráfego ou código de candidato foi executado.
- **Limites:** não demonstra que um deployment sustenta essa sequência, que dois peers reais permanecem no mesmo epoch por esse tempo ou que replay seja explorável por um observador. Não houve alteração de código, pontuação, dependência, arquitetura, ADR ou snapshot; Gate A00 permanece PENDENTE.
