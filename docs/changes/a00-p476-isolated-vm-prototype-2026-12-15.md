# A00 P476 — protótipo de topologia com VMs sintéticas

- **Objetivo** — avaliar uma topologia virtual de três guests com enlaces privados e controles de negação de acesso.
- **Escopo** — protótipo Rust de boot e ensaio sintético em QEMU dentro de um contêiner descartável. Nenhum candidato é executado.
- **Riscos** — o host e o kernel do contêiner são compartilhados. A emulação não atende às metas de capacidade nem comprova a bancada física P461.
- **Interfaces** — ferramenta experimental independente do protocolo, sem dependências Rust adicionais.
- **Aceite** — observar comunicação sintética nos três pares e negação de acesso a controles positivos do namespace de execução. Registrar limites e falhas.
- **Reversão** — remover o protótipo e seus registros. Nenhuma configuração de rede do host Windows é alterada.
- **Verificação local** — imagem construída em Linux amd64 e executada sem rede externa. Três kernels QEMU TCG concluíram os três pares TCP, com duas recusas por nó e sem rota padrão utilizável IPv4 ou IPv6. Kernel Debian `6.12.121-1`, QEMU `10.0.13`.
- **Limites** — os dois controles são listeners do próprio contêiner. A inspeção IPv6 cobre rotas, sem sondagem externa. A emulação usa recursos compartilhados, sem comprovação da capacidade física P461, desempenho ou execução de candidatos P35. A seleção de laboratório e a revisão humana seguem pendentes.
- **Arquitetura** — sem mudança de arquitetura. O protótipo é uma ferramenta experimental independente.
- **Verificações adicionais** — formatação e Clippy estrito do protótipo passaram. Os 80 testes ativos do workspace passaram em Linux, com cinco ignorados. Clippy estrito do workspace ainda falha em arquivos preexistentes de ambas as ferramentas. No Windows, a compilação local requer `link.exe`, indisponível nesta máquina.
