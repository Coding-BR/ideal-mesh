# Ficha A00 — implementações Reticulum em Rust

**Estado:** intake documental e revisão estática de código parcial, incluindo os recortes de stamps P146 e ACL/runtime config P147; a auditoria restante de código, interop, licenças e riscos continua pendente. Sem nota ou adoção. A ficha agrupa candidatos de mesmo protocolo, sem os tratar como um único código-base.

## Identificação e escopo

- **Papel:** possíveis implementações Rust do protocolo Reticulum; não são equivalentes automaticamente a um daemon de malha IP, VPN ou à arquitetura Ideal Mesh.
- **Fontes fixadas:** [Rusticulum/jrl290 `d38cbbf`](https://github.com/jrl290/Reticulum-rust/tree/d38cbbfb34320837d0136e4af8bf451a49c13133), [rsReticulum `v1.5.4` / `e4179f5`](https://github.com/ratspeak/rsReticulum/tree/e4179f5f0b54bc6456ce0a6f827b7a91cfe4b0e0), [Beechat Reticulum-rs `bd885f4`](https://github.com/BeechatNetworkSystemsLtd/Reticulum-rs/tree/bd885f42f34d9c8f4fc132fed91e9dca4e211fe4), [rns-rs `61d35c4`](https://github.com/lelloman/rns-rs/tree/61d35c4da50a95753eef6a5a1cfb9cb51bd42813). Consulta em 12/12/2026.
- **Toolchain declarada:** Rusticulum edition 2021 sem pin encontrado; rsReticulum edition 2024, MSRV 1.89; Beechat raiz edition 2021 e subcrates edition 2024, sem pin encontrado; rns-rs edition 2021 e `rust-toolchain.toml` 1.96.0. Nenhuma foi executada.
- **Manutenção/proveniência declarada:** Rusticulum diz que está em WIP/refatoração, API instável e não se oferece como alternativa externa; rsReticulum identifica Ratspeak LLC e chama o stack experimental; Beechat lista a empresa como autora; rns-rs declara reimplementação derivada e registra baseline/paridade upstream. Declarações não foram confirmadas por revisão humana.

## Licenças e dependências

- Rusticulum, rsReticulum e rns-rs incluem a licença “Reticulum License”, com condições que exigem avaliação jurídica no contexto de distribuição e dos módulos do Ideal Mesh.
- Beechat declara `MIT` no manifest e no arquivo LICENSE, embora o README apresente o projeto como implementação do Reticulum. Proveniência, direitos sobre código derivado e compatibilidade precisam de revisão especializada; sem conclusão legal neste intake.
- rsReticulum, Beechat e rns-rs versionam `Cargo.lock`; Rusticulum não tinha lockfile no commit consultado. A análise dos grafos, avisos e licenças transitivas está pendente.
- Nenhum SBOM foi gerado para estes candidatos; superfície `unsafe`, FFI e scripts de build não foi revisada integralmente.

## Interfaces, confiança e requisitos

- Declarações públicas incluem TCP/serial/Kaonic no Beechat, uma lista ampla de interfaces no Rusticulum, ferramentas/daemon no rsReticulum e daemon/supervisor/sidecars e perfil Edge no rns-rs. Interfaces habilitadas por feature, controles locais, bootstrap/relay, persistência e rede externa obrigatória precisam ser rastreados em código.
- As quatro fontes dizem derivar ou implementar Reticulum, mas usam baselines e processos de portabilidade diferentes. P146/P147 cobrem apenas divergências selecionadas de stamps, ACL remota e controle RPC no rns-rs; wire, autenticação geral, armazenamento/recuperação de chaves, replay/downgrade, atualização e comportamento multi-hop seguem sem revisão completa.
- Rust nativo e transportes físicos/intermitentes são áreas declaradas relacionadas aos requisitos do Ideal Mesh. Compatibilidade não prova que o projeto fornece roteamento IP, política/ACL, nomes Mesh, IPC autenticado, VPN ou perfil de produção.

## Build, testes e resultados

- Os README/manifests e nomes de workflows foram consultados estaticamente; scripts, comandos e CI não foram revisados linha a linha.
- **Não executado:** build, testes, fuzzing, scripts, interop com Reticulum Python, benchmark, ARM64/Android/ESP32, hardware ou rede real. As declarações de testes anteriores são autorrelatos dos projetos.
- **Resultados e artefatos:** nenhum binário, log, recibo ou hash de build produzido.
- **Riscos e revisão humana:** licenças/proveniência, maturidade, baseline de protocolo, segurança de chave, dependências nativas, FFI/`unsafe` e configuração de daemon pendentes. Sem triagem CVE nesta ficha.

## Comparação parcial de stamps — P146

- A baseline upstream declarada por rns-rs foi conferida contra o tag 1.6.2: o ref aponta ao commit `88bbf939a8e2a3b61f2504d011cfd685c9de290c`. A assinatura SSH do tag não foi validada localmente por falta de `allowedSignersFile`.
- No rns-rs, `[stamps] enforce_stamps = no` desliga verificações de stamps para anúncios/pedidos de rota e pedidos de link; a referência Python 1.6.2 mantém os defaults `True` e só permite que essa opção os ative. É divergência declarada, não bypass de identidade/criptografia demonstrado.
- A mudança reduz a proteção de proof-of-work contra abuso de recursos na parte da rede atendida pelo nó; não prova que outros limites de ingresso também sejam desligados. Motivo declarado: compatibilidade de relay com peers antigos sem stamps.
- P147 rastreia a autoridade: runtime config pode mudar ambos os keys pelo RPC local; o servidor usa socket Unix local ou TCP loopback e challenge-response HMAC. Não foi encontrada operação de runtime config nos endpoints Reticulum remotos. Permissões OS/gestão de segredo RPC não foram avaliadas. Sem build, teste ou interop.
- **Relatório:** [A00 P146](../analysis/A00-P146-RNS-RS-STAMP-ENFORCEMENT-DIVERGENCE-REVIEW-2026-12-12.md).

## Gestão remota e autoridade local — P147

- No rns-rs, `remote_management_allowed` só é consultada quando a lista efetiva não está vazia. Com `enable_remote_management = yes` e lista vazia, `/status` e `/path` aceitam requests sem exigir identidade identificada. O Reticulum 1.6.2 usa `ALLOW_LIST`, que só aceita identidade identificada e presente na lista; lista vazia nega todos.
- Entradas malformadas são ignoradas no parse. Se todas forem inválidas, o port converte a restrição pretendida em lista vazia e mantém o comportamento permissivo. A falha condicional expõe estatísticas de interface, contagem de links e tabelas de caminhos/taxas. Gestão remota é desativada por padrão.
- `/list` é uma publicação blackhole separada, aberta explicitamente no upstream. Não é a mesma ACL de `/status` e `/path`.
- **Relatório:** [A00 P147](../analysis/A00-P147-RNS-RS-REMOTE-MANAGEMENT-ACL-REVIEW-2026-12-12.md).

## Decisão

- **Pontuação:** N/D em todos os critérios; sem vetos/aceites avaliados.
- **Classificação preliminar:** rsReticulum, Beechat Reticulum-rs e rns-rs permanecem candidatos sem preferência; Rusticulum/jrl290 fica como referência P2 conforme o posicionamento do próprio projeto. Não é decisão de seleção.
- **ADR, snapshot e rollback:** nenhum atualizado; gate A00 segue pendente.
- **Relatórios:** [intake P145](../analysis/A00-P145-RETICULUM-RUST-CANDIDATE-INTAKE-2026-12-12.md), [revisão de stamps P146](../analysis/A00-P146-RNS-RS-STAMP-ENFORCEMENT-DIVERGENCE-REVIEW-2026-12-12.md) e [revisão de ACL/runtime config P147](../analysis/A00-P147-RNS-RS-REMOTE-MANAGEMENT-ACL-REVIEW-2026-12-12.md).
