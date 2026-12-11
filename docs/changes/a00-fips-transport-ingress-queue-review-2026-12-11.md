# A00 — fila de ingresso transport→Node FIPS

Adiciona P64: o canal compartilhado usa `tokio::mpsc::channel` com capacidade configurável por mensagem (default 1024), e readers aguardam espaço com `send().await`. A configuração não valida `packet_channel`; zero ou acima do máximo do Tokio pode causar panic no start. O limite não cobre bytes nem filas downstream P63/P59. Revisão estática, sem runtime.
