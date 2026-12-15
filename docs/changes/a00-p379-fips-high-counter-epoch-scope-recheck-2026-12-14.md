# Registro de mudança — alcance do counter RX por época no FIPS (P379)

- **Data:** 14/12/2026.
- **Objetivo:** determinar por leitura estática se o highest RX autenticado no FIPS persiste em outra sessão após rekey ou novo handshake.
- **Escopo:** criação de ReplayWindow no NoiseSession, propriedade por Epoch, cutover e drain no FIPS master e no release v0.5.3; testes-fonte direcionados; addendum proposto ao P292.
- **Resultado:** cada NoiseSession criada por handshake começa com ReplayWindow nova. O cutover instala essa sessão como corrente e conserva a anterior separadamente durante o drain. Portanto o counter alto não vira piso global herdado, mas a época antiga pode manter sua janela até ser descartada. A sequência integrada counter alto autenticado → rekey/reconexão não foi localizada nos testes-fonte consultados.
- **Riscos/limites:** conclusão estrutural, não reprodução runtime; não demonstra impacto, cutover imediato, simetria entre peers ou prazo de recovery. A cobertura ausente é registrada como caso futuro, sem definir política de gap ou tolerância de produto.
- **Interfaces afetadas:** documentação A00 e plano comparativo P292. Nenhuma alteração de código, dependência, confiança, chave, SPEC, ADR, snapshot, nota ou seleção.
- **Verificação:** leitura de source nos pins FIPS master b3f89101f18eb8beeb3b25706df83231d5b9df72 e release v0.5.3 f4a5b4a8e61e340e6be7551608109a5c399f8353; buscas direcionadas e revisão dos testes Noise/rekey/restart. Nenhum teste, build, script, emulador, benchmark ou candidato executado.
- **Aceite:** análise registrada documentalmente; integração e Gate A00 continuam pendentes.
