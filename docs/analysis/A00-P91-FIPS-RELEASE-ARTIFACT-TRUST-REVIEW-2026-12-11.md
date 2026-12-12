# A00 P91 — confiança em artefatos de release e distribuição FIPS

Data: 11/12/2026

Estado: triagem estática dos workflows e instruções de pacote no commit FIPS `f4a5b4a8e61e340e6be7551608109a5c399f8353` (`v0.5.3`). Nenhum release, artefato ou evento de relay foi baixado ou verificado; nenhum build, teste ou instalação foi executado.

## Conclusão

Os workflows de release consultados calculam arquivos SHA-256 para os pacotes e os publicam junto aos mesmos assets no GitHub Releases. O hash ajuda a detectar corrupção quando o checksum é confiável, mas não autentica o publicador: não encontrei assinatura independente dos manifests, atestação de proveniência nem uma etapa de assinatura/verificação dos pacotes nesses workflows e instruções. O job de publicação recebe `contents: write`, e o upload permite substituir assets com `--clobber`; portanto, o checksum publicado no mesmo canal não prova por si só que o pacote veio de uma fonte autorizada.

Há uma diferença importante no canal OpenWrt: os workflows podem publicar o pacote em Blossom e emitir um evento NIP-94 assinado, com URL e hash do arquivo. O evento é metadado assinado; `.ipk` e `.apk` continuam descritos como pacotes sem assinatura e a instalação documentada usa `--allow-untrusted`. Além disso, quando não há `HIVE_CI_NSEC` no ambiente nem secret do repositório, o workflow gera uma chave efêmera. A assinatura do evento não fornece uma identidade estável ao consumidor nesse ramo nem transforma a assinatura do evento em assinatura do pacote.

Classificação: lacuna de autenticidade e proveniência no canal de distribuição revisado, não vulnerabilidade confirmada no protocolo FIPS. P31 trata a fronteira de assinatura de tag; P91 examina os assets e o caminho de instalação descrito pelo upstream.

## Evidência observada

- Os workflows Linux, macOS, Windows, FreeBSD e OpenWrt são acionados por tags `v*`; seus jobs de release calculam `checksums-<plataforma>.txt` e enviam o checksum e os pacotes ao mesmo GitHub Release. Os uploads usam `--clobber`. O workflow que cria o objeto de release concede `contents: write` ao job correspondente.
- macOS e FreeBSD verificam o SHA-256 do `.pkg` ao transferi-lo entre runner/VM e o job de publicação. Isso detecta alteração no handoff da CI, mas o valor de referência é um sidecar transportado com o pacote e não uma assinatura de confiança do consumidor.
- O README diz que os instaladores são publicados com checksums, mas o exemplo Debian/Ubuntu instala um arquivo local com `sudo apt install ./fips_<version>_amd64.deb` sem instruir verificação separada de manifest assinado. Não foi identificado nesse caminho um repositório APT assinado ou um verificador de artefatos no `src` (P26).
- A documentação OpenWrt declara `.apk` e `.ipk` unsigned, orienta `apk add --allow-untrusted` e descreve assinatura ECDSA de feed como trabalho futuro. Os workflows ainda possuem um canal suplementar: enviam o pacote ao Blossom e publicam evento NIP-94 kind 1063, incluindo URL e hashes `x`/`ox`. A chave pode vir do ambiente, de secret do repositório ou ser gerada no próprio job.
- Uma busca estática nos workflows e diretórios de empacotamento por etapas como `codesign`, `productsign`, Authenticode, GPG, Sigstore/cosign, assinatura de manifest e atestação não encontrou assinatura/verificação independente dos assets de release. A busca não prova a configuração externa do GitHub nem dos serviços de pacote.

## Limites e pendências

- Revisão limitada ao código versionado dos workflows de GitHub Releases, às instruções Debian/Ubuntu e OpenWrt e aos arquivos de empacotamento consultados no SHA indicado. AUR, NixOS, crates.io e políticas de outros repositórios/feed não foram auditados.
- Não foram consultados releases publicados, checksums efetivos, eventos NIP-94, relays, Blossom, valores de secrets, configuração de ambientes, proteção de tags/branches, regras de organização ou histórico de execução do GitHub Actions.
- A assinatura NIP-94 pode ser verificada como assinatura do evento, mas a associação entre a chave de publicação e uma identidade esperada precisa de uma âncora externa estável. O fluxo permite chave efêmera; não foi verificado qual ramo é usado em releases reais.
- Não foram executados `codesign`, instaladores, builds, testes, verificação de hash de assets reais ou atualização em qualquer plataforma.
- O relatório não avalia a assinatura da tag Git em profundidade; consultar P31 para essa fronteira. Também não prova comprometimento de conta, chave ou pacote.

## Referências fixadas

- FIPS `v0.5.3`, commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`: [criação do release e permissões](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/.github/workflows/release.yml#L24-L40); [checksums e publicação Linux](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/.github/workflows/package-linux.yml#L294-L339); [handoff e publicação macOS](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/.github/workflows/package-macos.yml#L225-L362); [publicação Windows](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/.github/workflows/package-windows.yml#L165-L210); [handoff e publicação FreeBSD](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/.github/workflows/package-freebsd.yml#L310-L394); [checksum e assets OpenWrt](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/.github/workflows/package-openwrt.yml#L1000-L1058).
- OpenWrt: [resolução da chave](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/.github/workflows/package-openwrt.yml#L322-L345), [Blossom e evento NIP-94 `.ipk`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/.github/workflows/package-openwrt.yml#L520-L612), [Blossom e evento NIP-94 `.apk`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/.github/workflows/package-openwrt.yml#L874-L988), [nota de instalação unsigned](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/packaging/openwrt-apk/README.md#L109-L136).
- [README upstream — quick start e instalação Debian/Ubuntu](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/README.md#L111-L126); [P26 — updater e telemetria](A00-P26-UPDATE-TELEMETRY-2026-12-11.md); [P31 — fronteira de assinatura de release](A00-P31-RELEASE-SIGNING-BOUNDARY-2026-12-11.md).

Sem nota, adoção ou mudança de arquitetura. Gate A00 permanece PENDENTE.
