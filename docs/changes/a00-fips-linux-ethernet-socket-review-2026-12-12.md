# Registro de mudança — A00-P118

- **Data:** 12/12/2026
- **Arquivos:** relatório P118 e índices/estado das fichas A00.
- **Mudança:** revisa ownership do AF_PACKET, flags de FD, chamadas de socket/ioctl, buffers e conversões de MTU no Linux.
- **Por quê:** continuar as fronteiras de transporte próprias `unsafe`/FFI priorizadas pelo P109 após os recortes UDP.
- **Riscos/interfaces:** FD AF_PACKET sem `SOCK_CLOEXEC` pode ser herdado por subprocesso executado com o socket ativo; narrowing de MTU pode produzir zero para 65.536. Efeitos locais condicionais, sem memória corrompida ou gatilho remoto demonstrados.
- **Verificação:** código e testes-fonte do SHA FIPS `f4a5b4a8e61e340e6be7551608109a5c399f8353` lidos. Sem build, testes, Miri, sanitizer, processos filhos ou tráfego.
- **Critérios de aceite:** seguir ownership/flags; comparar tamanhos e durações FFI; rastrear truncagem até parser; não atribuir herança ou impacto remoto sem condição demonstrada.
- **Decisão:** recomendar `SOCK_CLOEXEC`, conversões validadas de MTU/buffers e tratamento explícito de truncagem. Nenhum código externo, dependência ou arquitetura foi alterado.
