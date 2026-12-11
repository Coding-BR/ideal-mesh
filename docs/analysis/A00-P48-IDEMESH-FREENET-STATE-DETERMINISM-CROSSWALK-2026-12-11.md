# A00 P48 — cruzamento de estado e determinismo: Ideal Mesh e Freenet

Data: 11/12/2026.

## Escopo e método

Leitura estática das regras vigentes do Ideal Mesh (SPEC v0.9, v0.8 e o trecho histórico v0.7 que continua vigente) e da documentação de contratos no Freenet core v0.2.176, commit `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`. A comparação complementa P47, que mapeou os imports host e o controle de acesso no runtime. Nenhum código, teste, build, contrato ou tráfego foi executado.

## Cruzamento normativo

| Tema | Requisito ou descrição | Evidência Freenet | Resultado para o Ideal Mesh |
|---|---|---|---|
| Dados privados e estado compartilhado | A v0.8 exige E2EE para dados privados, isolamento e mínimo privilégio. O histórico v0.7 exige ACL e autenticação para publicação privada, proíbe anunciar metadados privados globalmente e diz que dados privados não trafegam em claro. A arquitetura menciona contratos versionados e autorização por capacidade. | A documentação chama o estado de contratos de compartilhado e a computação/estado de delegates de privado por nó. O par host de leitura de estado devolve somente o que o nó já possui; o caminho revisado em P47 aceita qualquer ID de contrato local de 32 bytes e não consulta `origin_contracts` nem uma allowlist. | Não há política normativa do Ideal Mesh que classifique todo estado de contrato como público ou privado. Portanto, a leitura ampla não prova uma violação por si só. Também não demonstra confidencialidade para estado arbitrário: antes de adoção, definir classificação, autorização de leitura e como E2EE protege qualquer conteúdo privado que passe por estado compartilhado. Não tratar a ausência de filtro de origem como ACL de confidencialidade. |
| Determinismo e relógio | As especificações do Ideal Mesh consultadas não definem uma regra própria de determinismo para funções de atualização de estado replicado. | O Freenet documenta que `update_state` deve depender de suas entradas para que réplicas convirjam. Proíbe, por política, ler o relógio do host em contratos: a chamada está deprecada e deve passar a trapar em versão futura. Na versão examinada, o import ainda existe e o uso atual não é bloqueado; há diagnóstico/aviso na carga. Delegates não são replicados, têm estado privado por nó e podem usar o relógio. | A política do Freenet está documentada, não é uma lacuna desconhecida do próprio Freenet. P47 já registrava corretamente que a chamada ainda é possível neste commit; P48 qualifica que isso não é permitido como desenho futuro para contratos, enquanto delegates são uma exceção deliberada. Para o Ideal Mesh, se adotar estado replicado, decidir explicitamente se funções que o alteram serão determinísticas e se relógio de host ficará excluído. |
| Aleatoriedade host | Nenhuma regra explícita sobre aleatoriedade em estado replicado foi encontrada nas cláusulas normativas consultadas. | `freenet_rand` aparece como RNG no namespace host geral e o import está registrado para contratos e delegates no caminho mapeado em P47. A documentação arquitetural consultada não define restrição equivalente à do relógio para uso por contratos. | O efeito da aleatoriedade sobre convergência permanece não avaliado. Tratar como decisão aberta; não inferir que `rand_bytes` é determinístico ou que pode influenciar estado replicado sem consequências. Se a convergência for requisito, a origem aleatória precisará integrar as entradas autenticadas ou um mecanismo determinístico definido pelo protocolo. |
| Autorização granular | O Ideal Mesh prevê autorização por capacidade, módulos isolados e mínimo privilégio, mas as fontes consultadas não especificam um manifesto ou grants independentes para cada função host. | P47 encontrou gates ligados ao papel da instância, ao delegate e ao usuário; não encontrou concessões por operação host. | Lacuna de desenho a resolver em ADR antes de usar a execução de código como fronteira de segurança. A evidência atual não basta para afirmar conflito normativo, porque a granularidade ainda não foi definida pelo Ideal Mesh. |

## Correção de leitura e evidência

P47 descreve os imports de relógio e aleatoriedade como disponíveis no commit auditado. Para o relógio, isso precisa ser lido junto da política já explícita na documentação upstream: contrato não deve chamá-lo, embora o runtime atual ainda aceite a chamada; delegate pode. Para aleatoriedade, a política para estado replicado não foi encontrada e permanece em aberto. Não foi confirmada vulnerabilidade.

Fontes Ideal Mesh: [SPEC v0.9](../SPEC-v0.9.md), [SPEC v0.8](../SPEC-v0.8.md), [histórico v0.7](../historico/SPEC-v0.7.txt), em especial as cláusulas de publicação privada e privacidade operacional; [P47 — imports host e permissões](A00-P47-FREENET-WASM-HOST-API-PERMISSION-REVIEW-2026-12-11.md).

Fontes upstream no commit fixado: [modelo compartilhado de contratos e delegates](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/docs/architecture/contracts/README.md#L1-L8), [namespaces host](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/docs/architecture/contracts/README.md#L258-L276), [política de relógio e convergência](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/docs/architecture/contracts/README.md#L278-L321), [diagnóstico atual e depreciação futura](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/docs/architecture/contracts/README.md#L339-L362), [estado privado de delegate e leitura local](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/docs/architecture/contracts/README.md#L364-L391).

## Decisões pendentes antes de qualquer adoção

1. Definir quais dados podem compor estado compartilhado e como dados privados são cifrados e autorizados.
2. Definir determinismo para atualizações replicadas, incluindo relógio e aleatoriedade fornecidos pelo host.
3. Decidir se capacidades serão concedidas por módulo, função host, usuário ou combinação desses escopos.
4. Derivar testes negativos para leitura de estado, isolamento entre usuários/delegates e divergência causada por entradas variáveis.

Sem alteração dos requisitos normativos nem da arquitetura nesta rodada; snapshots permanecem iguais. Gate A00 continua PENDENTE e nenhuma dependência ou código foi aprovado. Revisão somente documental, sem build/teste/runtime e sem recomendação de adoção.
