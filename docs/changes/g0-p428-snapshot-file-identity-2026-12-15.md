# Registro G0 P428 — identidade dos arquivos de snapshot

Data: 15/12/2026.

- **Objetivo:** impedir que a versão interna de um snapshot aponte para um arquivo diferente daquele usado no recibo.
- **Escopo:** validação de nomes em `architecture/snapshots` na ferramenta Rust e testes correspondentes.
- **Riscos:** arquivos com nome fora do padrão passam a ser rejeitados. Os snapshots existentes seguem o padrão `v<VERSÃO>.json`.
- **Interfaces:** comandos que carregam snapshots, incluindo `check`, `diff`, `atlas` e `receipt`.
- **Critérios de aceite:** aceitar nomes correspondentes, rejeitar divergências e validar o workspace e o atlas existentes.
- **Arquitetura:** sem mudança de arquitetura, schema, snapshots ou fronteira de confiança.

## Resultado

Antes, a ferramenta aceitava um JSON cuja versão interna divergia do nome do arquivo. O recibo resolvia o caminho pela versão e podia calcular o hash de outro arquivo. Agora, o carregamento rejeita a divergência com uma mensagem que indica o caminho e o nome esperado.

Formatação e sete testes passaram localmente. `check` validou nove snapshots, `diff 0.8 0.9` passou e `atlas` reproduziu o arquivo versionado. Os testes usaram Rust 1.98.1 GNU LLVM com o `rust-lld` já instalado. A tentativa com o Rust 1.100.1 padrão falhou por ausência de `link.exe`; a CI usa a versão fixada no projeto. Nenhum candidato A00 ou runtime de rede foi executado. Para reverter, reverter o commit P428.
