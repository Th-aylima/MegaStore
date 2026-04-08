use megastore_search::product::Product;
use megastore_search::search_engine::SearchEngine;
use megastore_search::recommendation_graph::RecommendationGraph;
use std::time::Instant;


fn main() {
    println!("╔══════════════════════════════════════════════════════════════╗");
    println!("║   Sistema de Busca Otimizado - MegaStore                     ║");
    println!("║   Implementação com Hash Tables e Grafos                     ║");
    println!("╚══════════════════════════════════════════════════════════════╝");
    println!();
    
    println!("[1/4] Indexando catálogo de produtos com Hash Tables");
    let mut engine = SearchEngine::new();

    let start = Instant::now();


    let produtos = vec![
        Product::new(1,  "Notebook Pro X 16GB",     "TechBrand",    "Eletrônicos",  3299.99, 12, vec!["notebook", "portátil", "i7"]),
        Product::new(2,  "Mouse Gamer RGB 12000DPI", "LogiTech",     "Periféricos",  199.90,  45, vec!["gamer", "mouse", "óptico"]),
        Product::new(3,  "Teclado Mecânico RGB",     "LogiTech",     "Periféricos",  349.90,  30, vec!["gamer", "mecânico", "switches"]),
        Product::new(4,  "Monitor 4K UHD 27\"",      "ViewStar",     "Monitores",   1799.90,   8, vec!["4K", "UHD", "IPS"]),
        Product::new(5,  "Headset Surround 7.1",     "SoundMax",     "Áudio",        449.90,  20, vec!["gamer", "surround", "USB"]),
        Product::new(6,  "Cadeira Gamer Pro",        "ComfortChair", "Móveis",      1199.90,   5, vec!["gamer", "ergonômica", "couro"]),
        Product::new(7,  "SSD NVMe 1TB",             "SpeedDrive",   "Eletrônicos",  499.90,  50, vec!["armazenamento", "NVMe", "rápido"]),
        Product::new(8,  "Webcam Full HD 1080p",     "VisionTech",   "Periféricos",  279.90,  35, vec!["câmera", "streaming", "HD"]),
        Product::new(9,  "Hub USB-C 7 Portas",       "ConnectPro",   "Acessórios",   149.90,  60, vec!["USB-C", "hub", "portas"]),
        Product::new(10, "Mousepad XL Gamer",        "DeskZone",     "Periféricos",   89.90, 100, vec!["gamer", "grande", "antiderrapante"]),
    ];


    let start = Instant::now();
    let total = produtos.len();
    for p in produtos {
        engine.index_product(p);
    }
    let elapsed = start.elapsed();

    println!("   ✅ {} produtos indexados em {:?}", total, elapsed);
    println!("   📊 Total no catálogo: {} produtos", engine.total_products());
    println!();


    println!("[2/4] Buscando produtos");
    println!();

    let start_id = Instant::now();
    if let Some(p) = engine.find_by_id(4) {
        println!("   [Busca por ID=4] ({:?}): {}", start_id.elapsed(), p);
    }

    let start_text = Instant::now();
    let results = engine.search("gamer");
    println!("\n   [Busca textual: 'gamer'] ({:?}): {} resultado(s)", start_text.elapsed(), results.len());
    for p in &results {
        println!("      • {}", p.name);
    }

    println!("\n   [Busca por Categoria: 'Periféricos']:");
    for p in engine.find_by_category("Periféricos") {
        println!("      • {}", p);
    }

    println!("\n   [Busca com Filtros: 'gamer', preço até R$500]:");
    let filtered = engine.search_with_filters("gamer", None, None, Some(500.0));
    for p in &filtered {
        println!("      • {} - R${:.2}", p.name, p.price);
    }
    println!();

    println!("🕸️  [3/4] Construindo grafo de recomendações...");
    let mut graph = RecommendationGraph::new();

    graph.record_purchase_session(&[1, 2, 3, 10]); // Setup gamer básico
    graph.record_purchase_session(&[1, 4, 7]);      // Setup profissional
    graph.record_purchase_session(&[2, 3, 10]);     // Periféricos
    graph.record_purchase_session(&[4, 5, 6]);      // Setup home-office completo
    graph.record_purchase_session(&[1, 7, 9]);      // Notebook + acessórios
    graph.record_purchase_session(&[5, 8]);         // Áudio + Webcam (streaming)
    graph.record_purchase_session(&[1, 2, 3, 10]);  // Repetição do setup gamer
    graph.record_purchase_session(&[2, 3, 10]); 

    println!("   ✅ Grafo construído: {} nós, {} arestas", graph.node_count(), graph.edge_count());
    println!();

    println!("   💡 Recomendações para 'Notebook Pro X' (ID=1) — BFS profundidade 2:");
    let recs = graph.recommend_bfs(1, 2, 6);
    for id in &recs {
        if let Some(p) = engine.find_by_id(*id) {
            let score = graph.co_occurrence_count(1, *id);
            println!("      → {} (co-ocorrências: {})", p.name, score);
        }
    }

    println!();
    println!("   💡 Recomendações para 'Monitor 4K' (ID=4) — BFS profundidade 2:");
    let recs4 = graph.recommend_bfs(4, 2, 5);
    for id in &recs4 {
        if let Some(p) = engine.find_by_id(*id) {
            println!("      → {}", p.name);
        }
    }
    println!();

    println!("⚡ [4/4] Teste de Escala com 100.000 produtos...");
    let mut big_engine = SearchEngine::new();
    let start_big = Instant::now();

    for i in 0u64..100_000 {
        let categoria = match i % 5 {
            0 => "Eletrônicos",
            1 => "Periféricos",
            2 => "Monitores",
            3 => "Áudio",
            _ => "Acessórios",
        };
        big_engine.index_product(Product::new(
            i + 1000,
            &format!("Produto Categoria {} #{}", categoria, i),
            "Fabricante Genérico",
            categoria,
            (i as f64 % 5000.0) + 29.90,
            (i % 100) as u32 + 1,
            vec![],
        ));
    }

    let elapsed_big = start_big.elapsed();
    println!("   ✅ 100.000 produtos indexados em {:?}", elapsed_big);

    let start_lookup = Instant::now();
    let found = big_engine.find_by_id(50_000 + 1000);
    let elapsed_lookup = start_lookup.elapsed();

    if found.is_some() {
        println!("   🔍 Busca por ID em 100.000 produtos: {:?} (O(1) garantido)", elapsed_lookup);
    }

    let start_cat = Instant::now();
    let eletronicos = big_engine.find_by_category("Eletrônicos");
    let elapsed_cat = start_cat.elapsed();
    println!("   📂 Busca por categoria 'Eletrônicos': {} produtos encontrados em {:?}", eletronicos.len(), elapsed_cat);

    println!();
    println!("╔══════════════════════════════════════════════════════════════╗");
    println!("║                                                              ║");
    println!("║           Demonstração concluída com sucesso!                ║");
    println!("║                                                              ║");
    println!("╚══════════════════════════════════════════════════════════════╝");
}

