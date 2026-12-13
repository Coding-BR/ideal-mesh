# Registro P226 — sobreposição entre perfis de dependência

- **Objetivo:** separar interseção de purls exatos de coincidência por nome entre os grafos Cargo P217/P218.
- **Escopo:** 660 purls e 510 nomes de crate nos três perfis nativos Linux; dependências normal/build, sem dev.
- **Resultado:** 68 purls aparecem nos três perfis; somente `futures@0.3.34` é direto nos três roots. Sobreposições por par e divergências de versão estão no relatório e CSV.
- **Arquivos:** relatório P226; CSV de 216 famílias compartilhadas; resumo JSON; atualização de changelog, matriz, fichas e etapa A00.
- **Checagens:** contagens derivadas do CSV de nós P225; categorias por identidade purl somam 660 e categorias por nome somam 510. `git diff --check` e links locais serão conferidos antes do commit. Nenhum build/teste executado.
- **Limites:** nomes/versões e arestas normal/build não provam código compilado ou uso runtime. Diferenças não constituem incompatibilidade nem decisão de adoção. Gate A00 pendente.
