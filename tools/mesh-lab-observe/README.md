# Observador de rede do guest P35

O [ensaio P479](experiments/p479/README.md) integra relatórios reais de guests emulados à revisão dedicada com controles sintéticos.

O [ensaio P477](experiments/p477/README.md) exercita `observe` e `probe` em dois guests Linux emulados, com controles locais sintéticos.

## Capacidade do laboratório dedicado

Em Linux com GNU `df`, execute `mesh-lab-observe capacity build|peer DIRETORIO` usando um perfil por vez. O relatório informa CPU lógica disponível ao processo, memória e espaço livre no diretório. O código 0 indica metas estimadas atingidas, 2 indica metas não atingidas e 1 indica erro. A coleta não identifica a máquina nem comprova isolamento. Consulte o [plano P461](../../docs/analysis/A00-P461-DEDICATED-LAB-PLAN-2026-12-15.md).

### Revisão dos três nós

Reúna os relatórios em diretório privado e use o [manifesto dedicado](p35-dedicated-manifest.example.json). `physical-evidence.txt` deve registrar, com rótulos sintéticos, a inspeção de máquinas, interfaces, switch e caminhos de gerenciamento. Colete uma observação de capacidade por nó.

Para cada par, crie um subdiretório `build-peer-a`, `build-peer-b` ou `peer-a-peer-b`. Dentro dele, reúna um `manifest.json` no formato do [manifesto de rede](p35-manifest.example.json) e seus arquivos. Nesse manifesto de par, `build` representa o nó à esquerda e `peer` o nó à direita, inclusive no par entre peers. Registre a correspondência física e os destinos em evidência privada para o revisor.

```text
mesh-lab-observe dedicated-review manifest.json
```

O código 0 indica consistência dos arquivos, 2 indica lacunas ou divergências e 1 indica manifesto inválido ou falha de leitura. As metas de capacidade são relatadas separadamente. O relatório inclui hashes e intervalo de observação. O revisor precisa verificar identidade física, origem, destinos, horários e topologia. Arquivos iguais ou coerentes podem ter sido atribuídos incorretamente. O aceite P35 permanece `not_assessed`.

### Revisão de recibo de rodada

Para coletar o comparativo do checkout, grave os dois snapshots e o resultado fora da árvore examinada. Faça a primeira coleta antes da rodada autorizada e a segunda após seu encerramento.

~~~text
mesh-lab-observe checkout snapshot CHECKOUT > ANTES.json
mesh-lab-observe checkout snapshot CHECKOUT > DEPOIS.json
mesh-lab-observe checkout diff ANTES.json DEPOIS.json > checkout-diff.json
~~~

O comparativo inclui arquivos ignorados pelo Git, conteúdo e permissões. Metadados .git são excluídos. Em Unix, o modo inclui os bits de permissão. Nos demais sistemas, registra o atributo somente leitura. Use o mesmo sistema operacional nas duas coletas. Direcione a saída do build para fora do checkout quando ela não fizer parte das mudanças previstas.

Links, arquivos especiais e caminhos ambíguos são recusados. Alterações em caminhos que o P463 não consegue representar também são recusadas. A árvore deve permanecer estável durante cada coleta. Preserve os snapshots e seus hashes em evidência privada para revisão independente. A ferramenta não autentica a máquina, o operador ou o intervalo da rodada.

```text
mesh-lab-observe run-review DIRETORIO PLAN_SHA256
```

O comando confere o plano fixado por hash, os registros de entrada, comandos, logs e artefatos. Código 0 indica consistência dos registros. Verifique `reported_execution_status` para o resultado relatado da rodada. Consulte o [formato P463](../../docs/analysis/A00-P463-OFFLINE-RUN-RECEIPT-FORMAT-2026-12-15.md) para arquivos, campos e limites. Nenhum comando do plano é executado.

