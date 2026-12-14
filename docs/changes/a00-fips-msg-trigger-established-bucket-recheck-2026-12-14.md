# Registro de mudança — gatilho por mensagens e bucket FIPS (P278)

- **Data:** 14/12/2026.
- **Objetivo e aceite:** comparar os gatilhos default do rekey FMP com as entradas da derivação do bucket EstablishedLink e quantificar uma onda de contador alinhado sob perda de resposta.
- **Escopo/interfaces:** revisão estática de `rate_limit.rs`, `node/mod.rs`, `handlers/rekey.rs`, `machine.rs`, `params.rs` e configuração do FIPS `master`, SHA `10c95bf451af0ee4115f55a8a126242eec0b91aa`.
- **Resultado:** a derivação usa `after_secs` e `handshake_max_resends`, não `after_messages`; o FMP começa por tempo ou contador. Em um modelo condicional com 128 peers alinhados, 1.000 quadros/s por peer e todas as respostas perdidas, até 640 `msg1` cabem em 15 s contra 224 tokens no default cheio. Isso indica pressão temporária no limiter, não falha observada.
- **Arquivos:** relatório P278; `README.md`; `CHANGELOG.md`; `docs/audit/ETAPA-00.md`; `docs/audit/CANDIDATOS.md`; `docs/audit/FICHA-FIPS.md`; `docs/audit/MATRIZ.md`; este registro.
- **Verificação:** `git ls-remote` confirmou o pin upstream. Revisão estática e cálculo aritmético; nenhum teste, build, benchmark ou tráfego foi executado. `git diff --check` passou como higiene documental.
- **Limites:** supõe sincronização, ausência de respostas, entrega de todas as cópias e bucket inicialmente cheio; não é tráfego medido, prova de defeito ou exploração. Sem alteração de arquitetura, ADR, snapshot ou seleção; Gate A00 PENDENTE.
