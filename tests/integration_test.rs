/// Testes de Integração do Sistema de Busca MegaStore
///
/// Estes testes validam o funcionamento end-to-end dos módulos em conjunto,
/// simulando cenários reais de uso da plataforma de e-commerce.
use megastore_search::product::Product;
use megastore_search::search_engine::SearchEngine;
use megastore_search::recommendation_graph::RecommendationGraph;
use std::time::Instant;

// ─── Helpers ────────────────────────────────────────────────────────────────

fn build_full_catalog() -> (SearchEngine, RecommendationGraph) {
    let mut engine = SearchEngine::new();
    let mut graph = RecommendationGraph::new();

    let products = vec![
        Product::new(1,  "Notebook Pro X 16GB",      "TechBrand",    "Eletrônicos", 3299.99,  12, vec!["notebook", "portátil"]),
        Product::new(2,  "Mouse Gamer RGB",           "LogiTech",     "Periféricos",  199.90,  45, vec!["gamer", "mouse"]),
        Product::new(3,  "Teclado Mecânico RGB",      "LogiTech",     "Periféricos",  349.90,  30, vec!["gamer", "mecânico"]),
        Product::new(4,  "Monitor 4K UHD",            "ViewStar",     "Monitores",  1799.90,    8, vec!["4K", "IPS"]),
        Product::new(5,  "Headset Surround 7.1",      "SoundMax",     "Áudio",        449.90,  20, vec!["gamer", "surround"]),
        Product::new(6,  "Cadeira Gamer Pro",         "ComfortChair", "Móveis",      1199.90,   5, vec!["gamer", "ergonômica"]),
        Product::new(7,  "SSD NVMe 1TB",              "SpeedDrive",   "Eletrônicos",  499.90,  50, vec!["armazenamento", "NVMe"]),
        Product::new(8,  "Webcam Full HD",            "VisionTech",   "Periféricos",  279.90,  35, vec!["câmera", "streaming"]),
        Product::new(9,  "Hub USB-C 7 Portas",        "ConnectPro",   "Acessórios",   149.90,  60, vec!["USB-C", "hub"]),
        Product::new(10, "Mousepad XL Gamer",         "DeskZone",     "Periféricos",   89.90, 100, vec!["gamer", "antiderrapante"]),
    ];

    for p in &products {
        graph.add_node(p.id);
    }
    for p in products {
        engine.index_product(p);
    }

    // Sessões de compra simuladas
    graph.record_purchase_session(&[1, 2, 3, 10]); // Setup gamer
    graph.record_purchase_session(&[1, 4, 7]);      // Setup profissional
    graph.record_purchase_session(&[4, 5, 6]);      // Home-office completo
    graph.record_purchase_session(&[2, 3, 10]);     // Só periféricos
    graph.record_purchase_session(&[5, 8]);         // Streaming

    (engine, graph)
}

// ─── Testes de Integração ───────────────────────────────────────────────────

#[test]
fn test_end_to_end_catalog_indexing() {
    let (engine, _) = build_full_catalog();
    assert_eq!(engine.total_products(), 10);
}

#[test]
fn test_end_to_end_search_by_id() {
    let (engine, _) = build_full_catalog();
    let product = engine.find_by_id(4).expect("Produto ID=4 deve existir");
    assert_eq!(product.name, "Monitor 4K UHD");
    assert_eq!(product.category, "Monitores");
}

#[test]
fn test_end_to_end_search_returns_relevant_results() {
    let (engine, _) = build_full_catalog();
    let results = engine.search("gamer");

    // Mouse, Teclado, Headset, Cadeira e Mousepad são gamer
    assert!(results.len() >= 4, "Deve retornar ao menos 4 produtos gamer, retornou {}", results.len());

    let names: Vec<&str> = results.iter().map(|p| p.name.as_str()).collect();
    assert!(names.iter().any(|n| n.contains("Mouse")));
    assert!(names.iter().any(|n| n.contains("Teclado")));
}

#[test]
fn test_end_to_end_filter_by_price_range() {
    let (engine, _) = build_full_catalog();
    let affordable = engine.search_with_filters("", None, Some(0.0), Some(300.0));

    for p in &affordable {
        assert!(
            p.price <= 300.0,
            "Produto '{}' com preço {:.2} não deveria aparecer no filtro até R$300",
            p.name, p.price
        );
    }
    // Mouse (199), Webcam (279), Hub (149), Mousepad (89) devem aparecer
    assert!(affordable.len() >= 4);
}

