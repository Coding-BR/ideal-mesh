# Registro A00 P456 — experimento sintético de isolamento na CI

Data: 15/12/2026.

- **Objetivo:** medir uma alternativa de isolamento de rede e arquivos para revisão do plano P35 em runner Linux hospedado.
- **Escopo:** dois contêineres descartáveis com executáveis sintéticos Rust, sem rede Docker, interfaces veth exclusivas, raiz somente leitura, usuário sem privilégios e capacidades removidas.
- **Riscos:** contêineres compartilham o kernel do runner. O teste não aceita a bancada, não executa candidatos e não comprova isolamento contra escape de contêiner. Só roda na CI hospedada com habilitação explícita.
- **Interfaces:** teste Linux ignorado por padrão e etapa de CI. Sem alteração do host local ou da arquitetura do produto.
- **Aceite:** comunicação entre peers, negação a endpoints sintéticos do host com controles positivos, ausência de rotas padrão, inspeção das restrições dos contêineres e limpeza dos recursos criados.

## Resultado

O [run hospedado](https://github.com/Coding-BR/ideal-mesh/actions/runs/49605417342) executou o teste sintético com sucesso. A CI confirmou as restrições dos processos, a comunicação entre peers e a negação aos controles sintéticos do host. Não houve execução de candidatos. [Evidência e limites](../analysis/A00-P456-HOSTED-CONTAINER-ISOLATION-EXPERIMENT-2026-12-15.md).
