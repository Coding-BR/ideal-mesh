# Ideal Mesh — especificação normativa v0.9
A v0.8 e o histórico v0.7 permanecem vigentes, exceto pela ordem de implementação. ADR-0005 e este adendo prevalecem. Rust nativo para todo código próprio continua obrigatório.

## Gate A00 antes do núcleo
A validação das ferramentas locais e a auditoria comparativa devem ser concluídas antes da implementação do runtime. Seguir `audit/ETAPA-00.md`, `audit/CANDIDATOS.md`, `audit/FICHA-MODELO.md` e `audit/MATRIZ.md`. Escolha da fundação permanece pendente; rust-libp2p é baseline, não decisão irreversível. FIPS e Freenet são alternativas prioritárias, não dependências aprovadas. Adoção requer avaliação de segurança, licença, arquitetura, testes e revisão humana. Não importar código ou acrescentar dependências de produção antes da decisão.

A arquitetura continua um protocolo universal, daemon em segundo plano, SDK e módulos opcionais; sem VPS ou blockchain obrigatória. Nenhuma garantia de anonimato absoluto. Nenhuma mudança nas fronteiras de segurança, autocustódia, dispositivos ou integração Coolify. Todos os módulos continuam planejados. As ferramentas Rust são código candidato não compilado; HTML/SVG/PDF são exportações documentais.

## Sequência
G0: compilar e validar governança local; A00: auditoria e ADR de seleção (em paralelo com G0 apenas para pesquisa); G1: protótipo de identidade e transporte autenticados; G2: daemon, SDK e políticas; demais fases da v0.8 permanecem. Nenhuma exposição pública antes de testes negativos e revisão; finanças e máquinas têm gates separados.
