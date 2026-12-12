# Registro de mudança — A00-P120

- **Data:** 12/12/2026
- **Arquivos:** relatório P120 e índices/estado das fichas A00.
- **Mudança:** revisa a criação/ownership do FD da crate `tun` Linux 0.8.14 e registra uma cópia sem limite no ramo público `raw_fd`/`tun_name`.
- **Por quê:** fechar a fronteira transitiva indicada por P119 usando a versão e checksum fixados pelo lockfile do FIPS.
- **Riscos/interfaces:** consumidor da API pública pode combinar FD adotado com nome arbitrariamente longo e uma operação que chame `request()`, causando escrita para além do `ifreq`; a configuração TUN atual do Ideal Mesh usa criação normal e não define `raw_fd`.
- **Verificação:** leituras estáticas do FIPS SHA `f4a5b4a8e61e340e6be7551608109a5c399f8353` e da crate `tun` 0.8.14, checksum Cargo `8bb55e468c585e02ef89ba7a1a9848871ac942dfc64547ad4d1166b0f61a98be`, metadata VCS `d77c12a7f5536e3f72e668c5b00a4164d5acced2`. Fontes de teste lidas; sem build, testes, Miri, sanitizer, syscall ou TUN real.
- **Critérios de aceite:** verificar CLOEXEC/ownership na rota usada; seguir a entrada `raw_fd` e a construção de `ifreq`; separar o defeito público da dependência da reachability no Ideal Mesh.
- **Decisão:** recomendar validação de tamanho na crate para `raw_fd` e manter a correção de CLOEXEC do `dup` próprio em separado. Nenhuma fonte upstream, dependência ou arquitetura foi alterada.
