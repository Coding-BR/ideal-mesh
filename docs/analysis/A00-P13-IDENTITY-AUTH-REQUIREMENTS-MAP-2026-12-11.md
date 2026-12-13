# A00 P13 — mapa dos requisitos de identidade e autenticação

Data: 11/12/2026
Estado: rastreabilidade documental entre requisitos Ideal Mesh e evidências estáticas P10–P12; sem teste ou integração.

## Referências normativas

- [SECURITY.md](../../SECURITY.md): criptografia e identidade verificáveis em conexões privadas, sem fallback silencioso a plaintext; proteção contra replay/downgrade; rotação/revogação; separação entre chaves de rede, conteúdo e financeiras; armazenamento local e logs redigidos.
- [SPEC v0.9](../SPEC-v0.9.md): mantém as decisões anteriores vigentes, altera a ordem e exige A00 antes do núcleo. G1 prevê protótipo de identidade e transporte autenticados em laboratório.
- [SPEC v0.8](../SPEC-v0.8.md): autenticação, E2EE, isolamento e chaves locais antes de conectividade pública; teste negativo de autenticação/isolamento antes de exposição.
- [SPEC histórica v0.7](../historico/SPEC-v0.7.txt): identidade/dispositivo e políticas na arquitetura; IPC autenticado e autorizado; nomes de serviço autocertificantes e registros assinados; separação, rotação, recuperação e expiração de chaves; controles anti-replay/downgrade e E2EE quando há intermediários.
- [ADR-0001](../adr/0001-foundation.md), [ADR-0002](../adr/0002-names-host.md) e [ETAPA-00](../audit/ETAPA-00.md): sem servidor/identidade central obrigatória; serviço autenticado e autorizado; evidência por candidato e revisão humana antes de adoção.

## Matriz de rastreabilidade

| Requisito do Ideal Mesh | Iroh v1.6.0 — evidência/limite | Veilid v0.5.8 — evidência/limite | Estado para A00 |
|---|---|---|---|
| Identidade criptográfica de peer e autenticação da conexão | Endpoint ID deriva da chave pública; QUIC/TLS autentica o peer. A aplicação continua responsável por permitir/rejeitar o ID. [P11](A00-P11-IDENTITY-KEYS-REVIEW-2026-12-11.md) | ENV0 assina cabeçalho e corpo cifrado; peer info assinado associa `NodeInfo` à chave/ID. A lista de pares permitidos continua sendo decisão de aplicação. [P12](A00-P12-VEILID-PEER-AUTH-BOOTSTRAP-2026-12-11.md) | Evidência estática parcial; não prova a política completa nem o comportamento em rede. |
| Confidencialidade e integridade das conexões privadas; nenhum plaintext silencioso | P10/P11 identificam QUIC/TLS; configuração/aplicação e todos os modos de comunicação do Ideal Mesh não foram exercitados. | ENV0 usa DH para cifrar o corpo e assinatura para autenticar os bytes cifrados; a composição não foi revisada por especialista nem testada. Bootstrap inicial possui mensagens separadas e ainda precisa de análise de privacidade. | Parcial / N/D para requisito de produto. |
| E2EE quando relays ou outros intermediários participam | O código/documentação consultados descrevem relay encaminhando tráfego iroh cifrado; não houve inspeção completa do fluxo de dados ou medição. | Veilid declara rotas privadas, mas P12 rastreou identidade e envelopes, não o caminho completo dos dados por relays. | N/D fora da descrição de desenho. |
| Anti-replay e proteção contra downgrade | A rodada não rastreou os detalhes de replay/0-RTT ou negociação de todas as versões/profiles de Iroh. | ENV0 carrega timestamp/nonce e a recepção consulta timestamps/duplicidade; P208 demonstra que o cache limitado pode esquecer timestamp ainda dentro da janela default e aceitar envelope repetido. P209 segue `AppMessage`: se readmitido e aceito pelo RPC, o callback do app pode ser emitido novamente; efeitos/idempotência do consumidor não foram avaliados. Outros estados e downgrade continuam sem revisão. | Evidência parcial; exige análise e teste negativo. P207 detalha a lacuna normativa para G1; P208/P209 delimitam o filtro e a notificação RPC do Veilid. |
| Identidade de serviço, registro assinado, expiração, sequência, expectativa de identidade e chaves separadas | Iroh fornece identidade de endpoint, mas não se demonstrou o contrato `Mesh Names` nem o ciclo de vida das chaves de serviço. | `NodeInfo`/bootstrap são dados de peer/bootstrap; não equivalem ao registro de serviço definido no histórico do Ideal Mesh. Não foi mapeado o esquema Mesh Names no Veilid. | N/D; precisa de camada/contrato próprio e interoperável. |
| Persistência local, proteção, backup, rotação, recuperação e revogação | Iroh gera chave nova no bind padrão sem chave fornecida; o chamador deve persistir e fornecer a identidade. Adaptador seguro, backup, rotação e revogação não foram auditados. | A identidade do nó é armazenada no TableStore cifrado por chave de dispositivo no ProtectedStore; backend varia por plataforma. P11 documenta que um erro de par incompatível formata a chave secreta; rotação/recuperação ainda não foram mapeadas. | Parcial com risco aberto para Veilid; ciclo de vida completo N/D para ambos. |
| Bootstrap sem provedor obrigatório e autenticidade da fonte inicial | Operação de relays próprios é possível; descoberta e fallback operacional sem serviços compartilhados não foram testados nesta rodada. | A configuração padrão contém chaves públicas de bootstrap; com lista vazia há caminhos v0 e v1 não autenticado do emissor. A identidade assinada posterior prova posse de chave, não a origem/legitimidade do primeiro registro. | Perfil e configuração decisivos; independência operacional N/D. |
| Segredos fora de logs/diagnósticos públicos | `SecretKey::Debug` de Iroh é redigido; não foi feita varredura completa de logs. | O erro retornado no caminho P11 inclui a chave secreta codificada. Se um chamador registrar/apresentar esse erro, pode expor o segredo; esta rodada não rastreou os consumidores. | Risco concreto em aberto; log ou alcance remoto não demonstrados. |
| IPC local autenticado, ACL por operação, capacidade, isolamento e limites | Não faz parte do endpoint P2P revisado. | Não fez parte do caminho `PeerInfo`/envelope revisto. | N/D; requer auditoria separada do daemon/API. |

## Leitura para seleção

Iroh demonstra um bloco de conectividade de endpoint com identidade autenticada; Veilid demonstra mecanismos próprios de peer info, envelope e bootstrap. São funções e fronteiras diferentes. A evidência disponível não permite dizer que qualquer um implemente sozinho a identidade de serviço, a autorização por capacidade, o IPC local, a revogação/recuperação ou todos os requisitos de privacidade do Ideal Mesh.

O risco de formatação de segredo em Veilid deve permanecer aberto até revisão upstream e validação de uma correção. Como o A00 exige criptografia avaliada, testes negativos e revisão humana, nenhum relatório P10–P13 autoriza importar dependência ou iniciar G1.

## Limites

P13 compara requisitos escritos com leitura estática P10–P12. Não executa teste, build, benchmark ou interoperabilidade e não é auditoria criptográfica. As avaliações, decisão e pontuação dos candidatos continuam N/D. Sem mudança de arquitetura ou dos requisitos normativos.
