# A00 P104 — acesso e retenção de dados no dashboard Freenet

Data: 12/12/2026

## Escopo

Leitura estática do dashboard público Freenet no commit `a293c7d9f25a8121d118680a8eeb4697eb5d9322`, identificado como `main` na consulta de 12/12/2026, mais consulta somente leitura à interface pública e a um guia operacional público. Sem acesso ao host, ao banco ou ao coletor; sem requisições à API/WebSocket, build, teste ou execução do servidor.

## Dois armazenamentos, fronteiras diferentes

- O servidor do dashboard aponta por padrão para `/mnt/media/freenet-telemetry/logs.jsonl`, o mesmo caminho citado nos relatos do coletor. O código descreve um tailer que empurra eventos aos clientes WebSocket; o serviço escuta em loopback por padrão e comenta que navegadores chegam pelo caminho same-origin `/ws` do reverse proxy ([caminho e fronteira do WebSocket](https://github.com/freenet/freenet-telemetry-dashboard/blob/a293c7d9f25a8121d118680a8eeb4697eb5d9322/ws_server.py#L2157-L2247)). Isso descreve o desenho no código, não confirma a configuração efetiva do proxy.
- O dashboard mantém um segundo armazenamento persistente: SQLite em `/var/www/freenet-dashboard/telemetry.db` por padrão. A tabela `events` guarda campos separados para `peer_id`, `tx_id` e contrato, além da coluna `data` com o evento JSON completo. `insert_event` serializa o dicionário inteiro ([schema e default do banco](https://github.com/freenet/freenet-telemetry-dashboard/blob/a293c7d9f25a8121d118680a8eeb4697eb5d9322/telemetry_db.py#L2157-L2245), [gravação do evento completo](https://github.com/freenet/freenet-telemetry-dashboard/blob/a293c7d9f25a8121d118680a8eeb4697eb5d9322/telemetry_db.py#L2795-L2823)).
- O código define retenção padrão de 24 horas para esse banco e diz que a exclusão é feita em lotes. Os comentários registram que a janela de 7 dias já passou de 300 GB e encheu o disco; em outra medição histórica, a janela de 24 h ocupava 157 GB de um volume com 168 GB livres, e 48 h não deixariam margem para uma nova duplicação da rede. São justificativas históricas no código, não capacidade ou uso atuais confirmados ([retenção e lotes](https://github.com/freenet/freenet-telemetry-dashboard/blob/a293c7d9f25a8121d118680a8eeb4697eb5d9322/telemetry_db.py#L2181-L2223)).

## O que o público vê e como o arquivo bruto é descrito

O site [telemetry.freenet.org](https://telemetry.freenet.org/) serve publicamente uma interface de rede que oferece topologia, pesquisa por prefixo de ID de contrato e painéis de desempenho, versão, sistema operacional, recursos e verificações ([estrutura da interface](https://github.com/freenet/freenet-telemetry-dashboard/blob/a293c7d9f25a8121d118680a8eeb4697eb5d9322/index.html#L1228-L1250)). O código do servidor mantém histórico de eventos em memória e define um subconjunto inicial enviado aos clientes; portanto, há uma superfície pública de telemetria derivada. Isso não prova que visitantes recebam acesso direto ao arquivo bruto ou a todo o conteúdo do banco.

Um guia operacional público, cuja última atividade exibida é de 06/03/2026, diz que os arquivos brutos pertencem ao grupo Unix `freenet`, têm permissão `0640` e são lidos por SSH por membros autorizados ([guia de acesso](https://gist.github.com/sanity/3c9220065c95fb35e6a3ba5ff1d1c4ff)). É evidência de uma política documentada naquela data, não verificação das permissões ou dos integrantes atuais no host.

## Retenção do JSONL continua sem definição confirmada

As fontes públicas não concordam claramente sobre a história do arquivo bruto: o guia operacional diz que o log acumula todos os eventos desde o início da coleta; relatos posteriores documentam rotações de aproximadamente 5 GB; e o comentário do código do dashboard afirma que o JSONL mantém janela comparável à retenção de 24 h do banco. Essas afirmações podem refletir épocas ou camadas distintas. Não foi localizada nesta revisão uma configuração atual de exclusão/rotação do JSONL nem um estado de deployment que resolva a diferença. P103 cobre as medições históricas e limita a projeção de 2,9 TB/dia à versão/modelo antigos.

O que se pode afirmar com precisão é que o **código do dashboard define 24 h como retenção padrão da cópia SQLite**, enquanto o **guia descreve acesso restrito ao bruto e o site público expõe uma interface derivada**. Retenção em produção, overrides, autenticação/configuração do reverse proxy, backups, criptografia em repouso e conjunto exato de campos enviados ao navegador continuam sem verificação. Não classifiquei essa separação intencional como vulnerabilidade.

Para o Ideal Mesh, tratar arquivo bruto e dashboard público como produtos de dados diferentes: documentar qual subset pode ser público, limitar campos/identificadores nos eventos enviados ao navegador e fixar retenção e autorização de cada cópia antes de ativar coleta centralizada.

A00 permanece PENDENTE; matriz N/D. Sem decisão de adoção, alteração arquitetural ou classificação de vulnerabilidade.
