# Registro de mudança — A00-P110

- **Data:** 12/12/2026
- **Arquivos:** relatório P110 e índices/estado das fichas A00.
- **Mudança:** revisa estaticamente as nove chamadas `unsafe` do caminho próprio de socket Netlink no gateway Linux e os limites do parser de confirmação.
- **Por quê:** avançar o inventário P109 com um recorte de código concreto e separar essa fronteira do achado transitivo P57.
- **Riscos/interfaces:** FFI libc para Netlink, descritores, batches e respostas; behavior de kernel/capabilities, parser do cleanup em `rustables` e outros alvos permanecem fora do escopo.
- **Verificação:** leitura estática da fonte no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; nove usos `unsafe`, tamanhos/limites e parsing relacionados revisados. Sem build, testes, Miri, sanitizer, fuzzing ou syscall real.
- **Critérios de aceite:** validar vida útil/tamanho dos ponteiros; ownership do FD; limite de envio; truncagem antes do parse; não ampliar P57.
- **Decisão:** nenhuma discrepância de memória própria confirmada neste recorte; isto não fecha a auditoria do FIPS. Sem alteração de código, dependência, arquitetura ou notas. Gate A00 PENDENTE.
