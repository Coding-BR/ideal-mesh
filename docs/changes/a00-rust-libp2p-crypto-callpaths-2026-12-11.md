# A00 P40 — caminhos criptográficos rust-libp2p

P40 seguiu as chamadas do perfil Linux Noise+QUIC desde os construtores de sessão/configuração. Noise usa `RingResolver` para hash/cipher no alvo nativo e um `Keypair` customizado para Curve25519. QUIC configura rustls com o provedor AWS-LC; o código também ativa Ring em `quinn-proto` e usa HMAC Ring para a chave de stateless reset.

Ambas as configurações TLS constroem `KeyLogFile`; a fonte Rustls 0.23.45 liga a escrita de segredos à variável `SSLKEYLOGFILE`. É risco condicionado de configuração, não vulnerabilidade confirmada. Política de ambiente, arquivo preexistente e ACL por plataforma exigem revisão antes de qualquer uso real.

Relatório [P40](../analysis/A00-P40-RUST-LIBP2P-CRYPTO-CALLPATHS-2026-12-11.md). Somente leitura estática no commit fixado `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`; sem build, teste ou execução. Sem alteração de código, interfaces ou arquitetura; nenhuma nota ou adoção; gate A00 pendente.
