# A00 P306 — Docker Desktop como opção de isolamento para P35

Data: 14/12/2026. **Revisão documental da bancada, consulta read-only da documentação Docker e inventário local de capacidades. Nenhum contêiner, imagem, build ou teste foi iniciado.**

## Evidência e limites

O host atual tem Docker Desktop com backend Linux/WSL disponível. Isso é apenas pré-requisito de ferramenta; a política Windows examinada não demonstra bloqueio de egress e o ambiente não foi validado como laboratório P35.

A documentação do Docker descreve o driver `none` como isolamento completo da interface de rede do contêiner: apenas loopback fica disponível. Na configuração comum do Docker Desktop, contêineres conectados a uma rede enviam tráfego pelo backend do Docker Desktop, que cria as conexões TCP/IP no host e pode ser controlado por firewall. Esses são comportamentos documentados, ainda não verificados por uma execução local neste ambiente. [Driver `none`](https://docs.docker.com/engine/network/drivers/none/) · [Rede no Docker Desktop](https://docs.docker.com/desktop/features/networking/).

`--network none` limita o namespace de rede daquele contêiner; não é prova de isolamento do host, de segurança contra escape, nem de ausência de egress do próprio Docker Desktop ao baixar uma imagem. Também não protege credenciais ou arquivos do host expostos por mounts. O modo “air-gapped containers” é um recurso administrativo separado e não foi considerado disponível. Nenhuma regra de firewall, setting do Docker ou WSL foi alterada.

## Ajuste do procedimento P35

Se o laboratório usar contêiner, a proposta deve fixar imagem por digest e pré-carregar fonte, crates, índices e ferramentas verificados antes da fase isolada. A execução do candidato deve usar `--network none`, sem rede `host`, portas publicadas, socket do Docker, tokens ou credenciais; entrada de fonte e locks montados somente para leitura e saída/cache em área descartável separada. Se faltar qualquer dependência após iniciar offline, parar e registrar a falta, sem fallback de rede.

Antes de aceitar esse contêiner como P35, ainda é necessário verificar a política de egress do backend/host, os limites de acesso aos mounts e a identidade da imagem por digest. Se esses controles não satisfizerem o isolamento definido, usar VM descartável com firewall próprio. O driver `none` é uma opção de implementação do plano, não uma dispensa dos critérios de P35.

P306 não executou candidato nem alterou o procedimento de rede do host. A bancada segue **não pronta**; matriz N/D e Gate A00 PENDENTE.
