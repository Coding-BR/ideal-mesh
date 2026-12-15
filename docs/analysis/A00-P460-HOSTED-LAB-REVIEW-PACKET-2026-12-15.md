# A00 P460 — revisão da alternativa de bancada hospedada

**Documento para decisão humana.** P35 continua sem aceite. A evidência se limita aos ensaios sintéticos executados na CI.

## Evidência reproduzida

| Critério | Evidência | Estado |
|---|---|---|
| Peers em rede interna | P456 cria veth exclusivo entre dois contêineres e confirma conexão nos dois sentidos. Verifica ausência de rota padrão IPv4 e IPv6. | Demonstrado no cenário sintético Linux x86_64. |
| Acesso ao host | Listener no host aceita conexão local de controle. As sondas dos dois peers e do contêiner de build recebem negação de rota ou timeout. | Demonstrado para o endpoint testado. |
| Saída pública | P458 testa TCP IPv4 com controle positivo no runner antes e depois. P459 testa UDP IPv4 com resposta DNS no runner e exige erro de rota antes do envio nos contêineres. | Demonstrado para os destinos testados. IPv6 público permanece sem ensaio. |
| Build offline | P457 falha sem o archive de `itoa`, compila e testa após pré-carga verificada. O script próprio testa acesso ao host e escrita na origem. | Demonstrado com fixture sintético. Os perfis reais continuam sem execução. |
| Privilégios e entradas | Inspeção de usuário, capacidades, raiz somente leitura, ausência de binds e `no-new-privileges`. Cache e saídas em tmpfs; imagem fixada por digest. | Demonstrado na configuração sintética. O kernel e o daemon são do runner. |
| Evidência e limpeza | A CI gera e verifica o recibo de build. Os testes removem seus contêineres e a tag própria; logs não incluem endereços de controle. | Demonstrado no caminho de sucesso. A retenção e a política para artefatos dos candidatos exigem revisão. |

Runs [P456/P457](https://github.com/Coding-BR/ideal-mesh/actions/runs/49608818071) e [P458/P459](https://github.com/Coding-BR/ideal-mesh/actions/runs/49610335368). As verificações sintéticas não demonstram resistência a escape de contêiner, cobertura de todos os destinos, proteção do provedor ou execução de candidatos.

## Decisão de bancada

| Alternativa | Condições para prosseguir |
|---|---|
| Runner hospedado | Revisar confiança no provedor e no kernel compartilhado, política efetiva IPv4/IPv6, limites de recursos, exposição de fontes e recibos, custo e retenção. Definir se a evidência TCP/UDP por amostra é suficiente ou se serão necessários controles adicionais. Restringir a primeira rodada aos perfis e entradas aprovados. |
| VMs privadas P427 | Confirmar capacidade, disponibilidade de Hyper-V e autorização específica para preparação e eventual reinício. Validar switch privado, rotas e controles positivos na bancada criada. ARM32 e dispositivos exigem perfis próprios. |
| Outro laboratório dedicado | Registrar topologia, fronteiras de confiança, recursos, política de saída e controles positivos. Verificar o ambiente concreto antes de executar candidatos. |

O titular escolhe a alternativa e delimita o orçamento. Um revisor independente avalia o modelo de ameaça e as lacunas. O aceite P35 deve identificar o ambiente, os perfis cobertos e as evidências verificadas. A escolha da alternativa autoriza somente a preparação expressamente aprovada.

## Próximas decisões

1. Revisar [D1–D8](A00-P419-G1-D1-D8-OWNER-REVIEW-PACKET-2026-12-15.md), incluindo as [opções de replay](A00-P435-G1-REPLAY-POLICY-DECISION-DRAFT-2026-12-15.md). Registrar aprovações ou ajustes do titular.
2. Revisar [papéis, pesos e gates](A00-P408-ROLE-ALIGNED-MATRIX-SCORING-DRAFT-2026-12-15.md). Manter `N/D` onde não houver evidência suficiente.
3. Após aceite de P35 e autorização de execução, validar os perfis fixados em [P292](A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md) e registrar resultados por papel. A avaliação de segurança e licença e a revisão independente antecedem o ADR de seleção.

[Matriz P35](A00-P35-LAB-HOST-TARGET-MATRIX-2026-12-11.md) · [Plano local P427](A00-P427-P35-PRIVATE-HYPERV-LAB-PROPOSAL-2026-12-15.md) · [Compilação P457](A00-P457-HOSTED-OFFLINE-BUILD-EXPERIMENT-2026-12-15.md).
