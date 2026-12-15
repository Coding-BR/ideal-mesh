# Registro de mudança — bucket EstablishedLink FMP (P392)

- **Data:** 14/12/2026.
- **Objetivo:** revalidar o inventário de testes de P292-FIP-02 no pin FIPS v0.5.3 e separar os controles wire-level de classe da cobertura multi-peer/refill.
- **Escopo:** busca estática nos testes do Node e leitura de `unit.rs`, `spanning_tree.rs`, `handlers/handshake.rs` e `rate_limit.rs` no SHA `f4a5b4a8e61e340e6be7551608109a5c399f8353`.
- **Resultado:** há controles UDP do handler que comprovam a separação dos buckets Stranger e EstablishedLink. O teste EstablishedLink usa endereços sintéticos em `addr_to_link`, faz três tentativas abaixo do burst padrão e não estabelece/rekey peers ativos; refill, recusa desse bucket, competição multi-peer e recuperação continuam sem fixture integrada localizada.
- **Limites:** análise estática; nenhum teste/build/tráfego executado. Sem mudança de código, snapshot, nota ou seleção. P292-FIP-02, Gate A00 e P35 pendentes.
- **Verificação:** busca no pin local por usos do limiter/refusal e leitura dos controles de classe, helper de topologia e dispatcher de pacotes.
