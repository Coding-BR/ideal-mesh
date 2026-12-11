# A00 — MTU no envio UDP por worker do FIPS

**Objetivo:** comparar a guarda MTU do envio UDP normal com os caminhos de envio direto por worker e verificar se o encaminhamento recebe a falha.

**Escopo/interfaces:** leitura estática do FIPS v0.5.3 no SHA registrado em P71; `UdpTransport::send_async`, `send_encrypted_link_message_with_ce`, `FmpSendJob` e tratamento de `MtuExceeded`. Nenhuma alteração de código upstream ou arquitetura no Ideal Mesh.

**Risco:** o envio FMP por worker em Unix/UDP enfileira sem comparar o tamanho wire ao MTU e retorna sucesso antes do syscall. Uma falha posterior não alcança o ramo de encaminhamento que sintetiza `MtuExceeded`; entrega, fragmentação ou rejeição pelo SO não foram testadas.

**Aceite desta análise:** rastrear o caminho inline e o caminho worker, incluir limites atuais de TUN/API nativa e qualificar efeitos não observados. `git diff --check`; sem build, testes ou runtime.
