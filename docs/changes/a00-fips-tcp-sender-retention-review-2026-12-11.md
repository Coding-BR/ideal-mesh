# A00 — retenção de frames TCP no FIPS

Adiciona P66: sob saturação de `packet_channel`, cada reader TCP pode reter um frame no `send().await`; o timeout inbound cobre leitura, não a espera do canal, então o slot inbound fica ocupado até o send resolver. O cap padrão de 256 por instância limita esse fanout, mas valores configuráveis e múltiplas instâncias alteram o total. Revisão estática, sem reprodução ou medição de memória.
