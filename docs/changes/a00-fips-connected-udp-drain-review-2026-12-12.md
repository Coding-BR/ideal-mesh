# Registro de mudança — A00-P116

- **Data:** 12/12/2026
- **Arquivos:** relatório P116 e índices/estado das fichas A00.
- **Mudança:** revisa o dreno UDP conectado Linux por peer: ownership dos FDs/buffers, EINTR em recvmmsg, truncagem acima do buffer fixo e wakeup por self-pipe.
- **Por quê:** continuar a fila de fronteiras próprias unsafe/FFI do inventário P109, cobrindo a recepção conectada que não era o socket wildcard de P113.
- **Riscos/interfaces:** recvmmsg, poll, SO_REUSEPORT, MTU e parser FMP. Um EINTR local pode encerrar um worker; MTU acima de 1.600 pode perder datagramas grandes. Sem gatilho remoto ou corrupção demonstrados.
- **Verificação:** código e testes-fonte do SHA FIPS f4a5b4a8e61e340e6be7551608109a5c399f8353 lidos. Sem build, testes, Miri, sanitizer, sinais injetados ou datagramas grandes.
- **Critérios de aceite:** seguir o errno ao lifecycle do thread; comparar limites de recepção/envio; checar flags de truncagem e a validação FMP; não atribuir impacto além do demonstrado.
- **Decisão:** recomendar retry EINTR, supervisão do worker e buffer derivado do MTU com tratamento explícito de MSG_TRUNC. Nenhum código externo, dependência ou arquitetura foi alterado.
