# A00 P427 — proposta de bancada P35 em VMs com switch privado

Data: 15/12/2026. **Plano para revisão do titular; nenhuma VM, switch, instalação ou alteração de política foi feita. P35 não está aceito.**

## Objetivo e escopo

Preparar uma opção concreta para a primeira rodada P292 em Linux x86_64 nativo, sem depender do daemon Docker compartilhado. A proposta usa duas VMs descartáveis no mesmo host Hyper-V, conectadas exclusivamente a um switch **Private** novo. A primeira VM hospeda builds e o peer de referência; a segunda hospeda o peer remoto. Os casos multi-peer usam instâncias sintéticas adicionais conforme o harness P393/P399. ARM32 e os alvos físicos permanecem perfis separados.

O host observado é Windows Pro com hypervisor presente, mas a sessão não dispõe dos cmdlets Hyper-V. A existência do hypervisor não confirma que o recurso de gerenciamento esteja instalado ou habilitado. P426 não encontrou outro provedor local. A memória livre observada ficou abaixo dos 12 GiB propostos para as duas VMs; a capacidade deve ser revista antes de reservar recursos. Não há estimativa de custo de nuvem porque a opção proposta é local.

## Recursos propostos para aprovação

| Item | Proposta | Condição de parada |
|---|---|---|
| Host | Verificar com sessão administrativa a disponibilidade do Hyper-V e a capacidade livre. Habilitar o recurso somente se necessário, após autorização específica. Pode exigir reinicialização e afetar Docker/WSL. | Sem autorização administrativa, janela de reinício ou memória disponível com reserva para o host, usar outro host aprovado. |
| VMs | `IdealMesh-P35-build`: 4 vCPU, 8 GiB de RAM, VHDX dinâmico até 100 GiB. `IdealMesh-P35-peer`: 2 vCPU, 4 GiB, VHDX dinâmico até 40 GiB. Ubuntu Server 24.04 LTS amd64 como imagem candidata, com digest exato a fixar antes da instalação. | Conferir nomes, espaço para VHDX, mídia e cache, mais reserva do host; se faltar, parar. Os tamanhos são orçamento inicial, não resultado de benchmark. |
| Rede | Switch novo `IdealMesh-P35-private`, tipo `Private`, com uma única placa virtual por VM. Endereços estáticos de uma sub-rede privada exclusiva, sem gateway ou DNS externo. | Nenhuma ligação ao switch padrão, externo ou interno, nenhum NAT, interface extra ou redirecionamento de porta. Não modificar switches existentes. |
| Entradas | ISO Ubuntu verificada por assinatura e SHA-256; mídia somente leitura para os fontes fixados, toolchains, cache e manifesto de hashes. | Sem credenciais do host ou de produção, pasta compartilhada, agente SSH, clipboard ou disco do host exposto ao guest. Usar apenas identidades locais sintéticas. Não usar imagem ou cache sem proveniência. |

Os nomes são propostos; verificar colisões antes de criar. Acesso de console deve usar sessão básica, sem redirecionamento de recursos do host. A preparação da mídia ocorre fora da rede isolada, em ambiente confiável; guardar fontes Git no commit exato e metadados necessários ao `build.rs`, sem acesso do guest ao checkout original.

## Sequência proposta