Planos e recibos schema 3 incluem `case_steps` com os casos P292 aplicáveis. Para FIPS, FIP-04 é obrigatório. O schema 2 permanece legível e informa FIP-04 como `not_assessed`, com cobertura agregada incompleta quando os demais casos passam. O schema 1 permanece legível com cobertura `not_assessed`. A correspondência semântica entre comandos e casos exige revisão independente. Veja o [formato P490](../../docs/analysis/A00-P490-FIPS-RECEIPT-CASE-COVERAGE-2026-12-15.md).

Ferramenta Rust de leitura para Linux com `iproute2`. Consulta interfaces, endereços, rotas IPv4/IPv6 e regras de roteamento do namespace atual. Os identificadores e endereços são processados em memória. A saída contém contagens, horário e resultado das verificações de configuração.

As consultas usam a saída JSON de [ip(8)](https://man7.org/linux/man-pages/man8/ip.8.html), [ip-route(8)](https://man7.org/linux/man-pages/man8/ip-route.8.html) e [ip-rule(8)](https://man7.org/linux/man-pages/man8/ip-rule.8.html).

Compile com a toolchain do projeto para o alvo da bancada.

```text
cargo build --locked --release -p mesh-lab-observe
mesh-lab-observe observe > guest-observation.json
```

Execute a segunda linha dentro do guest autorizado. O código de saída `0` indica que as verificações de configuração passaram. O código `2` indica que alguma condição precisa de revisão e o JSON ainda é emitido. O código `1` indica falha na coleta ou entrada inválida.

O perfil verifica uma interface Ethernet conectada além da loopback, IPv4 privado, rotas locais sem gateway dentro dos prefixos configurados na interface, ausência de rotas padrão utilizáveis e regras de roteamento padrão. Rotas para outras sub-redes privadas exigem revisão. A avaliação é conservadora e pode exigir revisão de configurações legítimas.

O relatório de `observe` usa schema 2. Recolha observações geradas no schema 1 para demonstrar a validação de sub-redes. O número de schema não autentica a origem do arquivo.

## Limites da evidência

O relatório cobre a configuração observada no namespace do guest naquele instante. Ele não demonstra o tipo do switch Hyper-V, a configuração do host, a ausência de NAT, a comunicação entre peers ou a negação efetiva de acesso externo. O P35 exige verificação independente do host e testes de conectividade com controles positivos. O comando `observe` não gera tráfego de teste. Ambos os comandos registram `lab_acceptance` como `not_assessed`.

## Sonda TCP opcional

O comando `probe` realiza uma conexão TCP a um único IP numérico e porta informados pelo operador. Não faz resolução DNS, varredura, repetição pela aplicação ou envio de conteúdo. Use somente destinos sintéticos autorizados na bancada.

```text
mesh-lab-observe probe peer guest caso01 192.168.77.2:4000 2000
```

Os argumentos são o papel do destino (`peer`, `host` ou `external`), a origem declarada (`guest` ou `control`), um rótulo sintético de caso, o endereço numérico com porta e o timeout entre 100 e 10000 ms. Use o mesmo rótulo para medições do mesmo destino. Mantenha o vínculo entre rótulo e endereço em registro privado separado.

O JSON registra `connected`, `refused`, `timed_out`, `unreachable`, `permission_denied`, `reset` ou `other_error`. Uma tentativa concluída retorna código `0`, inclusive quando a conexão falha. Entrada inválida retorna `1`. A origem e o rótulo são declarações do operador.

Para avaliar negação, obtenha um controle positivo independente para o mesmo destino e confirme a comunicação entre peers. Recusa, timeout e erros de rota isolados permanecem inconclusivos. A sonda sempre mantém `lab_acceptance` como `not_assessed`.

## Revisão offline

Reúna os relatórios em um diretório privado e adapte o [manifesto de exemplo](p35-manifest.example.json). Os nomes de arquivo devem ser simples e apontar para arquivos regulares nesse mesmo diretório. `host-evidence.txt` deve conter a evidência sanitizada do host, incluindo switch, adaptadores e NAT para revisão independente.

```text
mesh-lab-observe review manifest.json > review.json
```

A revisão confere as observações dos dois guests, a comunicação nos dois sentidos, os casos de host e destino externo com controles positivos, os rótulos e os hashes dos arquivos. Código `0` indica consistência das entradas. Código `2` indica lacunas ou resultados que exigem revisão. Código `1` indica manifesto inválido ou falha ao lê-lo.

A revisão exige observações de guest no schema 2 e emite seu próprio relatório no schema 2. O manifesto e os relatórios de sonda continuam no schema 1. Veja o [ADR-0006](../../docs/adr/0006-p35-observation-schema.md).

O responsável precisa conferir a identidade dos guests, o vínculo privado entre cada rótulo e seu destino, a simultaneidade das medições e a evidência do host. A revisão não autentica esses dados e mantém `lab_acceptance` como `not_assessed`.

## Teste de integração sintético

A CI executa um teste Linux em namespaces e pares `veth` descartáveis no runner hospedado do GitHub. Ele exercita coleta, sondas e revisão com controles positivos e rotas ausentes, além de verificar a rejeição de rotas padrão e regras customizadas. A criação de namespaces usa privilégios no runner. Os executáveis do teste rodam como usuário sem privilégios. O teste é ignorado por padrão e exige o ambiente hospedado e `MESH_P35_SYNTHETIC=1`.

Essa topologia sintética não comprova o isolamento Hyper-V ou a ausência de NAT no host e não aceita P35.

A CI também executa o experimento P456 em dois contêineres sintéticos de raiz somente leitura, com capacidades removidas e um par veth exclusivo. O teste confere comunicação, controles positivos no host e ausência de rotas padrão. Ele exige runner hospedado e permanece ignorado por padrão. O kernel compartilhado e a ausência de candidatos limitam a evidência. Veja [P456](../../docs/analysis/A00-P456-HOSTED-CONTAINER-ISOLATION-EXPERIMENT-2026-12-15.md).

## Inventário da mídia offline

Os comandos abaixo leem arquivos locais e calculam SHA-256. Grave o inventário fora da árvore inventariada e mantenha a mídia estável durante a leitura.

```text
mesh-lab-observe bundle inventory MEDIA fips f4a5b4a8e61e340e6be7551608109a5c399f8353 x86_64-unknown-linux-gnu 1.94.1 > inventory.json
mesh-lab-observe bundle verify MEDIA inventory.json fips f4a5b4a8e61e340e6be7551608109a5c399f8353 x86_64-unknown-linux-gnu 1.94.1
```

Use o perfil esperado obtido de uma referência independente. O código `0` indica correspondência, `2` indica divergência e `1` indica entrada inválida ou falha de leitura. O inventário contém caminhos relativos e deve ficar em local privado. A ferramenta recusa links, nomes de caminho ambíguos e arquivos especiais. O inventário não autentica sua própria origem nem prova que o cache Cargo esteja completo.

O [ADR-0007](../../docs/adr/0007-p35-media-inventory.md) descreve os limites. Verifique separadamente a proveniência das fontes, assinaturas, toolchains, cache, ferramentas de sistema e a integridade do inventário. Nenhum código da mídia é executado.

Para conferir primeiro o hash do inventário obtido de uma referência independente, use o modo com hash fixado.

```text
mesh-lab-observe bundle verify-pinned MEDIA INVENTORY SHA256 CANDIDATE COMMIT TARGET TOOLCHAIN
```

O SHA-256 deve conter 64 dígitos hexadecimais minúsculos. Em caso de divergência, o comando retorna `2` com `media_checked=false` e não lê a mídia. Uma correspondência confirma os bytes do inventário e permite conferir a árvore. A origem do hash ainda precisa ser validada pelo operador.

### Pacotes nativos Ubuntu

Para a mídia organizada em P448/P449, confira `native/deb` contra o manifesto P447 obtido de uma referência independente.

```text
mesh-lab-observe bundle native-verify MEDIA MANIFEST
```

Cada `.deb` deve ter o nome SHA-256 seguido de `.deb`. O comando compara tamanho e hash dos arquivos e o conteúdo de `native/manifest.json` com a referência. O código `0` indica correspondência, `2` indica divergência e `1` indica entrada inválida ou falha de leitura. O relatório mantém `lab_acceptance` como `not_assessed`.

Confirme separadamente a autenticidade da referência e as assinaturas dos índices Ubuntu. A conferência pressupõe uma árvore estável durante a leitura e não comprova resolução ou instalação offline.

Consulte o [plano P427](../../docs/analysis/A00-P427-P35-PRIVATE-HYPERV-LAB-PROPOSAL-2026-12-15.md) antes de preparar a bancada.

## Cache Cargo

Para conferir os arquivos `.crate` da mídia P448/P449 contra um `Cargo.lock` obtido do commit fixado por uma referência independente, execute

```text
mesh-lab-observe bundle cargo-verify MEDIA TRUSTED_CARGO_LOCK
```

O comando compara o `Cargo.lock` embarcado byte a byte com a referência e calcula o SHA-256 dos arquivos em `cargo-home/registry/cache/index.crates.io-1949cf8c6b5b557f`. Confere todos os pacotes crates.io do lock, inclusive os condicionais e de desenvolvimento. Pacotes locais são contados separadamente. Fontes Git e registries alternativos são rejeitados.

O código `0` indica correspondência, `2` indica divergência e `1` indica entrada inválida ou falha de leitura. O relatório mantém `lab_acceptance` como `not_assessed`. A referência precisa ter sua origem verificada. A conferência pressupõe uma árvore estável e não valida os índices Cargo nem demonstra um build offline.

### Índice Cargo

Para conferir os registros selecionados no índice sparse da mídia contra o mesmo lock confiável, execute

```text
mesh-lab-observe bundle index-verify MEDIA TRUSTED_CARGO_LOCK
```

O comando confere a configuração crates.io e os nomes, versões e checksums exigidos pelo lock. Reconhece o cache versão 3 com schema 2. O código `0` indica correspondência, `2` indica divergência e `1` indica entrada inválida ou falha de leitura.

O lock não autentica os metadados de dependências do índice. Confira a proveniência e o inventário da mídia separadamente. A ferramenta não testa a compatibilidade com as toolchains Linux nem executa resolução offline.

### Comparação com o índice público

```text
mesh-lab-observe bundle index-compare MEDIA TRUSTED_CARGO_LOCK RAW_INDEX_DIRECTORY
```

O diretório de referência deve conter `config.json` e os arquivos JSONL do índice público no layout crates.io. O comando compara os objetos JSON completos das versões selecionadas e emite um hash agregado da coleta. Código `0` indica correspondência, `2` indica divergência e `1` indica entrada inválida ou falha de leitura.

A coleta e sua autenticação são responsabilidade do operador. A comparação não valida a autoria dos pacotes nem o isolamento da bancada.

### Pré-verificação integrada

O comando abaixo confere primeiro o hash do inventário e a mídia. Se houver correspondência, confere pacotes nativos, cache Cargo e índice contra a coleta pública fixada.

```text
mesh-lab-observe bundle preflight MEDIA INVENTORY INVENTORY_SHA256 CANDIDATE COMMIT TARGET TOOLCHAIN NATIVE_MANIFEST CARGO_LOCK RAW_INDEX_DIRECTORY SOURCE_SHA256
```

`SOURCE_SHA256` é o hash agregado produzido por `index-compare`, conforme [P454](../../docs/analysis/A00-P454-CARGO-INDEX-SOURCE-COMPARISON-2026-12-15.md). Obtenha os hashes e referências por canais confiáveis. Mantenha a mídia e as referências estáveis durante a leitura.

Código `0` indica correspondência das etapas implementadas, `2` indica divergência e `1` indica entrada inválida ou falha de leitura. O relatório identifica a etapa interrompida. O comando não executa candidatos e mantém `lab_acceptance` como `not_assessed`.
