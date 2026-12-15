# Registro A00 P462 — revisão da evidência do laboratório dedicado

- **Objetivo:** reunir as observações P461 de três nós e a revisão de rede P433 para cada par da topologia proposta.
- **Escopo:** verificador Rust offline de arquivos locais, manifesto de exemplo e instruções de coleta. Nenhum candidato ou dispositivo será executado ou configurado.
- **Riscos:** arquivos podem ser falsificados ou atribuídos ao nó errado. A consistência não autentica hardware, isolamento físico ou simultaneidade. A revisão independente permanece necessária.
- **Interfaces:** `mesh-lab-observe dedicated-review MANIFEST`, saída JSON própria. O comando `review` e seu schema permanecem compatíveis.
- **Aceite:** detectar nós, pares ou evidências ausentes, relatórios de capacidade inconsistentes e divergências na revisão de cada par. Não emitir aceite P35 automaticamente.
- **Arquitetura:** sem mudança de arquitetura. G1 e P408 permanecem pendentes.

## Verificação local

Os testes Rust passaram no Windows, incluindo evidência consistente, adulteração, pares ausentes, caminhos inválidos e nós duplicados. A compilação de verificação para Linux passou. A execução física permanece pendente. A CI do commit registra os testes Linux.
