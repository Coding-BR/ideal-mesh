# Registro de alteração — A00 P153

- **Objetivo:** verificar se a falta de validação de versão de `fdev.exe` encontrada em P152 permite replay de um executável legado legítimo.
- **Escopo:** documentação A00; releases públicas `v0.2.176` e `v0.2.177`; fonte Freenet lida no commit fixado `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac` e live/source web `5832f4d`.
- **Resultado:** os dois ZIPs publicados contêm `fdev.exe` com Authenticode `Valid`, timestamp Microsoft e versões PE diferentes, `0.2.176` e `0.2.177`. Os hashes baixados correspondem aos manifests das releases. O instalador servido valida a versão de `freenet.exe`, mas não a de `fdev.exe`; o E2E só verifica que `fdev --version` emite uma versão sem exigir igualdade com a release. Reuso do binário antigo poderia passar se o asset e o manifesto do canal fossem alterados e o OpenSSL estivesse ausente.
- **Riscos e limites:** downgrade de ferramenta auxiliar condicionado a controle/adulteração do release/canal e ao ramo sem OpenSSL; nenhum canal adulterado, replay, execução ou impacto em usuário foi observado. Assinaturas dos manifests Ed/híbridos das duas releases não foram verificadas nesta etapa.
- **Interfaces/arquitetura:** nenhuma interface Ideal Mesh alterada; sem mudança de arquitetura ou snapshot.
- **Critérios de aceite:** comparação pública de versões, Authenticode, hashes dos ZIPs e gate do instalador/workflow documentada.
- **Verificação executada:** downloads HTTPS, comparação SHA-256, leitura de metadados PE e `Get-AuthenticodeSignature`. Nenhum arquivo executável ou script foi rodado; testes/builds/instalação não executados.
