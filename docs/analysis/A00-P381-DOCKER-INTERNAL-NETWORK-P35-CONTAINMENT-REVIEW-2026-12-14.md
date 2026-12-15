# A00 P381 — contenção Docker para bancada P35 com peers locais

Data: 14/12/2026. Revisão documental do perfil P35 e leitura local read-only do Docker Desktop/firewall. Nenhum contêiner, rede, regra, build, teste ou candidato foi iniciado ou alterado.

## Objetivo, escopo e aceite

**Objetivo:** definir se o Docker Desktop disponível pode oferecer uma rede de dois peers com tráfego local, sem acesso externo, e quais controles ainda precisam ser verificados para P35.

**Escopo:** driver Docker none, rede Docker bridge internal, caminho de rede do Docker Desktop no Windows, política observada do Hyper-V Firewall/Windows Firewall e isolamento de etapas de build.

**Risco:** considerar `--network none` como uma LAN entre peers; considerar `--internal` como bloqueio de qualquer acesso ao host; ou contar o default outbound Allow do WSL como prova do fluxo efetivo.

**Interfaces afetadas:** documentação da bancada P35. Nenhuma interface do Ideal Mesh, arquitetura, SPEC, ADR, dependência, snapshot, nota ou seleção foi alterada.

**Aceite:** propor um perfil que permita peer-to-peer local, negue egress externo e identifique acesso residual ao host; separar documentação, configuração atual e validação ainda necessária.

## Estado local observado

- `docker network inspect none` mostra driver `null`, rede local e nenhum container anexado. A rede existe, mas não foi usada para iniciar workload.
- O processo Docker Desktop ativo está em `C:\Users\adria\AppData\Local\Programs\DockerDesktop\resources\com.docker.backend.exe`.
- A política Hyper-V Firewall ativa do creator WSL está habilitada com `DefaultOutboundAction=Allow`.
- A consulta read-only a regras outbound Block específicas cujo programa ou nome contém Docker/WSL não encontrou uma regra direcionada a esse backend. P341 já documenta uma regra Windows mais ampla cuja aplicação ao caminho do Docker não foi resolvida; não a conto como egress verificado.
- Nenhuma rede interna de laboratório foi criada; não testei conexão entre peers, host ou Internet.

## Semântica documentada e plano candidato

O driver `none` deixa apenas loopback no container, portanto é apropriado para build isolado de cada etapa, mas não conecta dois peers independentes. A opção `--internal` numa bridge user-defined permite comunicação entre containers da mesma rede e remove o default route externo; a documentação também declara que o gateway pode alcançar serviços do host e que o host pode falar diretamente com IPs dos containers. Logo, internal reduz o caminho de saída entre redes, mas sozinho não prova isolamento do host.

No Docker Desktop para Windows, a documentação atual identifica com.docker.backend.exe como proxy de rede e recomenda regras de firewall de host sobre esse processo para restringir rede de VM/container. Ela diz que o tráfego externo de containers é feito por esse backend. O processo binário está presente no host, mas a regra específica e sua eficácia não estão demonstradas.

Para uma futura bancada de dois peers, o plano técnico é:

1. Preparar antes do ensaio a imagem-base identificada por digest, fontes, Cargo.lock, toolchain e cache de dependências; guardar hashes e recibos.
2. Executar cada etapa Dockerfile RUN com rede none e Cargo offline/locked. Não usar Dockerfile ADD remoto nem depender de pull, download ou imagem não pré-carregada durante a fase isolada: RUN --network=none não equivale a bloquear as operações externas do Docker Engine.
3. Conectar os dois peers somente a uma bridge user-defined --internal, sem outra rede, host network, porta publicada, socket do Docker, token, SSH agent ou mount de fonte gravável. Usar diretórios descartáveis de saída separados.
4. Preparar um bloqueio outbound explícito de host para o caminho de rede do backend Docker e confirmar qual executável/perfil a regra cobre. Não reutilizar como prova a regra ampla ambígua de P341 nem assumir o Hyper-V outbound Allow como deny.
5. Antes de qualquer candidato, validar a política efetiva com um ensaio de rede benigno: peers devem alcançar um ao outro; container não deve alcançar destino externo nem serviço do host. Registrar configurações e resultados sanitizados. Esta validação não ocorreu nesta análise.

Fontes Docker: [driver none](https://docs.docker.com/engine/network/drivers/none/) · [rede internal e comunicação com gateway/host](https://docs.docker.com/reference/cli/docker/network/create/#network-internal-mode---internal) · [RUN --network=none](https://docs.docker.com/reference/dockerfile/#run---network) · [roteamento e firewall do Docker Desktop](https://docs.docker.com/desktop/features/networking/#firewalls-and-endpoint-visibility) · [FAQ de firewall por processo](https://docs.docker.com/faqs/platform/#how-can-i-limit-container-internet-access).

## Decisão e limites

O Docker Desktop continua sendo uma alternativa possível para uma futura bancada P35, agora com um perfil local mais específico: bridge interna para os dois peers, build sem rede nas instruções RUN e bloqueio verificável do backend no host. Essa é uma proposta documental, não aceite da máquina. O backend atual não tem uma regra específica cuja eficácia foi demonstrada; o processo não foi isolado e a bridge interna não foi criada.

P35 permanece não aceito até verificar os limites host/container, egress, comunicação inter-peer, imagem/inputs e mounts no ambiente concreto. Não alterei firewall, settings, networks, WSL ou arquivos de sistema; não executei código candidato, build ou teste. Gate A00 segue pendente.
