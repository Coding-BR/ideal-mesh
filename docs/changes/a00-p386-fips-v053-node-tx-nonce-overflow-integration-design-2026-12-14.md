# Registro de mudança — fixture Node para overflow TX FIPS (P386)

- **Data:** 14/12/2026.
- **Objetivo:** definir uma verificação integrada de que a recusa terminal do counter FMP retorna erro antes do dispatch de cifra e do envio UDP.
- **Escopo:** FIPS v0.5.3 fixado em `f4a5b4a8e61e340e6be7551608109a5c399f8353`; método de envio FMP Node, `NoiseSession` e fixture `node/tests/connected_udp.rs`.
- **Resultado:** a reserva ocorre antes da construção do `FmpSendJob`; a fixture loopback existente já tem worker UDP e socket remoto. A proposta semeia `u64::MAX - 1`, envia um heartbeat, então exige recusa, nonce estável, stats sem novo envio e ausência de segundo datagrama em `u64::MAX`. Para o teste Node é necessário setter `#[cfg(test)] pub(crate)`; `send_session_data` fica separado porque reserva FSP antes de FMP.
- **Riscos/limites:** desenho estático; a ausência de pacote será verificada na fixture futura, não reproduzida aqui. O método não inspeciona diretamente a fila interna; a ordem de controle mostra que o dispatch não é alcançado.
- **Interfaces afetadas:** critério documental P292-FIP-03. Nenhum código candidato, dependência, arquitetura, SPEC, ADR, snapshot, nota ou seleção alterados.
- **Verificação:** leitura do source no SHA fixado, comparação dos trechos de reserva e inspeção do helper/teste UDP existente. Nenhum teste/build executado; `git diff --check`.
- **Aceite:** fixture, observáveis e limite FSP/FMP especificados; P292-FIP-03, Gate A00 e aceite P35 permanecem pendentes.
