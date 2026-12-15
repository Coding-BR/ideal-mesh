# A00 P478 — configuração física de referência

Proposta para cotação no Brasil em 15/12/2026. Nenhum equipamento foi comprado, reservado ou configurado. A localização e o orçamento do titular seguem a confirmar. O plano P461 permanece a referência para a bancada.

## Equipamentos

| Quantidade | Referência | Configuração proposta |
|---:|---|---|
| 1 | Lenovo ThinkCentre M75q Gen 5, 13E1000FBO | Build e peer, Ryzen 5 PRO 8500GE, 32 GB instalados e SSD de 1 TB após expansão |
| 2 | Lenovo ThinkCentre M75q Gen 5, 13E1000FBO | Peers, 16 GB instalados e SSD de 256 GB originais |
| 1 | SO-DIMM DDR5-5200 de 16 GB | Expansão do nó build. Confirmar módulo instalado e compatibilidade com o fornecedor |
| 1 | SSD NVMe M.2 2280 de 1 TB | Instalar no build. Confirmar compatibilidade e preservar o disco original conforme a política de dados |
| 1 | TP-Link TL-SG105 | Switch Gigabit de cinco portas exclusivo para a LAN |
| 3 | Cabos Ethernet Cat 6 | Um por nó. Portas restantes sem uplink |

A ficha [Lenovo PSREF](https://psref.lenovo.com/Product/ThinkCentre/ThinkCentre_M75q_Gen_5?MT=13E1) lista o modelo, processador e memória. A [ficha técnica](https://psref.lenovo.com/syspool/Sys/PDF/ThinkCentre/ThinkCentre_M75q_Gen_5/ThinkCentre_M75q_Gen_5_Spec.PDF) descreve dois slots SO-DIMM, opções NVMe e Ethernet. A [certificação Linux](https://support.lenovo.com/ie/en/solutions/pd500774-linux-certification-thinkcentre-m75q-gen-5) cobre a família. A configuração de sistema operacional e drivers deve ser verificada na unidade recebida. O [switch](https://www.tp-link.com/br/business-networking/unmanaged-switch/tl-sg105/) oferece cinco portas Ethernet.

## Estimativa indicativa

Valores de anúncios e comparadores consultados em 15/12/2026, sujeitos a estoque e mudança. O preço dos computadores usa a referência à vista do comparador. Solicitar cotação formal antes de qualquer compra.

| Item | Valor de referência |
|---|---:|
| 3 computadores a R$ 5.984,74 | R$ 17.954,22 |
| 1 SO-DIMM, exemplo Crucial CT16G52C42S5 | R$ 2.399,90 |
| 1 SSD, exemplo Kingston NV3 1 TB | R$ 1.076,31 |
| 1 switch TL-SG105 | R$ 140,91 |
| Subtotal indicativo | R$ 21.571,34 |

Fontes de preço [computadores](https://www.poupano.com.br/produtos/desktop-lenovo-thinkcentre-m75q-gen-5-a5p8500ge-amd-ryzen-5-pro-8500ge-16gb), [memória](https://www.precogamer.com.br/produto/memoria-ram-para-notebook-crucial-16gb-5200mhz-ddr5-preto-ct16g52c42s5-615454), [SSD](https://www.precogamer.com.br/produto/ssd-kingston-1tb-nv3-m-2-nvme-pcie-4-leitura-6000mb-s-gravacao-4000mb-s-ultra-rapido-snv3s-1000g-633107) e [switch](https://www.kabum.com.br/busca/0100). O preço do SSD também apareceu na [busca da loja](https://www.kabum.com.br/busca/kingston%20nv3%201tb%20nvme). O subtotal exclui cabos, frete, mídia, mão de obra e estação de controle.

## Topologia e preparação

1. Usar a estação de preparação e controles fora da LAN física, sem conectá-la ao switch do laboratório. Identificar dois destinos sintéticos de controle e registrar seus vínculos em arquivo privado. Se não houver estação e destinos disponíveis, incluir esses itens na cotação.
2. Confirmar ausência de uplink, NAT, gateway e outras interfaces ativas. Verificar Wi-Fi, Bluetooth e gerenciamento remoto, inclusive DASH quando presente. Desabilitar ou remover interfaces por procedimento autorizado e registrar a inspeção física.
3. Preparar Linux e fontes verificadas por mídia controlada. Medir CPU, memória disponível e espaço livre com `capacity build` e `capacity peer`. As capacidades P461 são metas disponíveis ao processo, confirmadas após a instalação.
4. Reunir `observe` e `probe` para os três pares, com controles positivos externos simultâneos. Revisar o manifesto dedicado e encaminhar as evidências privadas para revisão independente.
5. Aguardar aceite P35 e autorização de execução dos perfis P292. ARM32, Windows e medições de desempenho exigem planos específicos de alvo e carga.

O enlace de 1 Gb/s é adequado como referência de conectividade. Resultados de desempenho dependem da carga e devem registrar eventual limitação da rede. A proposta requer confirmação de compatibilidade das peças e disponibilidade. Nenhum aceite P35 ou G1/P408 é concedido por esta cotação.
