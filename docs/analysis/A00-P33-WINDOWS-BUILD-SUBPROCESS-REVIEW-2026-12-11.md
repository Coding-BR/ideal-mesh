# A00 P33 — subprocesso Cargo em build Windows

Data: 11/12/2026.

## Escopo e método

Leitura estática de `tun 0.8.14/build.rs` e do manifest publicado, comparada com o manifest, lockfile e CI do FIPS `v0.5.3` (`f4a5b4a8e61e340e6be7551608109a5c399f8353`). A fonte `tun` veio do cache local do Cargo. Nenhum build script, `cargo metadata` filho ou workflow foi executado.

## Evidência

- O `build.rs` do `tun` contém um ramo `#[cfg(target_os = "windows")]`. Se `OUT_DIR` permitir reconstruir o diretório de destino, o ramo chama `cargo metadata --format-version=1`, lê a saída JSON e procura o `manifest_path` do pacote `wintun-bindings`.
- A chamada filha não passa `--locked`, `--offline` nem `--no-deps`. O código não contém downloader nesse caminho; também não medimos se a invocação de Cargo consulta a rede ou altera metadados locais. O efeito depende do contexto Cargo e permanece sem observação.
- Depois de localizar o pacote, o script escolhe `wintun.dll` por `CARGO_CFG_TARGET_ARCH`, copia o arquivo do diretório-fonte do pacote para o diretório alvo e ajusta o horário de modificação. O lockfile fixado registra `tun 0.8.14` (checksum `8bb55e468c585e02ef89ba7a1a9848871ac942dfc64547ad4d1166b0f61a98be`) e `wintun-bindings 0.7.40` (checksum `e4316764300a7eb4aecf4770c81ae629ff1161b54905d48721a6832fd296ce5f`). O cache local continha DLLs x86, amd64, ARM e ARM64; isso não avalia proveniência nem assinatura desses binários.
- No FIPS fixado, `tun` está declarado em `[target.'cfg(unix)'.dependencies]`. Portanto, o caminho Linux P25 seleciona o pacote, mas seu ramo Windows fica inativo no host Linux. A matriz CI inclui `windows-latest`, porém essa dependência `cfg(unix)` não integra uma compilação nativa Windows. Não há evidência aqui de execução desse ramo no CI FIPS.
- Uma combinação de host Windows e alvo diferente merece revisão própria: o ramo de build depende do sistema do host, enquanto a seleção de dependências e `CARGO_CFG_TARGET_ARCH` envolvem o alvo. Não determinamos por execução quais combinações chegam à cópia da DLL.

## Interpretação e limites

P32 continua correto no escopo observado: nos scripts dos perfis Linux não foi localizado downloader direto, e o ramo Windows do `tun` não é executado nesse host. P33 acrescenta uma chamada indireta a `cargo metadata` em um ramo específico de plataforma. A falta de `--locked`/`--offline` no processo filho impede concluir, apenas pela fonte, que essa consulta é determinística ou offline; também não prova que ela faça acesso de rede.

Antes de qualquer build candidato, registrar uma matriz host/alvo para dependências por plataforma e revisar o comportamento de Cargo filho em laboratório descartável, com configuração e cache documentados. Verificar separadamente origem, hash e licenças dos DLLs empacotados. Nenhum score ou decisão muda; gate A00 permanece PENDENTE.
