# Registro A00 P459 — controle de saída UDP pública

- **Objetivo:** acrescentar evidência de bloqueio UDP aos ensaios P456/P457, relevante para perfis que usam QUIC.
- **Escopo:** consultar `example.com` por UDP no resolvedor público documentado pela [Cloudflare](https://developers.cloudflare.com/1.1.1.1/infrastructure/network-operators/). Confirmar a resposta no runner antes e depois. No contêiner, exigir erro de rede ou host inalcançável antes de enviar o datagrama.
- **Riscos:** o teste depende da disponibilidade do resolvedor e de saída UDP no runner. Cobre um destino IPv4. Uma falha no controle positivo impede o aceite do teste.
- **Interfaces:** sondas Rust sintéticas nos contêineres e no fixture de build. Sem execução de candidatos.
- **Aceite:** resposta DNS válida no host e negação de rota em ambos os peers e no build offline. Registrar o resultado da CI.
- **Arquitetura:** sem mudança de arquitetura. P35 e A00 continuam pendentes.

## Resultado

O [run 49610335368](https://github.com/Coding-BR/ideal-mesh/actions/runs/49610335368) passou. Os dois peers e o build sintético negaram a saída UDP antes do envio. O controle positivo no runner recebeu resposta DNS antes e depois de cada ensaio. Os marcadores de sucesso dos dois testes constam nos logs.
