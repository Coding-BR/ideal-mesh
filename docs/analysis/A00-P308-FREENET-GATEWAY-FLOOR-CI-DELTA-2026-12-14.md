# A00 P308 — delta da CI Freenet v0.2.177 para P35

Data: 14/12/2026. **Revisão estática dos workflows e scripts no SHA fixado; nenhum workflow, teste ou candidato foi executado localmente.**

## Objetivo, escopo, riscos e aceite

- **Objetivo:** completar a revisão da diferença entre os pins Freenet `v0.2.176` (histórico P25) e `v0.2.177` (pin futuro P292), com foco nos passos de CI que podem ser confundidos com a bancada offline P35.
- **Escopo:** comparação read-only dos workflows `ci.yml`, `cross-compile.yml` e `mixed-version.yml`; leitura dos scripts de contagem de joins e do conteúdo declarado da CI. P217 continua sendo a referência do SBOM nativo Linux.
- **Interfaces afetadas:** documentação da preparação P35, ficha Freenet e índice Etapa 00. Sem alteração de código upstream, snapshots, arquitetura ou critério de seleção.
- **Riscos:** `peer_id` é fornecido pelo emissor e não autentica um gateway; ler logs reais pode expor endereços. O workflow de interoperabilidade baixa binários/releases, usa Docker NAT e guarda logs como artefatos, portanto não é uma etapa offline. A comparação release a release também inclui mudanças de código fora do escopo deste registro.
- **Aceite:** descrever o novo self-test e suas limitações, identificar a mudança do workflow mixed-version que faltava em P307, separar o timeout do canário da matriz de alvos, e manter P35 pendente sem alegar resultado de execução.

## Diferenças verificadas

### Self-test do piso de versões

No pin `.177`, `ci.yml` chama `bash scripts/gateway_joins_below_floor_test.sh` e inclui o helper e o teste na lista de ShellCheck. O teste constrói fixtures sintéticas OTLP/JSON com `jq` em diretório temporário (`mktemp -d`), executa o parser local e remove a pasta no encerramento. A leitura estática não encontrou chamadas de rede nesses dois scripts; o helper recebe arquivos locais/entrada padrão e pode ler arquivos gzip. [Passo de CI](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/.github/workflows/ci.yml#L412-L485) · [Teste](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/scripts/gateway_joins_below_floor_test.sh) · [Helper](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/scripts/gateway_joins_below_floor.sh).

Esse self-test valida parsing, classificação do piso, contagens incertas e rejeição de fixtures malformadas/duplicadas. Não autentica fontes: a opção `--reporter` só filtra pelo endereço declarado em `peer_id`, conforme o próprio helper documenta. Os casos sintéticos não provam que logs de gateways reais são genuínos nem que a CI foi executada.

### Interoperabilidade entre versões

A comparação completa lista também `.github/workflows/mixed-version.yml`, ausente da revisão inicial documentada em P307. No SHA `.177`, a mudança observada nesse arquivo adiciona `RUST_LOG` para coletar logs `info` de transport, connect e network bridge nos nós do harness; a justificativa no workflow é diagnosticar redes de teste que não se formam. [Trecho do workflow](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/.github/workflows/mixed-version.yml#L227-L231).

O workflow é noturno em `main`, manual ou seletivo para PRs. Seu job instala dependências, baixa releases/binários anteriores, compila duas variantes e executa cenários com Docker NAT; logs e relatórios são enviados como artefato. Não é um teste de build offline P35 e não deve ser usado como evidência de contenção de rede do laboratório.

### Canário e targets

`cross-compile.yml` amplia o timeout do canário de autoatualização de 35 para 45 minutos, citando uma janela de leitura stale e limite calculado de 2560 segundos abaixo dos 2700 segundos do job. Isso altera o orçamento de CI do canário, não a tripla ou o comando do perfil nativo P35. A comparação dos workflows/toolchain ainda mostra os mesmos conjuntos de targets declarados; `rust-toolchain.toml` não aparece como arquivo alterado no diff entre tags.

## Efeito na preparação P35

- Usar os arquivos do SHA `725d894a545d5c80abed12f53253413d800f336f` para qualquer preparação futura; a igualdade de targets não equivale à igualdade de steps. P25 continua histórico e P217 permanece como SBOM nativo do `.177`.
- Manter a primeira rodada em Linux x86_64 nativo, isolada e sem rede efetiva. Não executar o workflow mixed-version dentro dela: ele busca binários e imagens externas e inicia Docker NAT.
- O self-test do piso é um teste de parser sobre dados sintéticos, não um teste de runtime do Ideal Mesh nem de autenticidade/egress de gateways. Não ler ou inserir logs operacionais reais na bancada.
- O host P35 ainda não foi aceito; nenhuma regra de rede foi validada/alterada, nenhum candidato foi iniciado e nenhum teste/build local foi executado. A consulta de workflows/status pelo conector GitHub não retornou resultado para o SHA; este registro descreve YAML e source, não aprovação de CI.
- Sem mudança de nota ou seleção; Gate A00 permanece PENDENTE.

A comparação entre releases contém alterações de source além dos workflows. Este registro delimita apenas os deltas acima e não afirma equivalência de código entre `.176` e `.177`.

## Referências do repositório

- [P307 — rebaseline de pins](A00-P307-P35-CURRENT-PIN-REBASELINE-2026-12-14.md)
- [P35 — matriz host/alvo e bancada](A00-P35-LAB-HOST-TARGET-MATRIX-2026-12-11.md)
- [P217 — SBOM Freenet nativo Linux](A00-P217-FREENET-NATIVE-LINUX-SBOM-REPRODUCIBLE-2026-12-13.md)
- [Freenet v0.2.177](https://github.com/freenet/freenet-core/tree/725d894a545d5c80abed12f53253413d800f336f)
