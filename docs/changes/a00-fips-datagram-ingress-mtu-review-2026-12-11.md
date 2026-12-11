# A00 — MTU de recepção UDP/Ethernet

Adiciona P61 como complemento a P60. TCP/Tor/Nym/SOCKS5/BLE usam framing com MTU local; UDP e Ethernet limitam no envio, mas recebem em buffers com 100 bytes extras e encaminham frames sem comparar o tamanho com o MTU local. A validação comum FMP só compara o campo declarado ao tamanho recebido. Com MTUs assimétricos e peer autenticado, esses caminhos também podem entregar pacote acima do TUN local; efeito depende do transporte e do SO. Revisão estática, sem runtime ou mudança de arquitetura.
