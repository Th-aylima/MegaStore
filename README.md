# Sistema de Busca Otimizado para Catálogo de Produtos - MegaStore

## Descrição do Projeto
O **Sistema de Busca Otimizado - MegaStore** é uma solução de alta performance desenvolvida para e-commerces que precisam lidar com grandes volumes de dados. Seu principal objetivo é resolver problemas de latência e relevância nas buscas, oferecendo respostas instantâneas para consultas de usuários. O sistema implementa uma busca super-rápida no catálogo de produtos e um refinado motor de recomendações, proporcionando uma experiência de compra mais fluida e personalizada.

As principais funcionalidades incluem:
- Indexação e busca de produtos em $O(1)$ utilizando tabelas hash.
- Busca textual por nome, categoria ou marca.
- Filtragem avançada de produtos (por exemplo, faixa de preço).
- Motor de recomendação inteligente baseado em histórico de sessões de compras utilizando grafos (Busca em Largura - BFS).
- Alta escalabilidade, testada com simulações de até 100.000 produtos.

## Tecnologias Utilizadas
Este projeto foi desenvolvido utilizando uma stack moderna e focada em performance:
- **Rust**: Linguagem principal, escolhida por entregar segurança de memória e alta performance competitiva com C/C++.
- **Cargo**: Gerenciador de pacotes e build system oficial do Rust.
- **Ferramentas de Teste do Rust**: Framework embutido (`cargo test`) usado para testes unitários e de integração (`tests/`).
- *O projeto utiliza as estruturas de dados da biblioteca padrão do Rust (`std::collections::HashMap`, `HashSet`, etc), sem dependências externas pesadas, visando o máximo controle sobre a alocação de memória.*

## Como Executar o Sistema de Busca

1. Certifique-se de ter o **Rust** instalado em sua máquina. Caso não tenha, instale através do [rustup](https://rustup.rs/).
2. Clone este repositório ou navegue até a pasta do projeto:
   ```bash
   cd MegaStore
   ```
3. Para compilar e executar o software de demonstração, utilize o comando:
   ```bash
   cargo run
   ```
> O comando `cargo run` irá compilar (se necessário) e executar o arquivo `src/main.rs`, que contém uma bateria completa de testes de performance e demonstrações das funcionalidades do buscador e motor de recomendações.

## Instruções de Como Executar os Testes

O projeto conta com uma suíte de testes unitários e de integração para garantir a estabilidade do sistema.

Para executar todos os testes da aplicação, basta rodar o comando:
```bash
cargo test
```

Este comando irá avaliar:
- A integridade das buscas e filtros.
- A construção do grafo e a lógica de recomendação.
- Testes de concorrência e carga de dados de ponta a ponta (Cenários com milhares de produtos).

## Exemplos de Uso

Abaixo estão alguns exemplos de como consumir a API interna (em Rust) da `SearchEngine`:

```rust
let mut engine = SearchEngine::new();

// Indexando Produto
engine.index_product(Product::new(
    1, "Notebook Pro X", "TechBrand", "Eletrônicos", 3299.99, 12, vec!["notebook", "i7"]
));

// 1. Busca Direta por ID:
let produto = engine.find_by_id(1);

// 2. Busca Textual por termo:
let resultados = engine.search("notebook");

// 3. Busca por Categoria:
let perifericos = engine.find_by_category("Periféricos");

// 4. Busca com Filtros (ex: termo "gamer", preço máximo R$ 500.00):
let filtrados = engine.search_with_filters("gamer", None, None, Some(500.0));
```

## Arquitetura do Sistema

A arquitetura do projeto foi dividida em módulos altamente coesos e desacoplados:

- `src/product.rs`: Define a estrutura do `Product` (Produto), encapsulando suas propriedades (ID, nome, marca, categoria, preço, estoque e tags).
- `src/search_engine.rs`: O coração da indexação. Gerencia a base de dados em memória, construindo e lendo dos índices de IDs e de categorias.
- `src/recommendation_graph.rs`: Implementa a lógica estruturada em grafos para captar o comportamento de compra conjunta de produtos (co-ocorrência) e gerenciar as recomendações.
- `src/main.rs`: Script de execução principal contendo os cenários de demonstração e benchmark.

## Algoritmos e Estruturas de Dados Utilizados

O desempenho do sistema se baseia diretamente nas escolhas corretas de Estruturas de Dados:

- **Tabelas Hash (HashMaps)**: 
  - Usadas pesadamente no `search_engine` para mapear `ID -> Product`. Isso garante que a recuperação direta de um item pelo seu identificador tenha complexidade **$O(1)$**.
  - Também utilizadas para mapear relacionamentos secundários como `Categoria -> Lista de IDs`.
- **Grafos (Graph)**: 
  - Usados na Engine de Recomendação. Onde cada nó é um *Produto*, e cada aresta (linha conectando nós) representa uma *compra conjunta*.
  - O peso da aresta é o número de co-ocorrências (quantas vezes os produtos foram comprados juntos).
- **Busca em Largura (BFS - Breadth-First Search)**:
  - O algoritmo utilizado para varrer o grafo a partir de um nó do produto atual, encontrando vizinhos diretos (comprados juntos) ou produtos alcançáveis por certa "profundidade", sugerindo itens relacionados ao usuário baseados na heurística do grafo.

## Considerações sobre Desempenho e Escalabilidade

Os benchmarks executados via `cargo test` e em ambiente de execução apontam as seguintes resoluções:
- Graças às Tabelas Hash, a latência de busca cresce num patamar constante, não de forma linear. 
- O sistema indexou com facilidade **100.000 (cem mil) produtos** na memória em frações de segundo.
- Na base de testes com os 100 mil itens, a busca pontual por um `ID` operou em cerca de **~2 microssegundos**, atestando o comportamento constante prometido $O(1)$.
- Estruturas baseadas em grafo mostraram-se muito resilientes em processar as conexões de compras conjuntas em sub-milissegundos usando busca em largura controlada.
