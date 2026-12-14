# Registro de mudança — rate limiter no fluxo de renovação Relay (P267)

- **Data:** 14/12/2026.
- **Objetivo:** delimitar o que #6849 contorna e o que permanece quando uma reserva Relay é renovada.
- **Escopo:** leitura estática do handler, dos rate limiters e do teste proposto no PR #6849, no estado do `master` consultado.
- **Resultado:** #6849 envolve a checagem do teto global em `!renewed`, mas a chamada de rate limiters permanece incondicional após as verificações de capacidade. O teste usa `Config::default()` e não exercita bucket customizado esgotado. Isso delimita cobertura, sem classificar a política de frequência como defeito.
- **Arquivos:** relatório P267; `README.md`; `CHANGELOG.md`; `docs/audit/ETAPA-00.md`; `docs/audit/MATRIZ.md`; `docs/audit/CANDIDATOS.md`; `docs/audit/FICHA-RUST-LIBP2P.md`; este registro.
- **Verificação:** leitura da fonte no SHA `7105dc9`, do diff/teste do PR e de estado/checks públicos consultados em 14/12; `git diff --check`. Nenhum checkout, teste, build ou execução foi feito.
- **Limites:** a semântica desejada para renovações com rate limiter customizado fica para especificação do Ideal Mesh. Nenhuma nota, seleção, dependência, ADR, snapshot ou arquitetura foi alterada; Gate A00 permanece PENDENTE.
