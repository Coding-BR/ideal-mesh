# Registro de mudança — localização do teste terminal de nonce (P385)

- **Data:** 14/12/2026.
- **Objetivo:** localizar o menor ponto de teste para semear e observar o nonce de envio em P292-FIP-03.
- **Escopo:** privacidade de `CipherState.nonce` e `NoiseSession.send_cipher`, fixture FMP inline e reserva de counter no FIPS v0.5.3 fixado em `f4a5b4a8e61e340e6be7551608109a5c399f8353`.
- **Resultado:** o módulo já existente `noise/tests.rs` não acessa diretamente o campo privado da sessão. Um `#[cfg(test)]` aninhado em `noise/session.rs` pode construir a sessão com entradas sintéticas e semear `send_cipher.nonce` sem adicionar setter nem alterar a API normal. O teste unitário cobre guard Noise; provar ausência de job/datagrama no Node ainda exige fixture integrada.
- **Riscos/limites:** desenho estático, não compilado; não valida o caminho de despacho nem demonstra resultado de runtime.
- **Interfaces afetadas:** orientação documental P384/P292-FIP-03. Sem código candidato, dependências, arquitetura, SPEC, ADR, snapshot, nota ou seleção alterados.
- **Verificação:** leitura dos arquivos-fonte no SHA fixado e referências por linha; nenhum teste/build executado.
- **Aceite:** ponto mínimo de fixture e limite de cobertura registrados; P292-FIP-03, Gate A00 e P35 seguem pendentes.
