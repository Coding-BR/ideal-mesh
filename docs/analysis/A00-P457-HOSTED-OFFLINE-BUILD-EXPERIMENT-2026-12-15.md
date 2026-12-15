# A00 P457 — compilação sintética offline em runner hospedado

O ensaio executa um fixture Rust próprio em contêiner Linux amd64 sem rede. A imagem Rust é fixada por digest e preparada antes do isolamento. A origem é somente leitura, o processo usa UID 65534, capacidades removidas e `no-new-privileges`. O cache e os resultados de compilação ficam em tmpfs temporário.

## Evidência

O [run 49608372575](https://github.com/Coding-BR/ideal-mesh/actions/runs/49608372575) passou no commit `13dad604924e56983ee8235a35cb64dd93a6fbdc`. O log registra `P35_OFFLINE_SYNTHETIC_BUILD_PASSED` e o teste `synthetic_offline_build` aprovado. A CI também passou pelos testes de topologia P35, isolamento P456 e verificação do recibo.

O fixture falhou como esperado sem o archive de `itoa` e compilou e testou com o archive e o índice pré-carregados e verificados contra o lock. O build script sintético confirmou a negação de acesso ao controle positivo do host e de escrita na origem. O teste confirmou a configuração do contêiner e removeu seus recursos exclusivos.

A primeira tentativa, no [run 49607982977](https://github.com/Coding-BR/ideal-mesh/actions/runs/49607982977), falhou ao executar o binário de build no diretório temporário. A repetição explicitou `exec` no tmpfs de trabalho e verificou a execução com uma sonda antes do build. O tmpfs mantém `nosuid` e `nodev`.

## Limites

O kernel é compartilhado com o runner. O ensaio usa uma dependência conhecida e um script próprio. O controle de rede é um listener sintético no host. A conectividade com a Internet real e a resistência a escape de contêiner permanecem sem teste. A mídia completa, toolchains dos candidatos e builds dos candidatos permanecem sem execução. P35 e o Gate A00 continuam pendentes de revisão humana independente.

[Isolamento P456](A00-P456-HOSTED-CONTAINER-ISOLATION-EXPERIMENT-2026-12-15.md) · [Plano local P427](A00-P427-P35-PRIVATE-HYPERV-LAB-PROPOSAL-2026-12-15.md).
