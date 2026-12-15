# Registro A00 P418 — confiança da fixture G1 e vetores replay

Data: 15/12/2026.

- **Objetivo:** detalhar uma fixture de confiança sintética para D3 e os vetores D6 que ainda aguardam política P207.
- **Escopo:** rastreabilidade P293/P378/P207; sem escolha de protocolo, janela, algoritmo ou produto.
- **Risco tratado:** confundir autenticidade criptográfica com autorização de produto, reutilizar credenciais reais e inferir resultados de replay/downgrade sem critérios.
- **Interfaces/arquitetura:** análise documental. Nenhum teste, código, API, dependência, SPEC, ADR, snapshot, nota ou arquitetura muda.
- **Aceite:** separar peer allowlisted, peer desconhecido, identidade/chave incompatíveis e mensagem adulterada; manter os vetores anti-replay sem resultado até decisão de política.
- **Resultado:** proposta test-only em P418. Nenhum candidato, teste ou build executado; Gate A00/P35 e decisões de escopo G1 permanecem pendentes.

[Análise P418](../analysis/A00-P418-G1-FIXTURE-TRUST-AND-REPLAY-VECTORS-DRAFT-2026-12-15.md) · [P207](../analysis/A00-P207-ANTIREPLAY-NORMATIVE-REQUIREMENTS-CROSSWALK-2026-12-13.md).
