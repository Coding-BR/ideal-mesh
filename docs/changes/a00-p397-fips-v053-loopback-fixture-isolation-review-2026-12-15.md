# Registro de mudança — isolamento da fixture loopback FMP (P397)

- **Data:** 15/12/2026.
- **Objetivo:** verificar se a fixture P393 pode perder pacotes seletivamente e qual estado do harness persiste após sua limpeza.
- **Escopo:** leitura estática do harness FIPS v0.5.3, SHA `f4a5b4a8e61e340e6be7551608109a5c399f8353`: filas `packet_rx`, registry global, alocação de endereços e `cleanup_nodes`.
- **Resultado:** retirada seletiva via `try_recv` já é usada em testes; `cleanup_nodes` apenas para transports e não remove os senders do registry estático. Endereços únicos evitam colisões, mas uma fixture de quatro nodes deixa quatro entradas residuais.
- **Limites:** observação de higiene do harness; não afeta estado de produção nem demonstra roteamento cruzado. Sem patch, teste, build ou tráfego. P292-FIP-02, Gate A00 e P35 seguem pendentes.
- **Arquitetura:** sem mudança arquitetural, de código ou de dependências.
