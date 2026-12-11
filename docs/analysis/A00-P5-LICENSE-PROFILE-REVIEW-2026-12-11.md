# A00 P5 — alcance das licenças por perfil de dependências

Data: 11/12/2026
Estado: perfis Cargo selecionados mapeados; licença por arquivo e decisão de compatibilidade pendentes.

## Método

Cruzei o CSV P4 com `cargo tree --locked -e normal,build --prefix none --format '{p}'`, sem build. FIPS e Freenet foram consultados para `x86_64-unknown-linux-gnu`; em rust-libp2p usei o perfil representativo `--no-default-features --features noise,quic` nesse mesmo alvo. As contagens incluem o pacote raiz e não incluem dependências de desenvolvimento, testes, exemplos ou outros alvos. Nenhum perfil é uma seleção do Ideal Mesh.

## Resultado por perfil

| Perfil | Pacotes alcançáveis no grafo consultado | Declarações de licença ausentes | Licenças de interesse encontradas |
|---|---:|---:|---|
| FIPS v0.5.3, Linux, features padrão (`default = []`) | 304 | 0 | `rustables` e `rustables-macros`: GPL-3.0-or-later; `tun`: WTFPL; `option-ext`: MPL-2.0; `webpki-roots` 0.26.11 e 1.0.9: CDLA-Permissive-2.0 |
| Freenet `freenet` v0.2.176, Linux, features padrão | 406 | 0 | `freenet-crypto` 0.1.0, `freenet-macros` 0.3.2 e `freenet-stdlib` 0.12.2: LGPL-3.0-only; `pav_regression` 0.7.0: LGPL-3.0-or-later; `option-ext`: MPL-2.0; `webpki-roots` 1.0.11: CDLA-Permissive-2.0 |
| rust-libp2p `libp2p` v0.57.1, Linux, sem defaults + Noise/QUIC | 205 | 0 | Nenhuma expressão GPL/LGPL/MPL/WTFPL/CDLA/AGPL no subconjunto consultado; o CSV mantém todas as declarações por pacote |

## Evidência e implicação para a auditoria

Em FIPS, apesar de `default = []`, os manifests incluem `rustables` sob `cfg(target_os = "linux")` e `tun` sob `cfg(unix)`, sem `optional = true`. Ambos aparecem no grafo Linux padrão; `rustables-macros` chega como proc macro. `terminfo`, que apareceu no inventário all-features, não apareceu nesse perfil Linux. Portanto, não se deve resumir todo o conjunto all-features como runtime, nem ignorar essas duas dependências do perfil Linux padrão. [Manifest FIPS — features e dependências por alvo](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/Cargo.toml#L36-L39) · [Tun e Rustables](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/Cargo.toml#L85-L94)

No Freenet Linux padrão, o manifest do binário `freenet` declara `freenet-crypto`, `freenet-stdlib` e `pav_regression` em dependências normais; `freenet-macros 0.3.2` chega por `freenet-stdlib`. `freenet-test-network` não apareceu no perfil padrão, embora esteja no grafo all-features do P4. O core declara `redb`, `trace`, `websocket` e `wasmtime-backend` como padrão. A evidência indica que as três dependências LGPL citadas fazem parte do perfil normal de referência, mas não resolve obrigações de distribuição nem compatibilidade jurídica. [Manifest Freenet — pav_regression](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/Cargo.toml#L107-L112) · [freenet-crypto](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/Cargo.toml#L210-L215) · [freenet-stdlib e defaults](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/Cargo.toml#L264-L269) · [Features padrão](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/Cargo.toml#L399-L407)

No perfil Noise+QUIC de rust-libp2p, nenhum dos identificadores listados como licenças de interesse pelo filtro aparece. O perfil foi escolhido somente para cruzar com a análise P2; outra combinação de features ou alvo precisa de novo grafo. [Features Noise e QUIC](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/libp2p/Cargo.toml#L69-L77)

## Conclusão e limite

As expressões identificadas são declarações dos manifests, não uma conclusão de incompatibilidade. O Ideal Mesh ainda não declara sua licença e não foi feito o exame do conteúdo dos arquivos de licença, headers, notices, vínculo, empacotamento nem dos alvos de distribuição. Antes de considerar qualquer candidato para um protótipo, é necessário fixar o perfil real, identificar os arquivos/avisos exigidos e obter revisão humana de compatibilidade. Nenhum candidato recebe nota ou aprovação nesta etapa.
