# A00 — fila de retorno do worker de decrypt FIPS

Adiciona P63: a fila de entrada de cada decrypt worker é limitada a 32768 mensagens e descarta no excesso, mas os resultados autenticados seguem para um canal Tokio `unbounded_channel` que retém buffers `Vec<u8>` completos. Se o pool Unix produzir mais rápido que o `rx_loop` consumir, há risco condicional de crescimento de memória. Revisão estática; sem reprodução, teste ou mudança de arquitetura.
