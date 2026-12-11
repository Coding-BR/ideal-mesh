# A00 — buffers UDP por peer no FIPS

Adiciona P68: além do socket wildcard, o fast path default Linux/macOS abre um UDP socket por peer e reaplica 2 MiB receive/send. Com 128 peers, a soma dos valores passados aos setters chega a 516 MiB por uma instância UDP; isso não é teto efetivo nem alocação medida. O setter por peer é best-effort e sem readback; Ethernet Linux configura AF_PACKET e BPF macOS ignora os tamanhos por usar buffer fixo. Revisão estática, sem runtime.
