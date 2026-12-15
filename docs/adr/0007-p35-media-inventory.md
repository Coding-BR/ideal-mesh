# ADR-0007 — inventário de mídia P35

Estado: implementado na ferramenta local, aguardando revisão independente. Data: 2026-12-15.

## Contexto

P427 exige entradas offline com hashes para uma bancada futura. Os recibos de build G0 não inventariam uma árvore arbitrária de mídia de laboratório.

## Decisão

O observador oferece inventário e verificação offline de arquivos regulares. O schema 1 registra o perfil declarado, caminhos relativos, tamanho e SHA-256. A verificação compara o perfil com os valores fornecidos separadamente pelo operador e detecta arquivos ausentes, extras ou alterados. Links e pontos de reanálise são recusados.

## Consequências

O inventário precisa ser protegido e verificado por uma fonte independente. Ele não comprova a origem do commit, a completude das dependências, a licença, a assinatura da mídia ou o isolamento da bancada. A leitura pressupõe uma árvore estável. P35 permanece sem aceite.

Para reverter, reverter o commit P438. O protocolo e seus snapshots permanecem inalterados.

## Complemento P450 — pacotes nativos

O comando `bundle native-verify` compara os arquivos de `native/deb` e o manifesto embarcado com uma referência JSON fornecida pelo operador. O relatório identifica arquivos ausentes, extras e divergentes. A referência e as assinaturas Ubuntu exigem verificação independente. O comando mantém o aceite da bancada como `not_assessed` e pressupõe mídia estável durante a leitura.

## Complemento P451 — hash do inventário

O modo `bundle verify-pinned` recebe o SHA-256 esperado do inventário e o compara antes de percorrer a mídia. O hash deve vir de uma referência independente confiável. Em caso de divergência, a mídia permanece sem verificação.

## Complemento P455 — sequência integrada

`bundle preflight` executa a verificação de inventário fixado antes de conferir pacotes nativos, cache Cargo e índice comparado à coleta pública fixada. A primeira divergência interrompe a sequência. O relatório mantém o aceite da bancada como `not_assessed`. A operação depende de referências confiáveis e arquivos estáveis.
