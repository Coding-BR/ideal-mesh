# A00 P179 — isolamento da configuração de `freenet local`

Data: 12/12/2026.

## Objetivo e escopo

Revisar o [PR #6797](https://github.com/freenet/freenet-core/pull/6797), incluído no Freenet `v0.2.177`, que separa os arquivos de configuração e gateways do modo `local` dos usados pelo serviço de rede. A revisão percorre seleção, seed inicial, persistência, opção de telemetria, consumidores de configuração e testes-fonte.

A fonte foi lida estaticamente no commit `725d894a545d5c80abed12f53253413d800f336f`. O PR declara testes e checks de integração; nada foi executado neste trabalho. A tag não teve assinatura verificada.

## Mudança revisada

`ConfigPaths::config_file_dir` direciona `Local` para `config_dir/local` e mantém `Network` no diretório compartilhado. Quando o arquivo local ainda não existe, `read_mode_config` usa o compartilhado como origem de seed; depois disso, o modo local lê e grava seu próprio TOML e sua própria lista `gateways.toml`. O modo modeless infere Local quando só encontra arquivo local, e preserva o arquivo compartilhado quando ele determina Network. A gravação atômica por arquivo temporário já existia antes deste PR.

Os testes-fonte cobrem porta local sem alterar a configuração de rede, seed sem reescrever o compartilhado, reinício, gateway separado, escolha modeless e início com diretório somente leitura. Também cobrem o opt-out compartilhado de telemetria em um arquivo compartilhado válido. Esses testes foram lidos, não executados.

## Limites encontrados

### Opt-out compartilhado de telemetria falha aberto diante de TOML inválido

Quando já existe `local/config.toml`, o nó Local não carrega a configuração compartilhada inteira. O código depois chama `peek_telemetry_opt_out` para reaplicar `telemetry-enabled = false`, mas o helper interpreta o arquivo completo como `toml::Table` e usa `is_ok_and`; qualquer erro de sintaxe transforma o resultado em `false`. Assim, um compartilhado contendo o opt-out explícito e outra seção TOML malformada não desativa telemetria local. Como o default atual é `true`, o local pode iniciar com telemetria ligada sem aviso desse helper, embora o comentário do código diga que o opt-out compartilhado vale em cada boot.

O caso depende de configuração local malformada/inconsistente; não foi encontrado caminho de alteração remota do arquivo. Para preservar a intenção de privacidade, a falha de leitura/parse deveria ser visível e impedir essa resolução silenciosa — por exemplo, falhando o boot local ou desativando telemetria até correção. O teste-fonte existente cobre `false` em TOML válido, não o parse inválido.

### Consumidores ignoram `config.json` local

O carregador principal seleciona `config.toml` ou `config.json`, e o modo local também detecta arquivo local nos dois formatos. Já `open_link::node_config_content` abre apenas `config.toml` e `local/config.toml`; `configured_port` cai então na porta padrão. `ReportCommand::collect_config` usa o mesmo helper.

O efeito aparece se houver apenas `local/config.json` com uma porta WS customizada e o diretório não permitir a criação do TOML que a inicialização tenta persistir. O build aceita continuar ao ler configuração preexistente e registra `persist_failed`; o nó pode portanto iniciar a partir do JSON, enquanto `freenet open` consulta a porta padrão e o relatório não coleta o arquivo local correto. Isso é uma inconsistência funcional condicional ao formato JSON e à falha de persistência; não afeta a instalação TOML gravável. Recomenda-se compartilhar a resolução de formato entre o loader e esses consumidores e cobrir o caso de JSON local sem escrita.

## Fontes fixadas

- [Seleção TOML/JSON e leitura por modo](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/config.rs#L674-L790) · [diretório específico por modo](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/config.rs#L7122-L7135)
- [Persistência tolerante a diretório somente leitura e opt-out compartilhado](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/config.rs#L2200-L2323) · [helper de parse do opt-out](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/config.rs#L2937-L2953)
- [`open_link` só lê TOML](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/bin/commands/open_link.rs#L329-L370) · [`service report` usa o mesmo leitor](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/bin/commands/report.rs#L408-L428)
- [Testes-fonte de isolamento e telemetria](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/config.rs#L18374-L18534) · [teste-fonte de modo local somente leitura](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/config.rs#L18907-L18949)
- [PR #6797](https://github.com/freenet/freenet-core/pull/6797)

## Resultado para o Gate A00

A separação dos arquivos resolve o problema principal: opções de `freenet local` e gateways deixam de regravar a configuração usada pelo serviço de rede, com seed inicial e resolução modeless cobertos por testes-fonte. Persistem os dois limites condicionais acima: falha aberta do opt-out compartilhado quando o TOML não parseia e divergência de formato JSON nos comandos consumidores quando a gravação local não ocorre. Nenhuma nota muda; matriz N/D e Gate A00 PENDENTE. Arquitetura do Ideal Mesh, ADRs e snapshots inalterados.

## Recheck P263 — 14/12/2026

P263 confirma que os dois limites condicionais permanecem no commit de release `725d894...` e no `main` corrente `50ebd68...`. O helper de opt-out ainda converte erro de leitura ou parse inválido em `false`, e `open`/`service report` ainda leem apenas TOML. Os dois vetores não constam nos testes-fonte consultados; leitura estática, sem execução. [P263](A00-P263-FREENET-LOCAL-CONFIG-FINDINGS-RECHECK-2026-12-14.md).
