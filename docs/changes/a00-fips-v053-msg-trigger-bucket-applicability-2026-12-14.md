# Registro de mudança — aplicabilidade do bucket FIPS v0.5.3 (P279)

- **Data:** 14/12/2026.
- **Objetivo e aceite:** verificar no release candidato se a diferença entre gatilho por contador e derivação do bucket encontrada em P278 no `master` também se aplica, incluindo a delimitação da escada FMP.
- **Escopo/interfaces:** leitura estática do FIPS `v0.5.3`, commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; refs remotas do tag e de `master` confirmadas com `git ls-remote`.
- **Resultado:** no release, o bucket também deriva burst 128 e taxa 6,4/s com base em `max_peers`, `after_secs` e cinco retransmissões; o FMP dispara por tempo ou `after_messages=65.536`. O modelo inicial de 15 s de P278 se aplica ao release sob as mesmas hipóteses: 640 ofertas, até 224 admissões. A implementação FMP do release permite ainda a quinta retransmissão no rung de 31 s, chegando a seis cópias por peer se não houver resposta; isso difere do prazo de tentativa do `master` usado em P278.
- **Arquivos:** relatório P279; `README.md`; `CHANGELOG.md`; `docs/audit/ETAPA-00.md`; `docs/audit/CANDIDATOS.md`; `docs/audit/FICHA-FIPS.md`; `docs/audit/MATRIZ.md`; este registro.
- **Verificação:** comparação estática de fontes pinadas e cálculo aritmético. Checkout temporário usado somente para leitura. Nenhum teste, build, benchmark ou tráfego foi executado. `git diff --cached --check` passou após stage.
- **Limites:** pressupõe peers sincronizados, perda de respostas, todas as cópias chegando ao mesmo nó e bucket inicialmente cheio. Não é tráfego medido ou defeito observado. Sem alteração de nota, seleção, arquitetura, ADR ou snapshot; Gate A00 PENDENTE.
