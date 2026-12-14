# Registro de mudança — liveness do shell durante retries FMP (P269)

- **Data:** 14/12/2026.
- **Objetivo:** qualificar P268 verificando se o shell mantém um peer sem resposta durante backoff de rekey.
- **Escopo:** leitura estática do FIPS `master`, SHA `10c95bf451af0ee4115f55a8a126242eec0b91aa`; RX loop, MMP/rekey handlers, peer ativo, core FMP/MMP e testes-fonte de liveness.
- **Resultado:** rekey próprio suprime reap somente no ciclo `Init` (msg1 enviado, msg2 pendente). Após expiração a máquina volta a `Idle`; o backoff não suprime reap, mas outra tentativa pode começar antes de vencer o timeout configurado. Se o limiar vencer durante `Init`, o handshake limitado a 30 s e um tick de sweep podem adiar a remoção. O timeout default é 30 s e há teste-fonte com valor customizado de 300 s. Tráfego autenticado renova liveness; viabilidade dos retries não foi medida.
- **Arquivos:** relatório P269; `README.md`; `CHANGELOG.md`; `docs/audit/ETAPA-00.md`; `docs/audit/MATRIZ.md`; `docs/audit/CANDIDATOS.md`; `docs/audit/FICHA-FIPS.md`; este registro.
- **Verificação:** fontes do pin consultadas pelo conector GitHub; nenhum build, teste, benchmark ou tráfego executado. `git diff --check` usado para higiene documental.
- **Limites:** não demonstra a interação entre peers reais ou o ritmo até `2^32`; os testes-fonte de timeout, retry do heartbeat e prazo de transporte não cobrem o fluxo integrado de expiração/backoff/reap. Sem alteração de código, pontuação, dependência, arquitetura, ADR ou snapshot; Gate A00 segue PENDENTE.
