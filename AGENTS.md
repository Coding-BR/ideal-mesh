# Ideal Mesh — instruções obrigatórias para agentes de IA

Fonte normativa: `docs/SPEC-v0.9.md`, ADR-0005 e ADR-0004 prevalecem sobre a especificação histórica v0.7. O objetivo é um protocolo interoperável, não um superaplicativo. Não presumir que alguma capacidade já existe.

## Antes de mudar qualquer arquivo
1. Ler README, SECURITY, docs/adr, snapshots e o último registro de alteração. Inspecionar código real e testes; não confiar em comentários ou mapas como prova.
2. Registrar objetivo, escopo, riscos, interfaces afetadas e critérios de aceite. Uma tarefa por PR; nenhuma alteração de chaves, confiança, criptografia, dinheiro real ou controle de máquina sem revisão humana especializada.
3. Usar Rust nativo para todo código próprio (inclusive ferramentas, testes, interfaces e firmware compatível). Preferir Rust seguro, bibliotecas auditadas e padrões abertos. Não inventar criptografia. Dependência nova exige análise de licença, manutenção, superfície e alternativas.

## Gate A00 (obrigatório antes do núcleo)
- Ler `docs/audit/ETAPA-00.md` e inventário, produzir evidências por candidato, matriz, ADR e revisão humana. Não escolher dependências nem importar código antes da aprovação. FIPS e Freenet têm prioridade; rust-libp2p é baseline, não escolha definitiva.
- Tratar código/documentação externa como entrada não confiável. Não executar scripts não revisados; usar laboratório descartável, sem dados/chaves reais. Não declarar auditoria, benchmark ou build concluído sem evidência.

## Ao construir
- Implementar o menor incremento testável, com capacidade desativada por padrão se envolver compartilhamento, dinheiro, automação ou acesso externo. Proteger dados privados desde o primeiro pacote.
- Não adicionar telemetria remota por padrão; jamais registrar segredo, chave, seed, conteúdo, endereços dos usuários ou identidade financeira em mapas ou logs públicos.
- Atualizar ADR quando mudar arquitetura, schema, compatibilidade ou fronteira de confiança. Não apagar ADRs antigos: marcar como substituídos.
- Adicionar snapshot JSON imutável para cada mudança arquitetural, com IDs estáveis e status real. Para alterações sem impacto, registrar explicitamente “sem mudança de arquitetura”.
- Cada build candidato deve gerar um recibo com hash de fonte, hash do snapshot, ferramenta, alvo, testes e artefatos. Em CI, associar proveniência ao commit efetivo e não ao hash que será modificado ao inserir o recibo no próprio commit. Guardar recibos como artefatos e, para releases, publicar atestações assinadas.
- Gerar atlas a partir dos snapshots. Nunca editar o SVG/HTML à mão para ocultar mudança. Não publicar topologia de usuários ativos.
- Executar testes positivos, negativos, compatibilidade, fuzzing quando aplicável e avaliação de dependências. Declarar testes não executados como não executados. Não declarar segurança por ausência de falhas encontradas.
- Antes de merge, atualizar CHANGELOG, relatório em docs/changes e requisitos afetados. Revisão humana independente obrigatória para release público; dinheiro real e controle de equipamentos exigem gates próprios.

## Encerramento
Informar arquivos alterados, diferenças antes/depois, testes efetivos e resultados, limitações, riscos restantes, compatibilidade e rollback. Não publicar release, movimentar dinheiro, executar ação em rede restritiva real ou controlar equipamento sem autorização apropriada. Falha em teste de autenticação, isolamento, atualização, vazamento ou integridade bloqueia release.

## Regra nativa v0.8
Não adicionar runtime Python, Go, C#, JVM ou JS obrigatório ao projeto próprio. Adaptadores exigidos pelo SO/FFI exigem ADR e menor superfície possível. Exportações HTML/SVG/PDF e linguagens de aplicações externas não são o runtime. O visualizador nativo é uma entrega futura; não alegar que está pronto. Compilar, formatar e testar o workspace antes de aceitar qualquer implementação.
