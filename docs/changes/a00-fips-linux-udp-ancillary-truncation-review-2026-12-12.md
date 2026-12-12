# Registro de mudança — A00-P113

- **Data:** 12/12/2026
- **Arquivos:** relatório P113 e índices/estado das fichas A00.
- **Mudança:** registra a fronteira `SO_RXQ_OVFL`/`recvmmsg`, a falta de alinhamento expresso do buffer `cmsghdr` e o encaminhamento sem examinar `MSG_TRUNC`.
- **Por quê:** continuar o inventário P109 nas fronteiras UDP Linux alcançadas por datagramas.
- **Riscos/interfaces:** recepção UDP, ancillary data e dispatch FMP. Alinhamento condicional não medido; truncagem posterior tem validação de tamanho/autenticação estática, sem bypass confirmado.
- **Verificação:** fonte FIPS SHA `f4a5b4a8e61e340e6be7551608109a5c399f8353` lida com testes-fonte pertinentes. Sem build, teste, Miri, sanitizer, fuzzing ou tráfego.
- **Critérios de aceite:** seguir storage e flags de `recvmmsg` até o parser; diferenciar truncagem do buffer de aceitação FMP; registrar cobertura não executada.
- **Decisão:** recomendar alinhamento explícito e tratamento das flags para revisão upstream; nenhum código externo, dependência ou arquitetura foi alterado.
