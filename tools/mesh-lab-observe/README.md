# Observador de rede do guest P35

Ferramenta Rust de leitura para Linux com `iproute2`. Consulta interfaces, endereços, rotas IPv4/IPv6 e regras de roteamento do namespace atual. Os identificadores e endereços são processados em memória. A saída contém contagens, horário e resultado das verificações de configuração.

As consultas usam a saída JSON de [ip(8)](https://man7.org/linux/man-pages/man8/ip.8.html), [ip-route(8)](https://man7.org/linux/man-pages/man8/ip-route.8.html) e [ip-rule(8)](https://man7.org/linux/man-pages/man8/ip-rule.8.html).

Compile com a toolchain do projeto para o alvo da bancada.

```text
cargo build --locked --release -p mesh-lab-observe
mesh-lab-observe observe > guest-observation.json
```

Execute a segunda linha dentro do guest autorizado. O código de saída `0` indica que as verificações de configuração passaram. O código `2` indica que alguma condição precisa de revisão e o JSON ainda é emitido. O código `1` indica falha na coleta ou entrada inválida.

O perfil verifica uma interface Ethernet conectada além da loopback, IPv4 privado, rotas locais sem gateway, ausência de rotas padrão utilizáveis e regras de roteamento padrão. A avaliação é conservadora e pode exigir revisão de configurações legítimas.

## Limites da evidência

O relatório cobre a configuração observada no namespace do guest naquele instante. Ele não demonstra o tipo do switch Hyper-V, a configuração do host, a ausência de NAT, a comunicação entre peers ou a negação efetiva de acesso externo. O P35 exige verificação independente do host e testes de conectividade com controles positivos. A ferramenta não gera tráfego de teste e sempre registra `lab_acceptance` como `not_assessed`.

Consulte o [plano P427](../../docs/analysis/A00-P427-P35-PRIVATE-HYPERV-LAB-PROPOSAL-2026-12-15.md) antes de preparar a bancada.
