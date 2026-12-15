# A00 P445 — complemento dos pacotes nativos

Data: 15/12/2026. A mídia privada P35 recebeu quatro pacotes Ubuntu adicionais. Nenhum pacote ou candidato foi executado.

| Perfil | Caminho observado | Pacotes preparados |
| --- | --- | --- |
| rust-libp2p Linux | AWS-LC pode usar CMake conforme detecção e configuração do builder. | `cmake`, `cmake-data` |
| Freenet Linux | `lzma-sys` pode localizar liblzma por pkg-config. Sem a biblioteca de desenvolvimento, pode compilar a fonte incluída. | `liblzma-dev`, `liblzma5` |

O [manifesto complementar](A00-P445-UBUNTU-NATIVE-SUPPLEMENT-2026-12-15.json) registra os hashes, versões, tamanhos e índices de origem. Os quatro registros coincidiram com os índices assinados preservados em [P444](A00-P444-UBUNTU-NATIVE-PACKAGE-STAGING-2026-12-15.md). Os arquivos `.deb` coincidiram com os hashes e tamanhos dos índices. A inspeção estática confirmou o executável CMake, seus módulos e os arquivos `lzma.h` e `liblzma.pc`.

As rotas efetivas dependem do ambiente e dos overrides. A resolução transitiva, o estado da instalação Ubuntu e a execução offline ainda precisam ser verificados. O uso de liblzma sistêmica permanece uma opção a validar no perfil. A preparação não altera o caminho de build dos candidatos.

As condições constam de [P29](A00-P29-NATIVE-BUILD-TOOLCHAINS-2026-12-11.md), [P36](A00-P36-NATIVE-HELPER-SOURCE-REVIEW-2026-12-11.md), [P347](A00-P347-FREENET-BUILD-SCRIPT-SOURCE-CROSSWALK-2026-12-14.md) e [P349](A00-P349-RUST-LIBP2P-BUILD-SCRIPT-SOURCE-CROSSWALK-2026-12-14.md). P35 e o Gate A00 seguem pendentes.
