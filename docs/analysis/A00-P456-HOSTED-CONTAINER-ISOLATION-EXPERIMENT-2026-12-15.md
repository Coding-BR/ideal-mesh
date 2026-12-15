# A00 P456 — experimento sintético em runner hospedado

O experimento avalia uma topologia de dois contêineres no runner Linux hospedado do GitHub. Cada contêiner inicia sem rede Docker e recebe uma ponta de um par veth exclusivo. Os executáveis Rust são sintéticos e não recebem credenciais ou diretórios do host.

## Verificações

- A inspeção do Docker confere usuário sem privilégios, capacidades removidas, raiz somente leitura, ausência de mounts e opção de não elevar privilégios.
- O processo sintético confere sua identidade, capacidades efetivas, permitidas e de bounding, `NoNewPrivs` e a montagem da raiz.
- As duas direções entre peers precisam conectar. Endpoints sintéticos no host precisam aceitar conexões do controle no host e permanecer inacessíveis aos peers.
- As rotas padrão IPv4 e IPv6 são verificadas em cada namespace. A limpeza remove somente os recursos criados pelo teste.

## Limites

A topologia compartilha o kernel do runner. O teste não demonstra proteção contra escape de contêiner, não testa um destino externo real e não comprova isolamento de builds de candidatos. A imagem `scratch` contém apenas os executáveis sintéticos. Nenhum candidato ou instalação P35 é executado.

A execução requer `RUNNER_ENVIRONMENT=github-hosted`, `GITHUB_ACTIONS=true` e habilitação explícita. O teste permanece ignorado na suíte normal. O aceite de P35 exige revisão independente do ambiente e do modelo de ameaça. Consulte a [documentação dos runners](https://docs.github.com/en/actions/concepts/runners/github-hosted-runners) e o [driver none](https://docs.docker.com/engine/network/drivers/none/).
