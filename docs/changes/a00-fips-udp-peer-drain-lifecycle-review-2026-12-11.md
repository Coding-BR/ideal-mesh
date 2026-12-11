# A00 — ciclo de vida do drain UDP por peer no FIPS

Adiciona P69: cada thread de receive UDP conectado mantém um batch de 50 KiB de buffers de payload; no default de 128 peers, isso soma 6,25 MiB, sem contar metadados, pilhas ou sockets. O drain usa `blocking_send`; o stop via self-pipe não interrompe um envio já bloqueado, então a liberação pode aguardar capacidade no canal ou seu fechamento. A remoção solicita shutdown, mas não prova vazamento permanente. Revisão estática, sem runtime.
