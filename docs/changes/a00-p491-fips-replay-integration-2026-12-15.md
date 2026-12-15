# A00 P491 — teste de integração da janela FIPS

- **Objetivo** — preparar a regressão P292-FIP-01 para a API pública do pin FIPS v0.5.3.
- **Escopo** — fonte de teste Rust independente do runtime Ideal Mesh. A integração local usa um substituto sintético da API.
- **Riscos** — o pin pode falhar em ARM32 pelo narrowing já documentado. A compilação com o candidato real aguarda P35 e autorização. A autenticação Noise/FMP exige ensaios próprios.
- **Interfaces** — teste de integração a ser colocado no checkout descartável do candidato após autorização. Sem dependência de produção ou código upstream copiado.
- **Aceite** — testar bordas, duplicatas, avanço acima de 32 bits e limite u64. Verificar que controles sintéticos detectam as falhas de narrowing.
- **Arquitetura** — sem mudança de arquitetura, seleção ou aprovação A00.
- **Reversão** — remover a fonte de ensaio e os testes sintéticos associados.
- **Verificação** — formatação, Clippy estrito e testes do workspace passaram em Linux x86_64. O controle de arquitetura/largura recusou a largura incorreta. As falhas sintéticas de check e avanço foram detectadas. O job ARM32 emulado verifica o substituto sintético na CI. Nenhum candidato foi compilado ou executado.
