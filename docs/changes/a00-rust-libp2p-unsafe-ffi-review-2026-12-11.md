# A00 P38 — unsafe/FFI rust-libp2p

No commit rust-libp2p 2fed78f074af91e0c7440eedd08b8f898ad4a3fe, a busca estática não encontrou blocos unsafe no runtime próprio do perfil Linux x86_64 sem defaults, noise,quic. Os extern C encontrados pertencem a WebSys/WASM; uma ocorrência unsafe está no código de benchmark.

Relatório [P38](../analysis/A00-P38-RUST-LIBP2P-UNSAFE-FFI-REVIEW-2026-12-11.md). O resultado não cobre bindings/unsafe de aws-lc-sys, ring, libc ou outras dependências da árvore P25; a avaliação de FFI e a revisão humana continuam pendentes. Nenhum build/teste, pontuação, adoção ou mudança arquitetural.
