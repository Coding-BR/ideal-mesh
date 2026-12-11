# A00 — limite de `FD_SETSIZE` no reader TUN

Adiciona P58 à ficha FIPS. No reader macOS/FreeBSD, `tun_fd` e o FD do pipe são enviados a `FD_SET` sem validação contra `FD_SETSIZE = 1024`. O `libc 0.2.189` fixado indexa um array de tamanho fixo; descritor alto pode gerar panic, encerrando o reader TUN. O wrapper reporta a saída do child e o supervisor não reinicia children em runtime. Risco condicional de disponibilidade, não de corrupção de memória; descritores e limites dependem do ambiente. Revisão estática, sem execução Apple/FreeBSD ou testes. Sem mudança de arquitetura.
