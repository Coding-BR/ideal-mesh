# Registro A00 P414 — fases externas FMP e internas FSP

Data: 15/12/2026.

- **Objetivo:** esclarecer a diferença entre `PHASE_MSG1` externo FMP e `FSP_PHASE_MSG1/2/3` interno FSP no roteiro P413/P292.
- **Escopo:** leitura estática dos dispatchers e do caminho `initiate_session` → `SessionDatagram` → link FMP cifrado.
- **Risco tratado:** a frase de P413 poderia ser interpretada como ausência de handshake FSP, embora só estivesse excluindo o `PHASE_MSG1` externo observado pelo limiter P405.
- **Interfaces/arquitetura:** documentação apenas. Nenhum código, API, dependência, ADR, snapshot, nota ou arquitetura muda.
- **Aceite:** declarar que setup FSP é necessário para tráfego de dados, mas suas fases internas são transportadas em frames externos FMP `PHASE_ESTABLISHED` e não entram no observador do `handle_msg1` externo.
- **Evidência:** dispatcher do harness separa as três fases FMP; `handle_msg1` inicia o limiter; `initiate_session` envia SessionSetup encapsulado em SessionDatagram; o receive path faz dispatch separado das fases FSP.
- **Resultado:** P413 e P292 esclarecidos por camada. Nenhum teste/build/tráfego foi executado; P292-FIP-02, P35 e Gate A00 permanecem pendentes.

[Análise P414](../analysis/A00-P414-FIPS-V053-FMP-OUTER-VS-INNER-FSP-PHASES-2026-12-15.md) · [P413](../analysis/A00-P413-FIPS-V053-FMP-FSP-SESSION-SETUP-ORDER-2026-12-15.md).
