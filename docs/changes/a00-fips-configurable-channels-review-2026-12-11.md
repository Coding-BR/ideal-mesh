# A00 — canais configuráveis do FIPS

Adiciona P65: amplia a verificação de `node.buffers` a `packet_channel`, `tun_channel` e `dns_channel` (defaults 1024/1024/64). Nenhum dos três tem validação de capacidade antes de ser passado a `tokio::mpsc::channel`; valores zero ou acima do máximo podem causar panic nos pontos de criação. Saturação aguarda/bloqueia os produtores, mas os limites são por contagem, não por bytes. Revisão estática, sem runtime.
