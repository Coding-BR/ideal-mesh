# A00 — buffers de socket TCP no FIPS

Adiciona P67: o FIPS solicita 2 MiB para receive e 2 MiB para send em cada socket TCP; com 256 conexões inbound em uma instância, a soma nominal dos limites é 1 GiB, sem implicar alocação real. O SO pode ajustar os valores; `socket2 0.6.5` converte `usize` para `c_int` sem validação prévia no FIPS. Revisão estática, sem runtime.
