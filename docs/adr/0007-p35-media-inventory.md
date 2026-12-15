# ADR-0007 — inventário de mídia P35

Estado: implementado na ferramenta local, aguardando revisão independente. Data: 2026-12-15.

## Contexto

P427 exige entradas offline com hashes para uma bancada futura. Os recibos de build G0 não inventariam uma árvore arbitrária de mídia de laboratório.

## Decisão

O observador oferece inventário e verificação offline de arquivos regulares. O schema 1 registra o perfil declarado, caminhos relativos, tamanho e SHA-256. A verificação compara o perfil com os valores fornecidos separadamente pelo operador e detecta arquivos ausentes, extras ou alterados. Links e pontos de reanálise são recusados.

## Consequências

O inventário precisa ser protegido e verificado por uma fonte independente. Ele não comprova a origem do commit, a completude das dependências, a licença, a assinatura da mídia ou o isolamento da bancada. A leitura pressupõe uma árvore estável. P35 permanece sem aceite.

Para reverter, reverter o commit P438. O protocolo e seus snapshots permanecem inalterados.
