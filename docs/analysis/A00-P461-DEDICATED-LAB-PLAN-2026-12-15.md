# A00 P461 — laboratório físico dedicado proposto

O titular escolheu um laboratório dedicado a definir. G1 D1–D8 e o método P408 permanecem pendentes. Esta proposta permite avaliar a infraestrutura e preparar uma rodada futura. Nenhum equipamento foi adquirido ou configurado e nenhum candidato foi executado.

## Topologia proposta

- Uma máquina Linux x86_64 dedicada a compilação e um processo de peer, mais duas máquinas Linux x86_64 dedicadas a peers. Para testes multi-peer, a quantidade de processos e máquinas deve seguir o perfil aprovado. Medições de desempenho precisam de topologia e carga fixadas antes da rodada.
- Um switch físico exclusivo, sem uplink, NAT, gateway ou interface de gerenciamento conectada ao segmento. Cada nó tem apenas a interface do laboratório durante o ensaio. Conferir também Wi-Fi, Bluetooth, celular e interfaces de gerenciamento fora de banda. O operador verifica a ausência de caminhos alternativos.
- Uma estação de preparação e controle separada da LAN isolada. Ela verifica fontes e mídia antes da transferência por meio controlado e somente leitura. Os controles positivos de host e de destino externo operam fora da LAN. Não ligar a estação à LAN durante a medição de negação.
- Os peers usam endereços privados estáticos. O operador registra a topologia e os vínculos entre rótulos e endereços em arquivo privado. Dados, contas e identidades são sintéticos. A estação e os dispositivos precisam de revisão antes da conexão.

## Capacidade de planejamento

| Papel | Meta inicial de CPU lógica disponível | RAM disponível | Espaço livre no diretório de trabalho |
|---|---:|---:|---:|
| Build | 4 | 16 GiB | 200 GiB |
| Peer | 2 | 8 GiB | 60 GiB |

As metas são estimativas para triagem. P448/P449 mediram a mídia preparada, com menos de 1 GiB por perfil, e não mediram o pico de compilação. O espaço adicional reserva margem para toolchains, fontes, cache, artefatos e rodadas descartáveis. Confirmar os picos reais e ajustar o orçamento antes de compra ou benchmark. Os [requisitos Ubuntu](https://ubuntu.com/os/docs/latest/reference/hardware/system-requirements/) cobrem o sistema operacional e não dimensionam os builds dos candidatos.

Em cada máquina autorizada, o operador pode medir o diretório pretendido sem privilégios.

```text
mesh-lab-observe capacity build DIRETORIO
mesh-lab-observe capacity peer DIRETORIO
```

O comando lê `/proc/meminfo`, a paralelização disponível ao processo e o espaço livre via GNU `df`. Código 0 indica metas de planejamento atingidas, 2 indica alguma meta não atingida e 1 indica entrada ou coleta inválida. A saída omite o caminho e mantém `lab_acceptance=not_assessed`. A coleta pode refletir limites de processo ou de contêiner. Não comprova máquina física, disco local ou isolamento.

## O que testar

O [verificador P462](../../tools/mesh-lab-observe/README.md) reúne as observações de capacidade e os relatórios P433 para cada par. A correspondência física e a simultaneidade exigem revisão humana.

O [formato P463](A00-P463-OFFLINE-RUN-RECEIPT-FORMAT-2026-12-15.md) vincula os recibos de uma rodada futura ao plano, à pré-verificação da mídia e à revisão da bancada. A consistência do recibo exige confirmação independente da execução.

1. **Bancada P35.** Inspecionar fisicamente conexões e interfaces, registrar rotas IPv4/IPv6 e regras em cada nó, confirmar comunicação entre peers e negação aos controles de host e externo. Confirmar os controles positivos fora da LAN no mesmo intervalo. Recolher `observe`, `probe` e `review` conforme o [observador](../../tools/mesh-lab-observe/README.md). A revisão do relatório é independente da inspeção física. Verificar cada par relevante e guardar a evidência privada.
2. **Entradas e build.** Conferir os pins P292, mídia P448/P449, assinaturas, toolchains e pacotes. Revisar scripts e subprocessos. Após aceite P35 e autorização de execução, usar cópia descartável, cache isolado, `CARGO_NET_OFFLINE=true` e `--frozen`. Registrar hash do lock, comandos, versões, resultados e diferenças da cópia. Interromper em divergência, saída de rede ou entrada ausente.
3. **FIPS.** P292-FIP-01 verifica replay em alvo de 32 bits, incluindo limites e controles autenticados. P292-FIP-02 verifica rekey multi-peer, perdas e refill. P292-FIP-03 verifica contadores, nonce e troca de época. ARM32 exige bancada própria ou emulação revisada com execução de 32 bits.
4. **Freenet.** P292-FRE-01/02 verificam bootstrap, assinatura inválida, atualização e recuperação com chaves de teste em ambientes descartáveis. P292-FRE-03 verifica contratos, churn e privacidade. Windows e outros alvos requerem ambientes próprios.
5. **rust-libp2p.** P292-LIB-01/02 verificam limites e renovação de reservas quando o perfil aplicável habilitar relay. P292-LIB-03 valida o perfil exato e a interoperabilidade QUIC e Noise em seus transportes correspondentes. Registrar os limites de cobertura de cada teste.
6. **Decisão.** P292-COM-01 exige recibos dos builds e suites por perfil. P292-COM-02 exige cargas, repetições e limites definidos antes de medir desempenho. Registrar lacunas como N/D e encaminhar evidências por papel para revisão independente. G1, P408 e o ADR de seleção seguem pendentes.

## Autorização e encerramento

Faltam local responsável, máquinas e switch identificados, orçamento e autorização de preparação. A aquisição, instalação e alteração de rede exigem autorização específica. Após cada ensaio, preservar recibos sanitizados, conferir alterações e descartar apenas cópias próprias autorizadas. Não executar instaladores ou código de candidatos antes da revisão e do aceite aplicável.

### Alternativa de locação

Servidores físicos alugados exigem confirmação contratual e técnica da topologia. A documentação do [vSwitch Hetzner](https://docs.hetzner.com/robot/dedicated-server/network/vswitch/) informa que ele usa o uplink e que os IPs públicos podem continuar acessíveis. A [configuração padrão de Bare Metal Solution](https://docs.cloud.google.com/bare-metal/docs/bms-deploy) inclui uma rede de cliente ligada ao Google Cloud. Nenhuma dessas descrições comprova o isolamento físico proposto. Antes de contratar, confirmar disponibilidade, custo, controle de todas as interfaces, isolamento de saída e procedimento de descarte. Nenhum fornecedor foi escolhido ou contratado.

[Plano P292](A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md) · [Matriz P35](A00-P35-LAB-HOST-TARGET-MATRIX-2026-12-11.md) · [Decisões G1](A00-P419-G1-D1-D8-OWNER-REVIEW-PACKET-2026-12-15.md) · [Método P408](A00-P408-ROLE-ALIGNED-MATRIX-SCORING-DRAFT-2026-12-15.md).
