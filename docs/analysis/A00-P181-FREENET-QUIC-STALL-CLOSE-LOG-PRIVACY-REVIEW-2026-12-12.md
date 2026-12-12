# A00 P181 — endereço e idade no aviso de stall-close QUIC do Freenet

Data: 12/12/2026.

## Objetivo e escopo

Revisar o [PR #6800](https://github.com/freenet/freenet-core/pull/6800), incorporado ao Freenet `v0.2.177`, que acrescenta o endpoint remoto e a idade do caminho aos avisos de fechamento QUIC por stall. A leitura cobre o limiar de fechamento, os dois ramos de log, o teste de regressão e a interação com o relatório de diagnóstico `service report`.

O commit upstream `71dc645f3ecff1652ba35671888dca2eecc06c2e` é ancestral do baseline fixado `v0.2.177`, commit `725d894a545d5c80abed12f53253413d800f336f`. Revisão estática; testes, build e benchmarks não foram executados. A assinatura da tag não foi verificada.

## Alteração e comportamento

O PR responde a um relato de que o WARN de fechamento visto em `gw2` passou de cerca de três para 20–48 ocorrências por hora em 10/12/2026, sem identificar peer ou idade do caminho. Esses números vêm da descrição upstream; não foram medidos nesta revisão. O commit guarda `built_at: u64` em cada `QuicPath`, usando o relógio próprio do caminho já empregado pelo contador de stalls. Nos dois ramos de WARN de stall-close — conexão nativa e fallback UDP — o código acrescenta `remote` (`SocketAddr`) e `age_secs`, calculado como `now_nanos.saturating_sub(built_at) / 1_000_000_000`.

O fechamento continua condicionado ao caminho anterior: oito timeouts consecutivos de envio sem progresso/ACK, sujeitos às regras existentes de fechamento ou adiamento. O ramo de fallback escuro que deixa a conexão ao idle timeout permanece separado. O diff não altera protocolo, limiar nem decisão de fechamento; acrescenta um `u64` ao estado de cada caminho vivo e formata campos no WARN de stall-close. `saturating_sub` impede underflow se os timestamps não estiverem em ordem.

O ganho operacional esperado é poder agrupar avisos pelo endpoint e distinguir um caminho que nunca transportou dados de outro que deixou de progredir. A implementação registra um endereço de rede completo, inclusive IP e porta, em um WARN local.

## Privacidade e relatório de diagnóstico

Não localizei neste diff um novo evento no schema da telemetria Freenet nem uma chamada de exportação; a alteração observada é no campo de tracing. Isso não prova que logs locais nunca sejam coletados por configuração externa. O caminho `service report` do mesmo baseline pode incluir logs recentes: seu código limita a seleção aos últimos 30 minutos e limita tamanho/linha. A documentação do próprio comando informa que os logs incluem IPs de peers. A sanitização revisada redige configuração e reescreve caminhos de home, mas mantém os endereços IP; portanto, o novo `remote` pode constar em um relatório coletado dentro dessa janela e que não tenha sido removido por truncamento.

O upload não interativo exige `--yes`; no fluxo interativo a pergunta de confirmação tem resposta padrão negativa. Assim, o PR amplia a informação diagnóstica disponível nos logs e potencialmente num relatório enviado pelo operador, sem evidência de exportação automática criada por ele. `--yes` continua sendo uma forma explícita de dispensar a confirmação.

## Cobertura e sinal de performance

O novo teste `a_stall_close_logs_the_peer_and_the_path_age` força um fechamento de caminho nativo e verifica WARN, endereço e idade. Não há asserção correspondente para o ramo UDP fallback, embora esse ramo receba os mesmos campos no código. A verificação de cobertura para esse segundo ramo permanece estática.

O PR declara mutation check, `fmt`, três invocações de clippy e 27 checks no merge; esses resultados não foram reproduzidos. A página do PR também sinaliza “Extended Benchmark Regressions Detected”. O workflow de benchmarks aparece como concluído com status `Success`, mas a página pública não expõe o resumo numérico: o job pede autenticação para logs e o passo “Extended Benchmark Summary” não carregou detalhes. Não é possível atribuir nem descartar relação com este diff. Nenhum benchmark foi executado nesta revisão, então esse sinal fica aberto para investigação antes de qualquer conclusão de desempenho.

## Fontes fixadas

- [`QuicPath.built_at` e inicialização pelo relógio do caminho](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/transport/quic/path.rs#L908-L919)
- [Limiar e contagem de stall](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/transport/quic/path/route.rs#L49-L50) · [ambos os WARNs e `age_secs`](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/transport/quic/path/route.rs#L595-L631)
- [Teste do ramo nativo](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/transport/quic/path/tests/route.rs#L501-L537)
- [`service report`: janela de logs, limites e aviso sobre IPs de peers](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/bin/commands/report.rs#L27-L58) · [consentimento e `--yes`](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/bin/commands/report.rs#L91-L115) · [sanitização que remove caminhos, sem apagar IPs](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/bin/commands/report.rs#L722-L760) · [filtro temporal de 30 minutos](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/bin/commands/report.rs#L1273-L1278)
- [PR #6800](https://github.com/freenet/freenet-core/pull/6800) · [workflow Extended Performance Benchmarks](https://github.com/freenet/freenet-core/actions/runs/48700184947)

## Resultado para o Gate A00

O PR melhora a correlação dos avisos de stall sem mudança de protocolo ou da regra de fechamento identificada no diff. O endereço IP/porta passa a aparecer em logs locais e pode seguir num `service report` consentido; não foi observada nova rota de telemetria no PR. Permanecem a cobertura exclusiva do ramo nativo no novo teste e o alerta de regressão dos benchmarks estendidos sem resultado detalhado disponível. Nenhuma nota muda; matriz N/D e Gate A00 PENDENTE. Arquitetura, ADRs e snapshots do Ideal Mesh inalterados.
