# A00 P417 — mapa de evidências da matriz por papel

Data: 15/12/2026. Complemento não vinculante a P408/P409; não atribui notas, não aprova pesos e não seleciona candidato. Revisão documental apenas.

## Objetivo, escopo e aceite

**Objetivo:** converter o princípio “comparar por papel” de P408 em perguntas de evidência que orientem as fichas dos três candidatos prioritários sem criar um ranking entre camadas diferentes.

**Escopo:** pesos atuais da matriz, os papéis de FIPS, Freenet e rust-libp2p registrados em P293/P409, e as lacunas do plano P292.

**Risco:** somar resultados que medem capacidades diferentes, ler papel de biblioteca como propriedade de uma rede completa, ou transformar fonte/CI upstream em nota de comportamento reproduzido.

**Interfaces afetadas:** proposta de avaliação e documentação da matriz. Nenhuma nota, peso, gate, requisito normativo, dependência, ADR, snapshot ou arquitetura muda.

**Aceite:** descrever evidência apropriada a cada papel, manter os três perfis com `N/D`, e deixar explícito que comparação direta e totais dependem de escopo G1 aprovado e execução válida.

## Unidade correta da avaliação

Usar a tupla **(candidato, papel, pin, perfil)**. A evidência só vale para o SHA, as features, o alvo e o cenário descritos no recibo. Mesmo que duas fichas tenham o mesmo cabeçalho, não comparar pontuações se seus papéis ou critérios de aceite forem diferentes.

| Critério atual | FIPS `v0.5.3` — overlay/daemon IP | Freenet `v0.2.177` — serviços/contratos | rust-libp2p `v0.57.1` — biblioteca de transporte/Swarm | Evidência que ainda falta para nota reproduzível |
|---|---|---|---|---|
| **Segurança (25)** | Relacionar ameaças do daemon/túnel a P292-FIP-01–04; observar separadamente replay/rekey, identidade do peer, IPC e gateway. P292 ainda não foi executado. | Avaliar bootstrap/update, isolamento de contratos, rede e telemetria no pin; os gaps P149 e a integração do produto continuam separados. | Avaliar o perfil Noise+QUIC, política de identidade e fronteiras de Relay no pin; a biblioteca não fornece política local do Ideal Mesh. | Semântica G1 aprovada, execução por perfil no P35, análise de segurança e revisão independente. Não converter revisão estática em nota de atendimento. |
| **Descentralização (20)** | Examinar dependências de descoberta, relay e topologia do overlay, além do que o operador controla. Não confundir função VPN/roteamento com descentralização de identidade ou serviço. | Examinar pressupostos de participação, bootstrap, hosted/delegates e disponibilidade de serviços/contratos; separar funcionamento distribuído de dependências de publicação/update. | Examinar apenas mecanismos que a biblioteca oferece (conexões/Relay); topologia, bootstrap, custódia e autoridade dependem da aplicação consumidora. | Definir qual propriedade de descentralização G1 exige e a ameaça correspondente; medir/configurar a mesma propriedade apenas entre candidatos do mesmo papel. |
| **Rust (15)** | Confirmar alcance do código Rust e superfícies FFI/C, `unsafe`, toolchains e geração bindgen no perfil fixado. | Confirmar workspace/crates, toolchains, scripts, submódulos e componentes nativos no perfil fixado. | Confirmar crates/features ativos, dependências criptográficas e builders C/CMake no perfil `noise,quic`. | Fechar SBOMs por perfil e revisar FFI/build do artefato avaliado; linguagem Rust declarada não prova segurança de memória nem reprodutibilidade. |
| **Interop (15)** | Separar compatibilidade interna FMP/FSP de interop com implementações externas; verificar os desvios já anotados e executar contra peers fixados. | Avaliar compatibilidade do protocolo de serviços/contratos e atualização com peers da mesma release; isso não equivale a interop de transporte IP. | Executar o plano exato Noise+QUIC e Relay no SHA do pin. P350 falhou antes dos testes; resultados P352/P354 em `master` não valem como resultado do pin. | Execução interop por papel e versão, com pares, iniciador, features, logs e causas de falha registrados. |
| **Desempenho (10)** | Medir throughput/latência de túnel, custo por peer e rekey para cargas de rede declaradas. | Medir latência/vazão de operações de contrato/serviço, storage e bootstrap definidos. | Medir setup de conexão, tráfego e Relay da biblioteca dentro de um harness da aplicação. | Fixar hardware, carga, repetições, perfil e limites antes da medição. Números de papéis distintos não entram num total comum; hoje não há benchmark comparável. |
| **Licença (10)** | Conferir licença raiz e obrigações do perfil transitivo Linux, incluindo os componentes assinalados em P220–P224. | Conferir licença raiz, crates/workspace, scripts e artefatos de bootstrap/update da release. | Conferir licença da biblioteca, features e dependências ativas, incluindo materiais nativos/build. | Definir a distribuição pretendida e fechar proveniência/obrigações com revisão especializada. Licença incompatível é gate; peso não pode compensar veto. A licença do próprio Ideal Mesh também aguarda decisão P289. |
| **Manutenção (5)** | Revalidar estado do release/pin, processo de release e caminho de correção; P409 adverte que o pin auditado não significa “último upstream”. | Revalidar o pin e o fluxo de release/update; separar checksums/assinaturas presentes de lacunas P149 na instalação real. | Revalidar pin, cadência, CI do release e manutenção do perfil usado; não transferir resultado de `master`. | Rechecagem temporal na fonte upstream, processo de resposta e revisão humana. Os registros locais não estabelecem hoje que algum dos três seja o mais mantido. |

