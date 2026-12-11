# A00 — MTU no ingresso mesh→TUN

Adiciona P60 à ficha FIPS. No caminho TCP, o framing limita o payload FMP e os cabeçalhos internos deixam o comprimento usado pelo shim IPv6 abaixo de `u16::MAX`; o cast revisado não apresenta truncagem. A interface TUN defaulta a MTU 1280, mas a criação do writer não preserva esse valor e a escrita Unix/Windows não compara o tamanho do pacote recebido ao MTU local. Um peer autenticado com transporte/TUN maiores pode enviar pacote acima do limite local; o comportamento posterior depende do SO. Revisão estática; sem runtime e sem mudança de arquitetura.
