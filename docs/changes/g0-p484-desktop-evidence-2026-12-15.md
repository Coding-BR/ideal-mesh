# G0 P484 — evidências do atlas desktop

- **Objetivo** — vincular o executável desktop P483 aos testes, ao SBOM e ao recibo do commit efetivamente compilado.
- **Escopo** — CI Linux x86_64 da ferramenta de governança. A compilação padrão e o recibo existente permanecem disponíveis.
- **Riscos** — o build gráfico aumenta o tempo da CI. O recibo é local e não assinado. A renderização em display virtual não cobre todos os drivers.
- **Interfaces** — novo artefato de CI com executável desktop, relatório de testes, SBOM CycloneDX e recibo. O SBOM usa o recurso Cargo `desktop`.
- **Correção** — a consulta de metadados agora inclui os recursos solicitados. O perfil desktop antes falhava ao resolver dependências opcionais presentes na árvore Cargo.
- **Aceite** — executar Clippy e testes, abrir a janela do binário release em display virtual, verificar o SBOM e os hashes do recibo e rejeitar um SBOM adulterado.
- **Reversão** — remover a etapa de evidências desktop. O atlas e a validação padrão permanecem disponíveis.
- **Arquitetura** — sem mudança de arquitetura. A aprovação A00 e a aceitação da bancada P35 permanecem pendentes.
- **Verificação local** — formatação, Clippy e testes do workspace e do perfil desktop passaram em Linux. O binário release abriu a janela em Xvfb. O SBOM foi reproduzido e o recibo rejeitou o SBOM adulterado. O recibo de ensaio corresponde a um commit isolado de validação.