As células da tabela são **perguntas e fontes de evidência**, não notas ou conclusões sobre os candidatos. Para todos os três perfis, resultado dinâmico permanece `N/D` enquanto P35 não for aceito e os critérios G1 não forem aprovados.

## Gates e uso da matriz

1. Aprovar D1–D8 e a relação entre os papéis G1/G2; D5 permanece em revisão conforme P416.
2. Aprovar âncoras, pesos e gates de P408. A tabela ponderada atual não é uma decisão.
3. Avaliar apenas o mesmo papel, pin e perfil; se o requisito do produto ainda não definir o papel, manter `N/D`, sem usar `N/A` por conveniência.
4. Resolver gates de fonte/proveniência, licença, risco crítico e revisão independente antes de qualquer total. A licença e ausência de egress não são compensáveis por outras notas.
5. Executar a evidência de P292 somente na bancada P35 aceita; recibo deve identificar SHA, alvo, features, ferramentas e limites.

## Estado e próximos passos

A matriz continua inteira `N/D`, pesos 25/20/15/15/10/10/5 provisórios e nenhuma seleção. P409 continua sendo a rebaseline de bloqueios; P417 não fecha G1, P35, licença ou qualquer critério de candidato. Nenhum candidato, teste, build, benchmark, script ou rede foi executado nesta revisão.

Na verificação dos links locais da Etapa 00, também foi corrigido o caminho relativo preexistente para o relatório P271; a nota e o conteúdo técnico de P271 não mudaram.

Fontes: [Matriz](../audit/MATRIZ.md) · [P293 — papéis e aceite G1](A00-P293-G1-PRODUCT-ACCEPTANCE-TRACEABILITY-2026-12-14.md) · [P408 — método de pontuação](A00-P408-ROLE-ALIGNED-MATRIX-SCORING-DRAFT-2026-12-15.md) · [P409 — bloqueios](A00-P409-PRIORITY-CANDIDATES-GATE-READINESS-REBASELINE-2026-12-15.md) · [P292 — validação comparativa](A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md) · [P416 — escopo D5](A00-P416-G1-D5-FOREGROUND-AND-PEER-SOCKET-SCOPE-2026-12-15.md).
