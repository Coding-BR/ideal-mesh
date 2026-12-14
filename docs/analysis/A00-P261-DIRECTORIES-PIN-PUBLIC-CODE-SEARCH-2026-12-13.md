# A00 P261 — busca pública ampliada pelo pin de `directories@6.0.0`

Data: 13/12/2026. Estado: o SHA original `7ff1b6d3222e752c76d0e9aa786b399f620320af` continua sem objeto Git recuperável. A busca adicional encontrou somente uma cópia downstream do metadata do crate, sem fonte independente ou histórico Git. Gate A00 permanece PENDENTE.

## Objetivo e escopo

Ampliar a busca pública pelo commit que `.cargo_vcs_info.json` atribui a `directories@6.0.0`, dependência direta do perfil Freenet `v0.2.177`. P248 consultou GitHub, Codeberg, forks e GitHub Commit Search; P254 comparou o archive ao `main` migrado, sem usar esse branch como substituto do pin.

## Resultado da busca adicional

Uma consulta literal global no Sourcegraph, incluindo repositórios arquivados e forks e solicitando até 11.000 resultados, terminou com um repositório indexado e uma correspondência: [Moulberry/PandoraLauncher, em `vendor/directories/.cargo_vcs_info.json`](https://github.com/Moulberry/PandoraLauncher/blob/7340d04edecb2775775b9fa2d69ac1e6ad73e7b9/vendor/directories/.cargo_vcs_info.json). O arquivo downstream repete o SHA `7ff1b6d3222e752c76d0e9aa786b399f620320af` e `path_in_vcs` vazio.

O caminho `vendor/directories/` e o conteúdo do arquivo identificam uma cópia vendorizada de metadados do crate; não fornecem o objeto Git, árvore, pais ou assinatura do commit upstream. Portanto, a correspondência apenas repete o pin que já consta no archive e não recupera nem autentica a fonte original. A cobertura do índice Sourcegraph não é um censo de todos os espelhos públicos.

Tentativas auxiliares de acesso à API do Software Heritage foram interceptadas por uma página anti-bot; grep.app respondeu HTTP 429. Esses serviços não forneceram dados utilizáveis e suas respostas não foram tratadas como prova de ausência.

## Efeito sobre o estado A00

O SHA permanece `source-unavailable`, conforme P232/P233/P248/P254. O resultado de P254 — dez de 11 arquivos comparáveis iguais ao `main` migrado — continua evidência sobre aquele branch, não sobre o commit do crate. Nenhuma tag ou commit substituto foi escolhido, nenhum archive foi recriado e os hashes P219/P231/P254 não foram alterados.

Sem mudança de dependência, licença, nota, seleção, ADR, requisito, arquitetura ou snapshot. A consulta foi estática; nenhum build, teste, Cargo, script ou código de candidato foi executado. O pin continua como pendência do Gate A00.
