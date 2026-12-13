# Registro P220 — caminhos de licença e notices nos pacotes

- **Mudança:** inventariados os nomes de arquivos de licença/notices em 650 archives Cargo únicos dos três perfis nativos; listagem Cargo separada para as três raízes e dez crates locais rust-libp2p.
- **Resultado:** 858 de 899 associações de archive/perfil contêm caminho convencional de licença/notice; 41 não. Seis sem caminho têm declarações GPL/LGPL/WTFPL no perfil FIPS/Freenet. `libp2p` raiz e dez pacotes workspace não listam arquivo convencional, embora o checkout rust-libp2p tenha `LICENSE`.
- **Artefatos:** relatório P220 e CSV com caminho, perfil, declaração e SHA do archive para cada associação.
- **Verificação:** os archives foram previamente comparados ao lockfile em P219; listas Cargo usaram `--list --no-verify --offline --locked`. Nenhum tarball foi criado; sem build/testes/execução de candidatos.
- **Limites:** busca por nomes não lê texto, não verifica headers nem conclui compatibilidade jurídica. Sem mudança arquitetural, nota ou seleção; A00 segue pendente.
