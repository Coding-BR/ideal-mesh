# A00 — MMP e backpressure de ingresso FIPS

Adiciona P62 como complemento de P59. A leitura estática confirma que MMP coleta e relata métricas, ECN marca congestionamento no encaminhamento, e os rate limits configuráveis limitam handshake/abertura de sessão. Nenhum desses mecanismos limita `DataPacket` autenticado nem a fila mesh→TUN no caminho examinado. P59 permanece condicional; sem build, testes ou runtime e sem mudança de arquitetura.
