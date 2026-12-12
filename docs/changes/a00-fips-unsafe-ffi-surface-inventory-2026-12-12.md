# Registro de mudança — A00-P109

- **Data:** 12/12/2026
- **Arquivos:** relatório P109 e índices/estado das fichas A00.
- **Mudança:** inventaria lexicalmente a superfície própria `unsafe`/FFI do FIPS v0.5.3 no SHA fixado e agrupa as fronteiras para revisão seguinte.
- **Por quê:** transformar a lacuna ampla de P55 numa fila revisável por módulo, sem confundir presença de `unsafe` com vulnerabilidade.
- **Verificação:** checkout temporário limpo no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; busca estática em arquivos Rust versionados. Resultado: 273 linhas de correspondência em 37 arquivos `src/**/*.rs`, mais 10 linhas fora de `src/`; uma declaração explícita `unsafe extern "C"` em fonte macOS. Sem execução de script upstream.
- **Critérios de aceite:** SHA/perfil registrados; limites de busca explícitos; P55–P58 referenciados sem ampliar as conclusões; matriz e gate mantidos N/D/PENDENTE.
- **Decisão:** documentação apenas; nenhum código/dependência integrado, nenhuma vulnerabilidade nova confirmada e nenhuma arquitetura alterada. Sem build ou testes.
