# Registro de mudança — A00-P119

- **Data:** 12/12/2026
- **Arquivos:** relatório P119 e índices/estado das fichas A00.
- **Mudança:** revisa a duplicação própria do FD TUN Linux, ownership com `File`, close-on-exec e alcance pelo writer de produção.
- **Por quê:** continuar a inspeção de transporte/TUN priorizada pelo inventário P109 após a fronteira Ethernet.
- **Riscos/interfaces:** `dup` entrega FD sem `FD_CLOEXEC`; subprocessos durante o writer ativo podem herdar acesso à fila de pacotes TUN. Condição local, sem filho observado ou gatilho remoto demonstrado.
- **Verificação:** código e testes-fonte do SHA FIPS `f4a5b4a8e61e340e6be7551608109a5c399f8353` lidos. Sem build, testes, Miri, sanitizer, inspeção de processos ou tráfego.
- **Critérios de aceite:** seguir o FD desde empréstimo/dup até seu dono final; verificar flag de exec; não confundir risco de herança com falha de lifetime/memória.
- **Decisão:** recomendar duplicação com `F_DUPFD_CLOEXEC`; revisão da abertura/ioctl dentro da crate `tun` fica como recorte separado. Nenhum código externo, dependência ou arquitetura foi alterado.
