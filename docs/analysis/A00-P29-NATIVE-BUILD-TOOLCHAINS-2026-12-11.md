# A00 P29 — leitura direcionada de build scripts nativos

Data: 11/12/2026.

## Escopo e método

Leitura estática de oito crates de build prioritárias, nas versões dos perfis P25, combinada com `cargo tree --offline --locked --edges features --invert` para confirmar escolhas em `libdbus-sys`, `zstd-sys`, `lzma-sys` e `aws-lc-sys`. Nenhum script foi executado. As fontes foram lidas no cache local do Cargo; os perfis e commits de raiz continuam os registrados no P25.

## Evidência por perfil

| Perfil | Seleção observada | Requisito/condição de build indicada pela fonte |
|---|---|---|
| FIPS Linux x86_64 | `rustables 0.8.8` está no grafo Linux; seu `build.rs` gera bindings por Bindgen a partir do wrapper de headers nftables. | Clang/libclang e headers Linux compatíveis precisam ser fixados no laboratório. O build script executa Bindgen; geração não foi tentada. |
| FIPS Linux x86_64 | `libdbus-sys 0.2.7` seleciona `default` e `pkg-config`, sem `vendored`. | O script consulta `dbus-1 >= 1.6` via pkg-config; disponibilidade do executável, headers e biblioteca do host ainda não foi medida. |
| FIPS Linux x86_64 | `secp256k1-sys 0.10.1` compila a fonte C incluída com `cc::Build`. | Exige compilador C adequado ao alvo. `ring 0.17.14` também compila C; a fonte extraída do registry usa assembly pré-gerado porque não contém `.git`, evitando Perl/NASM nesse caminho publicado. |
| Freenet Linux x86_64 | `zstd-sys 2.0.16+zstd.1.5.7` recebe `legacy`, `std` e `zdict_builder`; a feature `pkg-config` não aparece ativa. | O caminho padrão compila a fonte Zstd incluída com C. `ZSTD_SYS_USE_PKG_CONFIG` pode mudar a escolha; o ambiente não foi capturado. |
| Freenet Linux x86_64 | `lzma-sys 0.1.20` tem apenas `default` no grafo, sem `static`. | Em alvo não MSVC, tenta localizar `liblzma` por pkg-config; se não encontra, compila a fonte XZ incluída com C. `LZMA_API_STATIC` também muda a rota. O ramo efetivo depende do host. |
| Freenet Linux x86_64 | `tikv-jemalloc-sys 0.6.1` contém rota de override por `JEMALLOC_OVERRIDE`. | Sem override, copia o jemalloc incluído para `OUT_DIR`, chama `sh configure` e `make`, usando compilador C. A variável pode substituir essa rota. Wasmtime/Cranelift continuam fora desta leitura dirigida. |
| rust-libp2p Linux x86_64 (`noise,quic`, sem defaults) | `aws-lc-sys 0.45.0` seleciona `prebuilt-nasm`; `bindgen`/`fips` não aparecem no grafo. | O script tenta detectar AWS-LC instalado; sem biblioteca utilizável, tenta o builder `cc` e usa CMake como fallback ou conforme configuração. Ambos exigem toolchain C. O caminho de NASM pré-montado só se aplica a alvo Windows x86_64 quando suas condições de ambiente valem; não é selecionado para Linux x86_64. `ring 0.17.14` também usa assembly pré-gerado no pacote registry e ainda compila C. |

## Consequência para a próxima etapa

P28 contou 128 associações de alvos `custom-build`; esta leitura cobriu oito crates prioritárias, não todos esses alvos. A saída confirma dependências de host em Bindgen/libclang, pkg-config, compiladores C/CMake, shell e make, além de ramos que variam com alvo, feature e ambiente. Não demonstra build bem-sucedido, reprodutibilidade, segurança dos scripts nem disponibilidade dessas ferramentas na máquina local.

Próximo passo: terminar a leitura dos scripts restantes e workflows nos SHAs fixados, inventariar versões/ferramentas por host e alvo e só então preparar laboratório descartável com critérios de aprovação registrados. Não executar candidatos na máquina pessoal. Sem build, teste, instalação, nota ou adoção nesta rodada; gate A00 permanece PENDENTE.