1. **Revisão do host:** confirmar capacidade, disponibilidade do Hyper-V e janela de manutenção. Solicitar autorização antes de instalar/habilitar recursos, reiniciar ou criar objetos. Se o host não couber, registrar a alternativa de host dedicado.
2. **Preparação das entradas:** fixar SHA da ISO e verificar assinatura Ubuntu e checksum. Registrar os SHAs P292, toolchains e dependências normal/build/dev e de exemplos P313. Preparar mídia somente leitura com hashes; fixar ferramentas C/C++, linker, `pkg-config`, CMake e bibliotecas nativas por perfil. Para FIPS e Freenet, registrar as toolchains declaradas nos pins; para rust-libp2p, conferir o manifesto do pin. Não executar scripts dos candidatos durante a preparação.
3. **Isolamento:** criar apenas os objetos dedicados aprovados. Instalar as VMs a partir da mídia, sem adaptador externo; conectar exclusivamente ao switch privado. Copiar entradas para discos descartáveis, isolar `HOME`, `CARGO_HOME`, `CARGO_TARGET_DIR` e temporários. Desanexar a mídia após conferir os hashes.
4. **Aceite da bancada:** registrar tipo do switch, placas ligadas, rotas IPv4/IPv6 e ausência de gateway/NAT. Com tráfego sintético autorizado, demonstrar comunicação entre peers e negação de acesso ao host e a destino externo controlado; usar controle positivo independente para não confundir destino indisponível com bloqueio. Registrar resultados e configuração sanitizados. Qualquer rota extra, acesso ao host ou resultado inconclusivo impede execução.
5. **Execução posterior:** após aceite explícito do P35 e definição do escopo G1 e critérios aplicáveis de P207/P408, usar cópias descartáveis dos pins e `CARGO_NET_OFFLINE=true` com Cargo `--frozen`. Guardar SHA, hashes de entradas, versões, comandos, logs sanitizados, artefatos e diferenças no checkout. Falta de ferramenta ou crate interrompe a rodada; preparar nova mídia fora da bancada.
6. **Cobertura adicional:** executar os cenários multi-peer do pin com instâncias sintéticas e os critérios P292 por papel. Para FIPS ARM32, preparar perfil separado em hardware ARMv7 ou emulação revisada que execute binário com `usize::BITS == 32`; registrar alvo e limites da emulação. Hyper-V x86_64 não comprova ARM32. Linux ARM64 físico, Android e LAN física seguem critérios próprios da matriz P35.
7. **Encerramento:** preservar recibos aprovados fora das VMs, desligar e remover apenas os objetos exclusivos autorizados após conferir nomes e caminhos. Reverter eventual habilitação do Hyper-V exige decisão separada por afetar o host.

## Decisões e limites

O titular precisa escolher entre fornecer laboratório dedicado ou autorizar a preparação local descrita, inclusive janela de reinício e orçamento de recursos. Aprovar a preparação não equivale a aceitar P35: o isolamento deve ser demonstrado no ambiente concreto. D1–D8 seguem em revisão no P419; sem as decisões de P207/P408 quando aplicáveis, não há critérios finais de replay ou pontuação. Nenhum candidato foi escolhido ou executado. Sem mudança de arquitetura, SPEC, código ou snapshot.

## Fontes

- [Microsoft — tipos de switch Hyper-V](https://learn.microsoft.com/windows-server/virtualization/hyper-v/features-terminology) · [instalação e requisitos](https://learn.microsoft.com/en-us/windows-server/virtualization/hyper-v/get-started/install-hyper-v) · [Linux em Hyper-V](https://learn.microsoft.com/en-us/windows-server/virtualization/hyper-v/supported-ubuntu-virtual-machines-on-hyper-v).
- [Ubuntu — verificação de imagem](https://documentation.ubuntu.com/security/software-integrity/image-verification/) · [P35 — matriz](A00-P35-LAB-HOST-TARGET-MATRIX-2026-12-11.md) · [P313 — cobertura dev](A00-P313-SBOM-TEST-PROFILE-COVERAGE-2026-12-14.md).
- [P419 — decisões G1](A00-P419-G1-D1-D8-OWNER-REVIEW-PACKET-2026-12-15.md) · [P426 — inventário local](A00-P426-P35-ALTERNATE-LOCAL-LAB-INVENTORY-2026-12-15.md) · [P292 — perfis](A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md).

## Adendo P439

As fontes dos três commits P292 foram preparadas e verificadas em armazenamento local privado. A mídia completa, as toolchains e a bancada continuam pendentes. [Evidência](A00-P439-PINNED-SOURCE-MEDIA-2026-12-15.md).

## Alternativa P456 — runner hospedado

O [ensaio sintético P456](A00-P456-HOSTED-CONTAINER-ISOLATION-EXPERIMENT-2026-12-15.md) demonstrou comunicação entre contêineres e negação a controles sintéticos do host em um runner hospedado. A opção pode ser submetida à revisão de P35.

O kernel é compartilhado. Antes de qualquer candidato, a revisão precisa tratar isolamento contra escape, confiança no provedor, política de rede efetiva, mídia, credenciais, custos e retenção dos recibos. O teste não verificou acesso à Internet real nem executou builds de candidatos. A opção local P427 continua disponível para avaliação de capacidade e autorização específica.

O [ensaio P457](A00-P457-HOSTED-OFFLINE-BUILD-EXPERIMENT-2026-12-15.md) acrescenta evidência de compilação sintética offline em contêiner hospedado. A revisão independente de P35 permanece pendente.