#[test]
fn test_end_to_end_filter_combined() {
    let (engine, _) = build_full_catalog();
    let results = engine.search_with_filters("gamer", Some("Periféricos"), None, Some(400.0));

    assert!(!results.is_empty());
    for p in &results {
        assert_eq!(p.category, "Periféricos");
        assert!(p.price <= 400.0);
        assert!(p.matches_query("gamer"));
    }
}

#[test]
fn test_end_to_end_recommendations_from_notebook() {
    let (engine, graph) = build_full_catalog();

    let recs = graph.recommend_bfs(1, 2, 10);

    // Notebook -> comprado com Mouse (2), Teclado (3), Mousepad (10), Monitor (4), SSD (7)
    assert!(!recs.is_empty(), "Notebook deve ter recomendações");
    assert!(recs.contains(&2), "Mouse deve ser recomendado com Notebook");
    assert!(recs.contains(&3), "Teclado deve ser recomendado com Notebook");

    // Validar que todos os IDs recomendados existem no catálogo
    for id in &recs {
        assert!(
            engine.find_by_id(*id).is_some(),
            "ID recomendado {} não existe no catálogo",
            id
        );
    }
}

#[test]
fn test_end_to_end_bfs_depth_matters() {
    let (_, graph) = build_full_catalog();

    // Monitor (4) comprado com Headset (5) e Cadeira (6)
    // Headset (5) comprado com Webcam (8)
    // Logo: Notebook -> Monitor (depth 1) -> Webcam (depth 2+)

    let shallow = graph.recommend_bfs(1, 1, 20);
    let deep    = graph.recommend_bfs(1, 3, 20);

    // Com maior profundidade, deve retornar mais (ou igual) produtos
    assert!(deep.len() >= shallow.len());
}

#[test]
fn test_end_to_end_no_recommendation_for_isolated_node() {
    let (_, mut graph) = build_full_catalog();
    // Produto isolado (sem conexões)
    graph.add_node(99);
    let recs = graph.recommend_bfs(99, 3, 10);
    assert!(recs.is_empty());
}

#[test]
fn test_end_to_end_co_occurrence_increases_with_repeated_sessions() {
    let mut graph = RecommendationGraph::new();
    // Produto 1 e 2 comprados juntos 5 vezes
    for _ in 0..5 {
        graph.record_purchase_session(&[1, 2]);
    }
    // Produto 1 e 3 comprados juntos 1 vez
    graph.record_purchase_session(&[1, 3]);

    let count_12 = graph.co_occurrence_count(1, 2);
    let count_13 = graph.co_occurrence_count(1, 3);

    assert!(count_12 > count_13, "Par (1,2) deve ter mais co-ocorrências que (1,3)");

    // Na lista de recomendações, ID=2 deve vir antes de ID=3 (ordenação por relevância)
    let neighbors = graph.get_neighbors(1);
    assert!(!neighbors.is_empty());
    assert_eq!(neighbors[0], 2, "Produto mais frequentemente comprado junto deve vir primeiro");
}

#[test]
fn test_performance_scale_10k_products() {
    let mut engine = SearchEngine::new();
    let start = Instant::now();

    for i in 0u64..10_000 {
        engine.index_product(Product::new(
            i,
            &format!("Produto #{}", i),
            "Marca",
            "Categoria",
            (i % 1000) as f64 + 10.0,
            (i % 50) as u32 + 1,
            vec![],
        ));
    }
    let elapsed_index = start.elapsed();
    assert!(elapsed_index.as_secs() < 5, "Indexação de 10k produtos deve ser rápida: {:?}", elapsed_index);

    let start_search = Instant::now();
    let found = engine.find_by_id(5000);
    let elapsed_search = start_search.elapsed();

    assert!(found.is_some());
    assert!(
        elapsed_search.as_millis() < 5,
        "Busca por ID deve ser sub-5ms, levou {:?}",
        elapsed_search
    );
}

#[test]
fn test_graph_integrity_with_many_sessions() {
    let mut graph = RecommendationGraph::new();
    let product_ids: Vec<u64> = (1..=20).collect();

    // Registra 100 sessões com subconjuntos aleatórios
    for i in 0u64..100 {
        let subset: Vec<u64> = product_ids
            .iter()
            .filter(|&&id| id % (i % 5 + 2) == 0)
            .cloned()
            .collect();
        if subset.len() > 1 {
            graph.record_purchase_session(&subset);
        }
    }

    assert!(graph.node_count() > 0);
    assert!(graph.edge_count() > 0);
}
