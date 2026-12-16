# P498 — guia de revisão do titular

Este guia explica as decisões P419, P408 e P497. Nenhuma proposta está aprovada por este documento.

## Primeiro teste

Para comprovar que os aparelhos conseguem trocar mensagens pelo protocolo Ideal Mesh, a opção A de P497 coloca o piloto PC–Android depois da seleção A00 e antes do aceite completo G1. A bancada P35 ainda será necessária para a seleção. O piloto precisa de autorização específica de rede.

A opção B permite discutir uma demonstração independente antes de A00. Ela pode mostrar comunicação local, mas não comprova o protocolo Ideal Mesh. Exige desenho e revisão próprios antes de qualquer execução de rede. A opção C mantém o primeiro ensaio com dois peers Linux.

## Revisar P419

| Decisão | Proposta e efeito |
|---|---|
| D1 | Dois peers Linux no aceite G1. Se o piloto móvel vier primeiro, registrar sua posição separadamente. |
| D2 | Linux x86_64 como perfil de bancada. Android é um perfil adicional, ainda sem suporte de produto declarado. |
| D3 | Identidades sintéticas pré-carregadas apenas no ensaio. Pareamento e recuperação do produto ficam em aberto. |
| D4 | Comunicação direta na LAN isolada. Internet e relay ficam fora desse ensaio. |
| D5 | Processo em primeiro plano. Serviços permanentes e interfaces gerais ficam para outra etapa. |
| D6 | Dados sintéticos e critérios de rejeição definidos previamente. A política de sessão ainda precisa de decisão normativa. |
| D7 | Registrar desempenho sem ranking inicial. Carga, hardware e limites precisam ser definidos antes de comparar resultados. |
| D8 | Manter o ensaio no laboratório. Exposição pública exige revisão e aprovações próprias. |

O titular pode aprovar, ajustar ou manter pendente cada linha. Aprovar a proposta encaminha a revisão independente e não seleciona uma biblioteca.

## Revisar P408

Os pesos propostos são segurança 25, descentralização 20, Rust 15, interoperabilidade 15, desempenho 10, licença 10 e manutenção 5. A escala proposta vai de 0 a 5. Evidência insuficiente recebe N/D. Um requisito obrigatório não atendido impede aprovação mesmo com boa média.

O método compara candidatos do mesmo papel. Uma biblioteca de transporte e uma rede de serviços podem atender necessidades diferentes. Alterar pesos ou critérios muda a avaliação e deve ocorrer antes das medições.

## Bancada e autorização

Ainda não há bancada P35 definida. O PC e o Android permitem um piloto móvel, mas não demonstram por si só a bancada isolada e as evidências exigidas por P35. Uma mudança nesses requisitos precisa de revisão explícita.

Referências [P419](A00-P419-G1-D1-D8-OWNER-REVIEW-PACKET-2026-12-15.md), [P408](A00-P408-ROLE-ALIGNED-MATRIX-SCORING-DRAFT-2026-12-15.md) e [P497](A00-P497-PC-ANDROID-FIRST-SCOPE-OPTIONS-2026-12-16.md).
