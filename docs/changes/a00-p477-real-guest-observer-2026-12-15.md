# A00 P477 — observador P35 em guests Linux

- **Objetivo** — exercitar o observador P35 existente com `iproute2` real em dois kernels Linux emulados, incluindo um controle de rota padrão.
- **Escopo** — ferramenta experimental QEMU e imagem de teste com o binário Rust próprio. Nenhum candidato externo é executado.
- **Riscos** — VMs e controles compartilham o contêiner e o host. Os endereços são sintéticos. Uma rota padrão temporária é criada somente dentro de cada guest descartável.
- **Interfaces** — `observe` e `probe` existentes, sem mudança de schema ou protocolo.
- **Aceite** — observar a configuração privada nos dois guests, verificar sondas nos dois sentidos e negações com controles locais positivos, e rejeitar a configuração com rota padrão. Preservar o resultado `not_assessed`.
- **Reversão** — remover a extensão experimental, a imagem local e os registros associados. Nenhuma rota do host é alterada.
- **Arquitetura** — sem mudança de arquitetura.
- **Verificação local** — dois kernels Linux executaram os comandos reais. As sondas de peer conectaram, as quatro sondas negativas retornaram inacessível e ambos os guests rejeitaram a rota padrão inserida. O primeiro ensaio detectou portadora e IPv6 ainda em inicialização; a espera agora precede a coleta.
- **Limites** — os controles positivos pertencem ao mesmo contêiner. A revisão física e os testes dos candidatos permanecem pendentes.
