# A00 — fila mesh→TUN sem capacidade finita

Adiciona P59 à ficha FIPS. Um `DataPacket` só chega à fila mesh→TUN após a sessão estar estabelecida e o decrypt autenticado, mas `TunTx` usa `std::sync::mpsc::channel()` sem capacidade máxima; o writer ou embedder consome a fila separadamente. A opção `node.buffers.tun_channel` limita apenas TUN→Node. Peer autenticado que produza acima da taxa de consumo pode acumular vetores e pressionar a memória, sem reprodução ou medição. A API app-owned usa a mesma fila sem limite. Revisão estática; sem mudança de arquitetura.
