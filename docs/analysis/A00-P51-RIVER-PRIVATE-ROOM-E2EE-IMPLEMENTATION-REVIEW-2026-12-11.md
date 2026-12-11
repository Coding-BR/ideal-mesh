# A00 P51 — implementação de E2EE em salas privadas do River

Data: 11/12/2026.

## Escopo

Leitura estática do repositório público `freenet/river`, branch `main`, commit `0086047c94cf6fa01375478508bb668761fd9660`. O objetivo é verificar se uma aplicação real cifra conteúdo privado antes de colocá-lo no estado compartilhado de um contrato Freenet e registrar os limites observáveis dessa proteção. O clone foi mantido em cache separado e não foi modificado. Nenhum teste, build ou runtime foi executado; não houve auditoria formal das primitivas ou dependências criptográficas.

## Caminho da mensagem privada

O tipo `RoomMessageBody::Private` armazena ciphertext, nonce, versão do segredo e identificadores de conteúdo. No cliente, `SealInput::seal` codifica texto, resposta ou ação e cifra o conteúdo com AES-256-GCM sob o segredo da sala antes de criar esse corpo privado. O fluxo da conversa escolhe esse caminho quando a sala tem um segredo, constrói a mensagem e só depois a entrega ao outbox para assinatura pelo delegate. O caminho público continua construindo corpo em claro para salas públicas. [Tipo de mensagem](https://github.com/freenet/river/blob/0086047c94cf6fa01375478508bb668761fd9660/common/src/room_state/message.rs#L634-L660) · [Cifragem no cliente](https://github.com/freenet/river/blob/0086047c94cf6fa01375478508bb668761fd9660/ui/src/components/conversation/seal.rs#L28-L83) · [Seleção antes do outbox](https://github.com/freenet/river/blob/0086047c94cf6fa01375478508bb668761fd9660/ui/src/components/conversation.rs#L1734-L1815) · [AES-GCM e nonce](https://github.com/freenet/river/blob/0086047c94cf6fa01375478508bb668761fd9660/common/src/ecies.rs#L304-L318)

Isso demonstra o padrão de aplicação necessário para o Freenet: o estado compartilhado pode conter o ciphertext, mas a confidencialidade do payload vem da cifra aplicada pela aplicação, não de uma ACL de leitura do contrato. O caminho observado entrega o corpo já cifrado à etapa de assinatura e publicação; não prova, por si só, a segurança de todas as entradas, da biblioteca AES-GCM, da RNG em todos os alvos ou da validação completa do contrato.

## Distribuição e rotação do segredo

O código comum do River documenta e implementa wraps híbridos X25519 + ML-KEM-1024 por membro. A chave compartilhada do wrap deriva a chave AES-256-GCM que cifra cada versão do segredo da sala; os blobs e wraps são assinados pelo proprietário. A distribuição v2 é construída para membros com chave KEM publicada e validada, sem fallback X25519-only para quem não a publicou. [Construção de wrap híbrido](https://github.com/freenet/river/blob/0086047c94cf6fa01375478508bb668761fd9660/common/src/pq_secrets.rs#L1-L12) · [Encapsulação e wrap assinado](https://github.com/freenet/river/blob/0086047c94cf6fa01375478508bb668761fd9660/common/src/pq_secrets.rs#L77-L98) · [Segredo v2 cifrado e assinado](https://github.com/freenet/river/blob/0086047c94cf6fa01375478508bb668761fd9660/common/src/pq_secrets.rs#L138-L176) · [Verificação de assinaturas](https://github.com/freenet/river/blob/0086047c94cf6fa01375478508bb668761fd9660/common/src/room_state/secret.rs#L630-L705)

Na rotação da UI, o proprietário gera uma nova versão, prepara a chave KEM do proprietário no estado e usa `owner_distribution` para preencher wraps e blobs v2 para os demais membros elegíveis. A documentação do River informa rotação quando muda o conjunto de membros, imediatamente após banimento e sob demanda. Esse desenho remove o acesso de membros banidos às versões futuras quando a rotação é aplicada, mas não apaga cópias ou histórico que eles já obtiveram. [Rotação e distribuição](https://github.com/freenet/river/blob/0086047c94cf6fa01375478508bb668761fd9660/ui/src/room_data.rs#L2008-L2153) · [Modelo de privacidade declarado](https://github.com/freenet/river/blob/0086047c94cf6fa01375478508bb668761fd9660/README.md#L188-L205)

O segredo compartilhado permite a qualquer membro autorizado decifrar o estado e o histórico disponíveis para as versões que possui. O README declara que o projeto não implementa uma ratchet por mensagem como Signal/MLS e, por isso, não oferece a mesma granularidade de forward secrecy entre rotações. Também declara que assinaturas continuam Ed25519; o KEM híbrido para distribuição não torna pós-quânticas as assinaturas de estado.

## Dados que continuam visíveis

O README do River identifica como metadados públicos a existência da sala, o número de membros e a forma da árvore de convites/banimentos, o tamanho e horário aproximado das mensagens e o volume/padrões de atividade. Corpos, apelidos, nome e descrição da sala são os campos que a aplicação afirma cifrar. Essa implementação, portanto, demonstra confidencialidade de conteúdo no estado replicado, não ocultação de metadados ou inobservabilidade. [Tabela de metadados](https://github.com/freenet/river/blob/0086047c94cf6fa01375478508bb668761fd9660/README.md#L207-L216)

## Custódia local observada

Em `RoomData`, o mapa de segredos de sala decifrados está marcado `serde(skip)`, portanto não faz parte da serialização desse objeto. O campo `self_sk` da identidade local, porém, é serializado; os comentários do código dizem que o build atual sempre escreve `Some(..)` e que a chave fica no blob de sala persistido no armazenamento do delegate. A chave KEM privada é derivada do seed Ed25519 e mantida em cache thread-local de até oito entradas; o comentário do código diz que a entrada pode continuar após sair da sala até ser removida da cache ou encerrar a thread, e que a limpeza dos bytes depende de `freenet-crypto`. [Campos persistentes e segredo em memória](https://github.com/freenet/river/blob/0086047c94cf6fa01375478508bb668761fd9660/ui/src/room_data.rs#L258-L365) · [Derivação e cache KEM](https://github.com/freenet/river/blob/0086047c94cf6fa01375478508bb668761fd9660/common/src/pq_kem.rs#L18-L75)

Esta leitura não determinou se o armazenamento do delegate cifra ou protege esse blob em repouso, nem revisou controle de acesso do sistema operacional, backup, recuperação ou migração dessa identidade. Portanto, não afirmo que a chave esteja persistida em claro. Essa fronteira local precisa de avaliação própria para qualquer conclusão sobre proteção do dispositivo ou key management do Ideal Mesh.

## Consequência para o Ideal Mesh

P51 confirma, num cliente Freenet real, a viabilidade do padrão requerido após P50: cifrar no cliente antes de inserir dado privado em estado público compartilhado e distribuir segredos apenas aos membros autorizados. É evidência de uma abordagem implementada, não prova de que o protocolo Freenet fornece confidencialidade automaticamente nem decisão para adotá-lo no Ideal Mesh.

Uma decisão futura ainda precisa especificar e revisar: formato e autenticação do ciphertext; RNG por alvo; identidade e autenticação das chaves de destinatário; geração, armazenamento local, backup, recuperação, rotação e revogação dos segredos; metadados aceitáveis; assinatura pós-quântica ou ameaça que justifique Ed25519; e comportamento de histórico quando um membro sai. O modelo de grupo compartilhado oferece menos forward secrecy entre rotações do que uma ratchet por mensagem.

## Resultado e limites

Não foi confirmada vulnerabilidade nesta leitura. A implementação River demonstra cifragem E2EE de payload no cliente antes da publicação do estado e distribuição híbrida das chaves de sala, com vazamento explícito de metadados e limites de forward secrecy e custódia local. Revisão estática do commit fixado; sem testes, build, runtime, fuzzing ou auditoria das dependências. Sem mudança de arquitetura ou snapshots do Ideal Mesh. Gate A00 permanece PENDENTE.

## Qualificação posterior — P52

A revisão posterior de admissão do contrato encontrou uma lacuna condicionada no primeiro armazenamento de estado completo: `validate_state` não aplica o predicado que filtra corpos públicos não-evento em salas privadas, enquanto o caminho de instalação inicial do Freenet pode persistir os bytes recebidos sem executar o merge River. Veja [P52 — admissão de estado E2EE](A00-P52-RIVER-PRIVATE-ROOM-STATE-ADMISSION-REVIEW-2026-12-11.md). Assim, P51 confirma a cifragem no cliente normal, não uma garantia de que todo estado persistido pelo contrato respeite essa política.
