# Registro de mudança — recomendação de escopo G1 (P378)

- **Data:** 14/12/2026.
- **Objetivo:** apresentar proposta revisável para resolver D1–D8 de P293 e delimitar o primeiro marco autenticado do Ideal Mesh.
- **Escopo:** relatório P378, referência append-only em P293 e resumos de README, CHANGELOG, ETAPA-00, CANDIDATOS e MATRIZ.
- **Resultado:** proposta G1 com dois peers, Linux x86_64 apenas como bancada, identidades sintéticas pré-provisionadas, LAN direta isolada, processo Rust em foreground, payloads sintéticos, métricas sem limiar e sem exposição pública. Smartphone/M1 e daemon/SDK/G2 permanecem fases distintas.
- **Riscos:** o recorte não cobre onboarding de usuário, relay, NAT, disponibilidade multi-plataforma ou operação pública; o relatório os preserva como trabalho posterior e não declara suporte final.
- **Interfaces afetadas:** documentação de produto/aceite. Nenhuma alteração em código, dependências, chaves, confiança, SPEC normativa, ADR ou snapshot.
- **Verificação:** leitura estática de SPEC v0.8/v0.9, histórico M1, P293, workspace e snapshot; `git diff --check` apenas para whitespace. Nenhum teste, build, benchmark ou tráfego executado.
- **Aceite:** este relatório é não vinculante. A SPEC e os critérios só serão atualizados após revisão explícita do titular; Gate A00 permanece pendente.
