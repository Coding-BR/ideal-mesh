# Registro de mudança — fronteira do runtime Ideal Mesh (P304)

- **Data:** 14/12/2026.
- **Objetivo:** determinar se os critérios de integração de P292-FRE-03 podem ser exercitados no código próprio existente.
- **Escopo:** inventário estático de `Cargo.toml`, crate Rust, testes reconhecidos em P295, README, SPEC-v0.9, ADR-0005 e snapshot v0.9; refina P292-FRE-03. Nenhum código executável, dependência ou snapshot foi alterado.
- **Interfaces afetadas:** documentação de plano e auditoria; nenhuma interface de rede, armazenamento ou criptografia.
- **Riscos e limites:** inventário é estático e não substitui execução futura. Os testes upstream Freenet revisados em P301–P303 não são testes do Ideal Mesh.
- **Critério de aceite:** plano distingue cobertura upstream de comportamento próprio e condiciona os testes de aplicação à decisão Gate A00/ADR e à futura implementação; nenhum candidato recebe score ou seleção.
- **Resultado:** o workspace atual contém somente a ferramenta Rust `mesh-architecture`; não contém daemon, cliente Freenet, contratos da aplicação ou código de cifra. Todos os 21 nós do snapshot v0.9 seguem `planned`. Gate A00 permanece pendente.
- **Verificação:** leitura dos arquivos e `git diff --check`; nenhum teste, build, benchmark, importação de código ou atualização do snapshot foi realizado.
